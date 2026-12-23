//! Less clickbait in YouTube previews (Vencord: Dearrow): titles are swapped for the ones people suggest
//! on DeArrow. The video's ID goes to sponsor.ajay.app. Thumbnails stay: those pictures come from a
//! site the client may refuse to load images from.

use super::{Cx, Dispatch, Info, Plugin, event_message, is_history};
use crate::config::Config;
use crate::state::Outbox;
use crate::val::Val;
use crate::web;
use anyhow::{Context, Result, ensure};
use lru::LruCache;
use regex::Regex;
use serde_json::Value;
use std::num::NonZeroUsize;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;

static VIDEO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^https://www\.youtube\.com/embed/([\w-]{11})").unwrap());
static ARROW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|\s)>(\S)").unwrap());

/// What people voted for a video. Either can be missing.
#[derive(Default)]
struct Better {
    title: Option<String>,
    /// The second of the video that shows best.
    moment: Option<f64>,
}

type Titles = Mutex<LruCache<String, Better>>;

pub struct Dearrow {
    titles: Arc<Titles>,
}

impl Default for Dearrow {
    fn default() -> Self {
        let size = NonZeroUsize::new(1000).unwrap();
        Dearrow {
            titles: Arc::new(Mutex::new(LruCache::new(size))),
        }
    }
}

fn better_moment(v: &Value) -> Option<f64> {
    let t = &v["thumbnails"][0];
    // Without a time it's the video's own picture.
    t["timestamp"]
        .as_f64()
        .filter(|_| t["votes"].as_i64() >= Some(0))
}

/// The picture of a video at a second, `VIDEO/SECOND`: Discord's page only takes pictures from itself.
pub async fn thumbnail(what: &str) -> Result<Vec<u8>> {
    let (video, second) = what.split_once('/').context("no time")?;
    ensure!(
        video.len() == 11
            && video
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b)),
        "not a video"
    );
    let second: f64 = second.parse()?;
    let path = format!("/api/v1/getThumbnail?videoID={video}&time={second}");
    let picture = web::get("dearrow-thumb.ajay.app", &path).await?;
    // It answers with nothing until it has made the picture.
    ensure!(!picture.is_empty(), "not ready");
    Ok(picture)
}

fn better_title(v: &Value) -> Option<String> {
    let t = &v["titles"][0];
    if t["votes"].as_i64()? < 0 {
        return None;
    }
    // A leading > on a word means "keep the capitals as they are".
    Some(ARROW.replace_all(t["title"].as_str()?, "$1$2").into_owned())
}

/// Swap the titles that are known. Returns whether any changed; adds unknown videos to `missing`.
fn swap(titles: &Titles, what: &str, msg: &mut Val, missing: &mut Vec<String>) -> bool {
    let mut titles = titles.lock().unwrap();
    let mut changed = false;
    let embeds = msg.get_mut("embeds").and_then(Val::as_list_mut);
    for e in embeds.into_iter().flatten() {
        let Some(video) = e
            .str_at(&["video", "url"])
            .and_then(|u| Some(VIDEO.captures(u)?[1].to_string()))
        else {
            continue;
        };
        match titles.get(&video) {
            Some(b) => {
                if let Some(t) = b.title.as_ref().filter(|_| what != "thumbnails") {
                    e.set("title", Val::Str(t.clone()));
                    changed = true;
                }
                if let Some(s) = b.moment.filter(|_| what != "titles")
                    && let Some(picture) = e.get_mut("thumbnail")
                {
                    // shortcut: PTB and Canary don't take pictures from here, add their hosts when asked
                    let url = format!("https://discord.com/ashcord/thumb/{video}/{s}");
                    picture.set("url", Val::Str(url.clone()));
                    picture.set("proxy_url", Val::Str(url));
                    changed = true;
                }
            }
            None => missing.push(video),
        }
    }
    changed
}

