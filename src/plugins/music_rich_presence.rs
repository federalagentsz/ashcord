//! Show the song you're playing in your status (Vencord: MusicRichPresence), from ListenBrainz,
//! which only needs your user name there. Not Last.fm, which wants an API key. No album art: Discord
//! wants your account token for that, which Ashcord doesn't use.

use super::{Cx, Info, Plugin, presence};
use crate::app::App;
use crate::config::{self, Config};
use crate::val::Val;
use crate::web;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;

pub struct MusicRichPresence;

const LISTENING: i64 = 2;

fn activity(title: &str, artist: &str, album: Option<&str>) -> Val {
    let cut = |s: &str| s.chars().take(128).collect::<String>();
    let mut a = json!({
        "name": "Music", "type": LISTENING,
        "details": cut(title), "state": cut(artist),
        "status_display_type": 1, // "Listening to <artist>" in the member list
    });
    if let Some(album) = album.filter(|a| !a.is_empty()) {
        a["assets"] = json!({ "large_text": cut(album) });
    }
    Val::from_json(a)
}

fn listenbrainz(v: &Value) -> Option<Val> {
    let t = &v["payload"]["listens"][0]["track_metadata"];
    let artist = t["artist_name"].as_str().unwrap_or("Unknown");
    Some(activity(
        t["track_name"].as_str()?,
        artist,
        t["release_name"].as_str(),
    ))
}

async fn now_playing(c: &config::Music) -> Result<Option<Val>> {
    let user = web::encode(&c.username);
    if user.is_empty() {
        bail!("set `username` under [plugins.music_rich_presence] in config.toml");
    }
    let path = format!("/1/user/{user}/playing-now");
    Ok(listenbrainz(
        &web::get_json("api.listenbrainz.org", &path).await?,
    ))
}

/// Ask every 15 seconds while the plugin is on, and update your status when the song changes.
pub fn spawn(app: Arc<App>) {
    tokio::spawn(async move {
        let mut problem = String::new();
        loop {
            let cfg = app.cfg();
            let c = &cfg.plugins.music_rich_presence;
            let now = if c.enabled {
                match now_playing(c).await {
                    Ok(t) => {
                        problem.clear();
                        t
                    }
                    Err(e) => {
                        let e = format!("{e:#}");
                        if e != problem {
                            tracing::warn!("music_rich_presence: {e}");
                            problem = e;
                        }
                        None
                    }
                }
            } else {
                None
            };
            let old = std::mem::replace(&mut app.account.lock().unwrap().playing, now.clone());
            if old != now {
                app.reloads.send_modify(|n| *n += 1);
            }
            tokio::time::sleep(Duration::from_secs(15)).await;
        }
    });
}

impl Plugin for MusicRichPresence {
    fn info(&self) -> Info {
        Info {
            id: "music_rich_presence",
            vencord: "MusicRichPresence",
            about: "Your status shows the song you play, from ListenBrainz",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.music_rich_presence.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_send(&self, cx: &mut Cx, payload: &mut Val) -> bool {
        let Some(song) = cx.account.playing.clone() else {
            return false;
        };
        let Some(list) = presence(payload)
            .and_then(|d| d.get_mut("activities"))
            .and_then(Val::as_list_mut)
        else {
            return false;
        };
        // Spotify already shows its own.
        let listening = |a: &Val| a.get("type").and_then(Val::as_i64) == Some(LISTENING);
        if list.iter().any(listening) {
            return false;
        }
        list.push(song);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn reads_the_song_and_joins_your_status() {
        let v = json!({"payload": {"listens": [{"track_metadata":
            {"track_name": "Song", "artist_name": "Band", "release_name": "Album"}}]}});
        let song = listenbrainz(&v).unwrap();
        assert_eq!(song.str_at(&["details"]), Some("Song"));
        assert_eq!(song.str_at(&["assets", "large_text"]), Some("Album"));
        assert_eq!(listenbrainz(&json!({"payload": {"listens": []}})), None);

        let mut w = World::new();
        w.account.playing = Some(song);
        let mut p = j(r#"{"op":3,"d":{"activities":[]}}"#);
        assert!(MusicRichPresence.on_send(&mut w.cx(), &mut p));
        assert_eq!(p.at(&["d", "activities"]).unwrap().as_list().len(), 1);
        let mut p = j(r#"{"op":3,"d":{"activities":[{"type":2,"name":"Spotify"}]}}"#);
        assert!(!MusicRichPresence.on_send(&mut w.cx(), &mut p));
    }
}
