//! Remove tracking junk from links you send (Vencord: ClearURLs).
//!
//! `?utm_source=…`, `?si=…` on YouTube and Spotify links, `?fbclid=…` and friends are stripped from
//! links in messages you send or edit. Ashcord has built-in rules for the common trackers. With
//! `download_rules` (the default) it also uses the full ClearURLs rule list, as Vencord does:
//! downloaded from GitHub in the background, kept in the data folder and refreshed weekly.
//!
//! Unlike Vencord, the rest of the link is left exactly as written (no re-encoding), and each rule has
//! to match a whole parameter name (`s` removes `s=`, not every parameter with an "s" in it).

use super::{Cx, Info, Plugin, Request, message_route_channel, outgoing_text};
use crate::config::Config;
use crate::val::Val;
use anyhow::{Context, Result, ensure};
use regex::{Regex, RegexBuilder};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, RwLock};
use std::time::{Duration, Instant, SystemTime};

const RULES_HOST: &str = "raw.githubusercontent.com";
const RULES_PATH: &str = "/ClearURLs/Rules/master/data.min.json";
const REFRESH: Duration = Duration::from_secs(7 * 24 * 3600);
const RETRY: Duration = Duration::from_secs(3600);

pub struct Provider {
    url: Regex,
    /// All of the provider's parameter rules as one `^(?:a|b|…)$`.
    params: Option<Regex>,
    raw: Vec<Regex>,
    exceptions: Vec<Regex>,
}

fn ci(pattern: &str) -> Option<Regex> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .size_limit(1 << 22)
        .build()
        .ok()
}

impl Provider {
    /// Rules that the regex engine can't compile (look-around, mostly) are skipped one by one.
    fn new(url: &str, params: &[&str], raw: &[&str], exceptions: &[&str]) -> Option<Provider> {
        let ok: Vec<&str> = params
            .iter()
            .copied()
            .filter(|p| Regex::new(p).is_ok())
            .collect();
        Some(Provider {
            url: ci(url)?,
            params: (!ok.is_empty())
                .then(|| ci(&format!("^(?:{})$", ok.join("|"))))
                .flatten(),
            raw: raw.iter().filter_map(|r| ci(r)).collect(),
            exceptions: exceptions.iter().filter_map(|r| ci(r)).collect(),
        })
    }

    fn applies(&self, url: &str) -> bool {
        self.url.is_match(url) && !self.exceptions.iter().any(|e| e.is_match(url))
    }

    fn clean(&self, url: &str) -> String {
        let (rest, fragment) = match url.find('#') {
            Some(i) => url.split_at(i),
            None => (url, ""),
        };
        let mut out = match (rest.split_once('?'), &self.params) {
            (Some((base, query)), Some(rules)) => {
                let kept: Vec<&str> = query
                    .split('&')
                    .filter(|kv| {
                        let key = kv.split('=').next().unwrap_or("");
                        !key.is_empty() && !rules.is_match(key)
                    })
                    .collect();
                if kept.is_empty() {
                    format!("{base}{fragment}")
                } else {
                    format!("{base}?{}{fragment}", kept.join("&"))
                }
            }
            _ => url.to_string(),
        };
        for r in &self.raw {
            out = r.replace_all(&out, "").into_owned();
        }
        out
    }
}

