//! Share what you're playing on Spotify (Vencord: SpotifyShareCommands).
//!
//! Send `/track`, `/album` or `/artist` (optionally followed by a message) and it goes out as a link
//! to the song, album or artist you're listening to, with your text in front. Vencord registers these
//! as built-in commands; here they're read from the message as it leaves, so your client has to send
//! them as plain text: pick "send as message" if a bot in that server has a command of the same name.
//!
//! What you're playing comes from your own Spotify status (the one Discord shows on your profile), from
//! any device connected to your account. If nothing is playing, or the song is a local file Spotify has
//! no page for, the message is refused and your client shows it as failed.

use super::{Cx, Dispatch, Info, Plugin, Request, message_route_channel};
use crate::config::Config;
use crate::val::Val;
use regex::Regex;
use std::sync::{LazyLock, Mutex};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Playing {
    pub track: Option<String>,
    pub album: Option<String>,
    pub artist: Option<String>,
}

#[derive(Default)]
pub struct SpotifyShareCommands {
    playing: Mutex<Option<Playing>>,
}

static COMMAND: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^/(track|album|artist)(?:\s+(.*?))?\s*$").unwrap());

/// The Spotify activity in a list of activities, if there is one.
pub fn spotify_in(activities: &[Val]) -> Option<Playing> {
    let a = activities.iter().find(|a| {
        a.get("type").and_then(Val::as_i64) == Some(2)
            && (a.str_at(&["name"]) == Some("Spotify")
                || a.str_at(&["party", "id"])
                    .is_some_and(|p| p.starts_with("spotify:")))
    })?;
    let s = |path: &[&str]| a.str_at(path).filter(|x| !x.is_empty()).map(str::to_string);
    Some(Playing {
        track: s(&["sync_id"]),
        album: s(&["metadata", "album_id"]),
        artist: a
            .at(&["metadata", "artist_ids"])
            .and_then(|l| l.as_list().first())
            .and_then(Val::as_str)
            .map(str::to_string),
    })
}

/// The message to send for a command, or `Err` with why it can't be sent.
pub fn expand(content: &str, now: Option<&Playing>) -> Option<Result<String, &'static str>> {
    let c = COMMAND.captures(content)?;
    let Some(p) = now else {
        return Some(Err("not listening to anything on Spotify"));
    };
    let (kind, id) = match &c[1] {
        "track" => ("track", &p.track),
        "album" => ("album", &p.album),
        _ => ("artist", &p.artist),
    };
    let Some(id) = id else {
        return Some(Err("Spotify has no page for this (a local file?)"));
    };
    let link = format!("https://open.spotify.com/{kind}/{id}");
    Some(Ok(
        match c.get(2).map(|m| m.as_str()).filter(|m| !m.is_empty()) {
            Some(msg) => format!("{msg} {link}"),
            None => link,
        },
    ))
}

fn is_send(method: &str, route: &str) -> bool {
    method == "POST"
        && message_route_channel(route).is_some()
        && route.trim_end_matches('/').ends_with("/messages")
}

impl Plugin for SpotifyShareCommands {
    fn info(&self) -> Info {
        Info {
            id: "spotify_share_commands",
            vencord: "SpotifyShareCommands",
            about: "/track, /album and /artist send a link to what you're playing on Spotify",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.spotify_share_commands.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_send(method, route)
    }
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if !is_send(&req.method, &req.route) {
            return None;
        }
        let body = req.body.as_mut()?;
        let text = body.str_at(&["content"])?;
        let now = self.playing.lock().unwrap().clone();
        match expand(text, now.as_ref())? {
            Ok(msg) => {
                body.set("content", Val::Str(msg));
                req.body_changed = true;
                None
            }
            Err(why) => {
                tracing::info!("spotify_share_commands: not sent: {why}");
                Some(400)
            }
        }
    }
    /// Discord tells every session about all of your sessions' activities (phone, desktop, Spotify
    /// itself), so this is the most complete view of what's playing.
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        if d.event() != Some("SESSIONS_REPLACE") {
            return;
        }
        let Some(sessions) = d.payload.get("d") else {
            return;
        };
        let now = sessions
            .as_list()
            .iter()
            .find_map(|s| spotify_in(s.get("activities").map(Val::as_list).unwrap_or_default()));
        *self.playing.lock().unwrap() = now;
    }
    /// This client's own status update: noticed at once, before Discord echoes it back.
    fn on_send(&self, _cx: &mut Cx, payload: &mut Val) -> bool {
        if payload.get("op").and_then(Val::as_i64) == Some(3)
            && let Some(acts) = payload.at(&["d", "activities"])
            && let Some(now) = spotify_in(acts.as_list())
        {
            *self.playing.lock().unwrap() = Some(now);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    const SESSIONS: &str = r#"{"op":0,"t":"SESSIONS_REPLACE","d":[
        {"session_id":"a","activities":[]},
        {"session_id":"b","activities":[{"type":2,"name":"Spotify","sync_id":"TRACK1",
            "party":{"id":"spotify:1"},"metadata":{"album_id":"ALB1","artist_ids":["ART1","ART2"]}}]}]}"#;

    fn send(content: &str) -> Request {
        Request {
            method: "POST".into(),
            route: "/channels/9/messages".into(),
            body: Some(j(&serde_json::json!({ "content": content }).to_string())),
            body_changed: false,
            reply: None,
        }
    }

    #[test]
    fn commands_become_links() {
        let mut w = World::new();
        let p = SpotifyShareCommands::default();

        let mut req = send("/track");
        assert_eq!(
            p.on_request(&mut w.cx(), &mut req),
            Some(400),
            "nothing playing yet"
        );

        w.dispatch(&p, SESSIONS);
        let mut req = send("/track");
        assert_eq!(p.on_request(&mut w.cx(), &mut req), None);
        assert_eq!(
            req.body.unwrap().str_at(&["content"]),
            Some("https://open.spotify.com/track/TRACK1")
        );
        let mut req = send("/artist  this slaps ");
        p.on_request(&mut w.cx(), &mut req);
        assert_eq!(
            req.body.unwrap().str_at(&["content"]),
            Some("this slaps https://open.spotify.com/artist/ART1")
        );
        let mut req = send("/album");
        p.on_request(&mut w.cx(), &mut req);
        assert!(
            req.body
                .unwrap()
                .str_at(&["content"])
                .unwrap()
                .ends_with("/album/ALB1")
        );

        // Ordinary messages are left alone.
        let mut req = send("/tracks are cool");
        assert_eq!(p.on_request(&mut w.cx(), &mut req), None);
        assert!(!req.body_changed);

        // A local file has no Spotify page.
        let mut pres =
            j(r#"{"op":3,"d":{"activities":[{"type":2,"name":"Spotify","metadata":{}}]}}"#);
        p.on_send(&mut w.cx(), &mut pres);
        let mut req = send("/track");
        assert_eq!(p.on_request(&mut w.cx(), &mut req), Some(400));
    }
}
