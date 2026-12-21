//! Send an audio file as a voice message (Vencord: VoiceMessages).
//!
//! Vencord adds a recorder to the upload menu. Ashcord can't draw UI, so: attach one `.ogg` file
//! (Opus, which is what Discord's voice messages are) and type `/voice` as the message. It goes out as
//! a voice message, with the player and waveform, instead of a file. Record with any app that saves
//! Opus `.ogg` (e.g. `ffmpeg -i in.m4a -c:a libopus out.ogg`).
//!
//! Ashcord never sees the audio itself (uploads go straight to Discord's storage), so the length shown
//! is estimated from the file size and the waveform is flat.

use super::{Cx, Info, Plugin, Request, message_route_channel};
use crate::config::Config;
use crate::val::Val;
use std::collections::HashMap;
use std::sync::Mutex;

/// Message flag IS_VOICE_MESSAGE.
const VOICE: i64 = 1 << 13;
/// 255 bytes of 0x40 (a quarter-height bar), base64.
static WAVEFORM: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| "QEBA".repeat(85));
/// shortcut: assumes ~32 kbit/s Opus, as Discord's own recordings are; reading the real length would
/// need the file, which only the upload to Discord's storage sees.
const BYTES_PER_SEC: f64 = 4000.0;

#[derive(Default)]
pub struct VoiceMessages {
    /// File name → size in bytes, from the client's upload requests.
    sizes: Mutex<HashMap<String, u64>>,
}

fn segs(route: &str) -> Vec<&str> {
    route.trim_matches('/').split('/').collect()
}

fn is_upload(method: &str, route: &str) -> bool {
    method == "POST" && matches!(segs(route).as_slice(), ["channels", _, "attachments"])
}

fn is_send(method: &str, route: &str) -> bool {
    method == "POST"
        && message_route_channel(route).is_some()
        && route.trim_end_matches('/').ends_with("/messages")
}

/// Turn a `/voice` message with one `.ogg` attachment into a voice message.
pub fn make_voice(body: &mut Val, size_of: impl Fn(&str) -> Option<u64>) -> bool {
    if body.str_at(&["content"]).map(str::trim) != Some("/voice") {
        return false;
    }
    let Some([att]) = body
        .get_mut("attachments")
        .and_then(Val::as_list_mut)
        .map(|v| v.as_mut_slice())
    else {
        return false;
    };
    let Some(name) = att.str_at(&["filename"]).map(str::to_string) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    if !(lower.ends_with(".ogg") || lower.ends_with(".opus")) {
        return false;
    }
    let secs = size_of(&name).map_or(1.0, |b| (b as f64 / BYTES_PER_SEC).max(1.0));
    att.set("duration_secs", Val::Float(secs.round()));
    att.set("waveform", Val::Str(WAVEFORM.clone()));
    body.set("content", Val::Str(String::new()));
    let flags = body.get("flags").and_then(Val::as_i64).unwrap_or(0);
    body.set("flags", Val::Int(flags | VOICE));
    true
}

impl Plugin for VoiceMessages {
    fn info(&self) -> Info {
        Info {
            id: "voice_messages",
            vencord: "VoiceMessages",
            about: "Send an .ogg file with the message /voice and it goes out as a voice message",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.voice_messages.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_upload(method, route) || is_send(method, route)
    }
    fn on_request(&self, _cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let body = req.body.as_mut()?;
        if is_upload(&req.method, &req.route) {
            let mut sizes = self.sizes.lock().unwrap();
            if sizes.len() > 100 {
                sizes.clear();
            }
            for f in body.get("files").map(Val::as_list).unwrap_or_default() {
                if let (Some(n), Some(s)) = (
                    f.str_at(&["filename"]),
                    f.get("file_size").and_then(Val::as_i64),
                ) {
                    sizes.insert(n.to_string(), s as u64);
                }
            }
        } else if is_send(&req.method, &req.route) {
            let sizes = self.sizes.lock().unwrap();
            req.body_changed |= make_voice(body, |n| sizes.get(n).copied());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    fn req(route: &str, body: &str) -> Request {
        Request {
            method: "POST".into(),
            route: route.into(),
            body: Some(j(body)),
            body_changed: false,
            reply: None,
        }
    }

    #[test]
    fn voice_command_makes_a_voice_message() {
        let mut w = World::new();
        let p = VoiceMessages::default();
        p.on_request(
            &mut w.cx(),
            &mut req(
                "/channels/5/attachments",
                r#"{"files":[{"filename":"memo.ogg","file_size":40000,"id":"0"}]}"#,
            ),
        );
        let mut send = req(
            "/channels/5/messages",
            r#"{"content":"/voice","flags":0,"attachments":[{"id":"0","filename":"memo.ogg","uploaded_filename":"u/memo.ogg"}]}"#,
        );
        p.on_request(&mut w.cx(), &mut send);
        assert!(send.body_changed);
        let b = send.body.unwrap();
        assert_eq!(b.str_at(&["content"]), Some(""));
        assert_eq!(b.get("flags"), Some(&Val::Int(8192)));
        let att = &b.get("attachments").unwrap().as_list()[0];
        assert_eq!(att.get("duration_secs"), Some(&Val::Float(10.0)));
        assert_eq!(att.str_at(&["waveform"]).unwrap().len(), 340);

        // Not an ogg, or not the command: untouched.
        let mut send = req(
            "/channels/5/messages",
            r#"{"content":"/voice","attachments":[{"id":"0","filename":"song.mp3"}]}"#,
        );
        p.on_request(&mut w.cx(), &mut send);
        assert!(!send.body_changed);
        let mut send = req(
            "/channels/5/messages",
            r#"{"content":"listen","attachments":[{"id":"0","filename":"memo.ogg"}]}"#,
        );
        p.on_request(&mut w.cx(), &mut send);
        assert!(!send.body_changed);
    }
}