/// Swap known titles now; look the others up and send the client an update for those messages.
fn run(titles: &Arc<Titles>, what: &str, outbox: &Arc<Outbox>, msgs: &mut [Val]) -> bool {
    let mut changed = false;
    let mut later = Vec::new();
    for m in msgs {
        let mut missing = Vec::new();
        changed |= swap(titles, what, m, &mut missing);
        if !missing.is_empty() {
            later.push((m.clone(), missing));
        }
    }
    if !later.is_empty() {
        let (titles, outbox, what) = (titles.clone(), outbox.clone(), what.to_string());
        tokio::spawn(async move {
            // The client must have the messages before the updates.
            tokio::time::sleep(Duration::from_secs(1)).await;
            for (mut msg, missing) in later {
                for video in missing {
                    let path = format!("/api/branding?videoID={video}");
                    match web::get_json("sponsor.ajay.app", &path).await {
                        Ok(v) => {
                            let mut better = Better {
                                title: better_title(&v),
                                moment: better_moment(&v),
                            };
                            if let Some(s) = better.moment.filter(|_| what != "titles")
                                && thumbnail(&format!("{video}/{s}")).await.is_err()
                            {
                                better.moment = None;
                            }
                            titles.lock().unwrap().put(video, better);
                        }
                        Err(e) => tracing::debug!("dearrow: {e:#}"),
                    }
                }
                if swap(&titles, &what, &mut msg, &mut Vec::new()) {
                    outbox.push("MESSAGE_UPDATE", update(&msg));
                }
            }
        });
    }
    changed
}

/// Only what changed, the way Discord itself sends previews that come in late.
fn update(msg: &Val) -> Val {
    let keys = ["id", "channel_id", "guild_id", "pinned", "embeds"];
    let keep = |k: &&str| Some((Val::Str(k.to_string()), msg.get(k)?.clone()));
    Val::Map(keys.iter().filter_map(keep).collect())
}

impl Plugin for Dearrow {
    fn info(&self) -> Info {
        Info {
            id: "dearrow",
            vencord: "Dearrow",
            about: "YouTube previews get less clickbaity titles and pictures (from DeArrow)",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.dearrow.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if let Some(m) = event_message(d) {
            let what = &cx.cfg.plugins.dearrow.replace;
            d.changed |= run(
                &self.titles,
                what,
                &cx.account.outbox,
                std::slice::from_mut(m),
            );
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route)
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        is_history(method, route)
            && body.as_list_mut().is_some_and(|l| {
                run(
                    &self.titles,
                    &cx.cfg.plugins.dearrow.replace,
                    &cx.account.outbox,
                    l,
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    #[test]
    fn swaps_known_titles() {
        let v = serde_json::json!({"titles": [{"title": "How >iPhones are made", "votes": 2}]});
        let title = better_title(&v);
        assert_eq!(title.as_deref(), Some("How iPhones are made"));
        let bad = serde_json::json!({"titles": [{"title": "x", "votes": -1}]});
        assert_eq!(better_title(&bad), None);
        assert_eq!(better_title(&serde_json::json!({"titles": []})), None);

        let p = Dearrow::default();
        let better = Better {
            title,
            moment: better_moment(
                &serde_json::json!({"thumbnails": [{"timestamp": 12.5, "votes": 0}]}),
            ),
        };
        p.titles.lock().unwrap().put("aaaaaaaaaaa".into(), better);
        let mut m = j(
            r#"{"id":"1","channel_id":"11","pinned":false,"content":"x","embeds":[
                {"title":"INSANE!!","thumbnail":{"url":"x","width":9},"video":{"url":"https://www.youtube.com/embed/aaaaaaaaaaa"}},
                {"title":"b","video":{"url":"https://www.youtube.com/embed/bbbbbbbbbbb"}},{"title":"c"}]}"#,
        );
        let mut missing = vec![];
        assert!(swap(&p.titles, "everything", &mut m, &mut missing));
        assert_eq!(missing, ["bbbbbbbbbbb"]);
        let up = update(&m);
        let e = up.get("embeds").unwrap().as_list();
        assert_eq!(e[0].str_at(&["title"]), Some("How iPhones are made"));
        let picture = e[0].str_at(&["thumbnail", "url"]);
        assert_eq!(
            picture,
            Some("https://discord.com/ashcord/thumb/aaaaaaaaaaa/12.5")
        );
        assert_eq!(e[1].str_at(&["title"]), Some("b"));
        assert!(up.get("content").is_none());
    }
}