/// Rules for the trackers seen most in chat, so links are cleaned even without the full list.
static BUILT_IN: LazyLock<Vec<Provider>> = LazyLock::new(|| {
    let p = |url, params: &[&str], raw: &[&str]| Provider::new(url, params, raw, &[]);
    [
        p(
            ".*",
            &[
                r"utm(?:_[a-z0-9_\-]*)?",
                r"ga_[a-z_]+",
                "_ga",
                "_gl",
                "gclid",
                "gclsrc",
                "dclid",
                "gbraid",
                "wbraid",
                "gad_source",
                "srsltid",
                "fbclid",
                r"fb_action_(?:ids|types)",
                r"fb_(?:source|ref)",
                "msclkid",
                "yclid",
                "_openstat",
                r"mc_(?:cid|eid|tc)",
                "mkt_tok",
                "_hsenc",
                "_hsmi",
                "__hstc",
                "__hssc",
                "__hsfp",
                "hsCtaTracking",
                r"oly_(?:anon|enc)_id",
                "rb_clickid",
                "s_cid",
                r"vero_(?:conv|id)",
                "wickedid",
                "ttclid",
                "twclid",
                "li_fat_id",
                "igshid",
                r"itm_(?:campaign|content|medium|source|term)",
                r"otm_[a-z_]*",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?(?:youtube\.com|youtu\.be|youtube-nocookie\.com)",
            &[
                "si",
                "pp",
                "feature",
                "embeds_referring_euri",
                "source_ve_path",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?spotify\.(?:com|link)",
            &[
                "si",
                "nd",
                "dl_branch",
                "_branch_match_id",
                "_branch_referrer",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?(?:twitter\.com|x\.com)",
            &["s", "t", "ref_src", "ref_url"],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?instagram\.com",
            &["igsh", "igshid", "img_index"],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?tiktok\.com",
            &[
                "is_from_webapp",
                "sender_device",
                "is_copy_url",
                "web_id",
                "_r",
                "_t",
                "u_code",
                "preview_pb",
                "share_app_id",
                "share_item_id",
                "share_link_id",
                "timestamp",
                "user_id",
                "tt_from",
                "checksum",
                "sec_uid",
                "social_share_type",
                "language",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?reddit\.com",
            &[
                "share_id",
                "rdt",
                "correlation_id",
                "ref_campaign",
                "ref_source",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?amazon(?:\.[a-z]{2,}){1,}",
            &[
                r"p[fd]_rd_[a-z]*",
                "qid",
                "srs?",
                r"ref_?",
                "_encoding",
                "crid",
                "sprefix",
                "content-id",
                "dib",
                "dib_tag",
                "linkCode",
                "smid",
                "th",
                "psc",
            ],
            &[r"/ref=[^/?#]*"],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?facebook\.com",
            &[
                "mibextid",
                "__tn__",
                r"__cft__\[[^\]]*\]",
                "eav",
                "refid",
                "rdid",
                "share_url",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?google(?:\.[a-z]{2,}){1,}/search",
            &[
                "ved", "ei", "gs_lcrp", "gs_lcp", "gs_lp", "sclient", "oq", "aqs", "sourceid",
                "uact", "sxsrf", "bih", "biw", "iflsig", "rlz", "sca_esv", "sca_upv",
            ],
            &[],
        ),
        p(
            r"^https?://(?:[a-z0-9-]+\.)*?linkedin\.com",
            &[
                "trk",
                "trkInfo",
                "lipi",
                "trackingId",
                "refId",
                "midToken",
                "midSig",
                "trkEmail",
                "eid",
                "otpToken",
                "rcm",
            ],
            &[],
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
});

static LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https?://[^\s<]+[^<.,:;"'>)|\]\s]"#).unwrap());

pub fn clean_message(content: &str, sets: &[&[Provider]]) -> String {
    if !content.contains("http") {
        return content.to_string();
    }
    LINK.replace_all(content, |c: &regex::Captures| {
        let mut url = c[0].to_string();
        for p in sets.iter().flat_map(|s| s.iter()) {
            if p.applies(&url) {
                url = p.clean(&url);
            }
        }
        url
    })
    .into_owned()
}

fn strs_ref(v: &[String]) -> Vec<&str> {
    v.iter().map(String::as_str).collect()
}

/// Parse the ClearURLs `data.min.json` rule list.
pub fn parse_rules(json: &[u8]) -> Result<Vec<Provider>> {
    let v: serde_json::Value = serde_json::from_slice(json)?;
    let providers = v
        .get("providers")
        .and_then(|p| p.as_object())
        .context("no providers in the rule list")?;
    let strs = |p: &serde_json::Value, k: &str| -> Vec<String> {
        p.get(k)
            .and_then(|a| a.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|s| s.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    };
    let out: Vec<Provider> = providers
        .values()
        .filter_map(|p| {
            let url = p.get("urlPattern")?.as_str()?;
            let params = strs(p, "rules");
            let raw = strs(p, "rawRules");
            let exceptions = strs(p, "exceptions");
            Provider::new(
                url,
                &strs_ref(&params),
                &strs_ref(&raw),
                &strs_ref(&exceptions),
            )
        })
        .collect();
    ensure!(!out.is_empty(), "the rule list has no usable providers");
    Ok(out)
}

#[derive(Default)]
enum Fetch {
    #[default]
    Idle,
    Busy,
    Failed(Instant),
    Done(Instant),
}

#[derive(Default)]
struct Shared {
    rules: RwLock<Option<Arc<Vec<Provider>>>>,
    fetch: Mutex<Fetch>,
}

#[derive(Default)]
pub struct ClearUrls {
    shared: Arc<Shared>,
}

fn cache_file(data: &Path) -> PathBuf {
    data.join("clearurls.json")
}

async fn download() -> Result<Vec<u8>> {
    use http_body_util::BodyExt;
    use hyper::header::{HOST, USER_AGENT};
    let up = crate::rest::Upstream::new(RULES_HOST.into(), crate::app::upstream_tls(None));
    let req = hyper::Request::get(RULES_PATH)
        .header(HOST, RULES_HOST)
        .header(USER_AGENT, concat!("ashcord/", env!("CARGO_PKG_VERSION")))
        .body(crate::rest::empty())?;
    let resp = up.send(req).await?;
    ensure!(
        resp.status().is_success(),
        "GitHub answered {}",
        resp.status()
    );
    Ok(resp.into_body().collect().await?.to_bytes().to_vec())
}

/// The cached list if it's fresh, otherwise a new download (falling back to a stale cache).
async fn load(data: PathBuf) -> Result<Vec<Provider>> {
    let file = cache_file(&data);
    let age = std::fs::metadata(&file)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok());
    if age.is_some_and(|a| a < REFRESH)
        && let Ok(rules) = std::fs::read(&file)
            .map_err(anyhow::Error::from)
            .and_then(|b| parse_rules(&b))
    {
        return Ok(rules);
    }
    match tokio::time::timeout(Duration::from_secs(30), download()).await {
        Ok(Ok(bytes)) => {
            let rules =
                tokio::task::spawn_blocking(move || parse_rules(&bytes).map(|r| (r, bytes)))
                    .await??;
            std::fs::create_dir_all(&data).ok();
            if let Err(e) = std::fs::write(&file, &rules.1) {
                tracing::debug!("clear_urls: rule list not cached: {e}");
            }
            Ok(rules.0)
        }
        failed => {
            let why = match failed {
                Ok(Err(e)) => format!("{e:#}"),
                _ => "timed out".into(),
            };
            let stale = std::fs::read(&file)
                .map_err(anyhow::Error::from)
                .and_then(|b| parse_rules(&b));
            stale.with_context(|| format!("downloading the ClearURLs rules: {why}"))
        }
    }
}

impl ClearUrls {
    /// Start loading the full rule list in the background if it's due. Never blocks a message.
    fn refresh(&self, data: &Path) {
        let mut f = self.shared.fetch.lock().unwrap();
        let due = match *f {
            Fetch::Idle => true,
            Fetch::Busy => false,
            Fetch::Failed(t) => t.elapsed() > RETRY,
            Fetch::Done(t) => t.elapsed() > REFRESH,
        };
        let Ok(rt) = tokio::runtime::Handle::try_current() else {
            return;
        };
        if !due {
            return;
        }
        *f = Fetch::Busy;
        let shared = self.shared.clone();
        let data = data.to_path_buf();
        rt.spawn(async move {
            let result = load(data).await;
            let mut f = shared.fetch.lock().unwrap();
            match result {
                Ok(rules) => {
                    tracing::info!("clear_urls: {} ClearURLs providers loaded", rules.len());
                    *shared.rules.write().unwrap() = Some(Arc::new(rules));
                    *f = Fetch::Done(Instant::now());
                }
                Err(e) => {
                    tracing::warn!("clear_urls: using the built-in rules only: {e:#}");
                    *f = Fetch::Failed(Instant::now());
                }
            }
        });
    }
}

impl Plugin for ClearUrls {
    fn info(&self) -> Info {
        Info {
            id: "clear_urls",
            vencord: "ClearURLs",
            about: "Strip tracking parameters from links you send",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.clear_urls.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        matches!(method, "POST" | "PATCH") && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let download = cx.cfg.plugins.clear_urls.download_rules;
        if download {
            self.refresh(&cx.paths.data);
        }
        let (body, text) = outgoing_text(req)?;
        let full = download
            .then(|| self.shared.rules.read().unwrap().clone())
            .flatten();
        let mut sets: Vec<&[Provider]> = vec![&BUILT_IN];
        if let Some(f) = &full {
            sets.push(f);
        }
        let fixed = clean_message(&text, &sets);
        if fixed != text {
            body.set("content", Val::Str(fixed));
            req.body_changed = true;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(s: &str) -> String {
        clean_message(s, &[&BUILT_IN])
    }

    #[test]
    fn built_in_rules() {
        assert_eq!(
            clean("look https://youtu.be/dQw4w9WgXcQ?si=abc123&t=42 nice"),
            "look https://youtu.be/dQw4w9WgXcQ?t=42 nice"
        );
        assert_eq!(
            clean("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC?si=deadbeef"),
            "https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC"
        );
        assert_eq!(
            clean("<https://example.com/a?utm_source=x&id=5&UTM_Medium=y#top>"),
            "<https://example.com/a?id=5#top>"
        );
        assert_eq!(
            clean("https://x.com/user/status/1?s=20&t=abc"),
            "https://x.com/user/status/1"
        );
        assert_eq!(
            clean("https://www.amazon.de/dp/B0001/ref=sr_1_1?qid=1&keywords=pen"),
            "https://www.amazon.de/dp/B0001?keywords=pen"
        );
        // `s` is removed only on Twitter/X, and only as a whole name.
        assert_eq!(
            clean("https://example.com/?s=1&sid=2"),
            "https://example.com/?s=1&sid=2"
        );
        assert_eq!(clean("no links here"), "no links here");
    }

    #[test]
    fn parses_clearurls_lists() {
        let json = br#"{"providers":{
            "globalRules":{"urlPattern":".*","completeProvider":false,"rules":["(?:%3F)?utm(?:_[a-z_]*)?","(?:%3F)?fbclid"],"rawRules":[],"exceptions":["^https?:\\/\\/[^/]+\\/keep"]},
            "example":{"urlPattern":"^https?:\\/\\/(?:[a-z0-9-]+\\.)*?example\\.org","rules":["ref","(?<=x)bad"],"rawRules":["\\/tracking\\/[0-9]+"]}}}"#;
        let rules = parse_rules(json).unwrap();
        assert_eq!(rules.len(), 2);
        let c = |s| clean_message(s, &[&rules]);
        assert_eq!(
            c("https://example.org/tracking/123/page?ref=me&a=1&fbclid=z"),
            "https://example.org/page?a=1"
        );
        assert_eq!(
            c("https://site.net/keep?utm_source=x"),
            "https://site.net/keep?utm_source=x"
        );
        assert!(parse_rules(b"{}").is_err());
    }
}
