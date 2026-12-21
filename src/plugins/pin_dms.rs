//! Keep chosen DMs at the top of the DM list (Vencord: PinDMs).
//!
//! Discord's desktop client already sorts DMs marked "favorited" into their own section above the rest,
//! with a pin icon; it just has no button for it. The mark is a flag in your DM notification settings,
//! so this adds the flag to the copy your client receives. Your account's settings aren't changed.
//! Send `/pin` or `/unpin` in a DM. Within the section Discord sorts by latest message.

use super::{Cx, Dispatch, Info, Plugin, Request, command, message_route_channel, reply};
use crate::config::Config;
use crate::val::Val;
use std::sync::Mutex;

const FAVORITED: i64 = 1 << 11;

#[derive(Default)]
pub struct PinDms {
    /// Your DM notification settings as Discord sent them (without Ashcord's pins).
    original: Mutex<Option<Val>>,
}

fn is_dm_settings(e: &Val) -> bool {
    matches!(e.get("guild_id"), None | Some(Val::Null))
}

fn has_flag(settings: &Val, channel: u64) -> bool {
    settings
        .get("channel_overrides")
        .map(Val::as_list)
        .unwrap_or_default()
        .iter()
        .any(|o| {
            o.id_at(&["channel_id"]) == Some(channel)
                && o.get("flags").and_then(Val::as_i64).unwrap_or(0) & FAVORITED != 0
        })
}

/// The settings with these DMs marked as favorites.
fn with_pins(settings: &Val, pins: &[String]) -> Val {
    let mut out = settings.clone();
    let mut overrides = settings
        .get("channel_overrides")
        .map(Val::as_list)
        .unwrap_or_default()
        .to_vec();
    for pin in pins {
        let id = pin.parse().ok();
        match overrides
            .iter_mut()
            .find(|o| id.is_some() && o.id_at(&["channel_id"]) == id)
        {
            Some(o) => {
                let flags = o.get("flags").and_then(Val::as_i64).unwrap_or(0);
                o.set("flags", Val::Int(flags | FAVORITED));
            }
            None => overrides.push(Val::from_json(serde_json::json!({
                "channel_id": pin, "muted": false, "mute_config": null,
                "message_notifications": 3, "collapsed": false, "flags": FAVORITED,
            }))),
        }
    }
    out.set("channel_overrides", Val::List(overrides));
    out
}

impl PinDms {
    fn ready(&self, settings: &mut Val, pins: &[String]) {
        let partial = settings.get("partial").and_then(Val::as_bool) == Some(true);
        let entries = match settings {
            Val::List(l) => Some(l),
            v => v.get_mut("entries").and_then(Val::as_list_mut),
        };
        let Some(entries) = entries else { return };
        let mut original = self.original.lock().unwrap();
        match entries.iter_mut().find(|e| is_dm_settings(e)) {
            Some(e) => {
                *original = Some(e.clone());
                *e = with_pins(e, pins);
            }
            // Nothing changed since the client cached its settings, pins included.
            None if partial => {}
            None => {
                let none =
                    Val::from_json(serde_json::json!({"guild_id": null, "channel_overrides": []}));
                entries.push(with_pins(&none, pins));
                *original = Some(none);
            }
        }
    }

    fn set(&self, cx: &mut Cx, channel: u64, pin: bool) -> String {
        if cx.account.channel_guild.contains_key(&channel) {
            return "Only DMs and group DMs can be pinned.".into();
        }
        // From disk: `cx.cfg` can be up to two seconds old.
        let saved = Config::load(&cx.paths.config).and_then(|mut cfg| {
            let pins = &mut cfg.plugins.pin_dms.channels;
            pins.retain(|c| *c != channel.to_string());
            if pin {
                pins.push(channel.to_string());
            }
            cfg.save(&cx.paths.config)?;
            Ok(cfg.plugins.pin_dms.channels)
        });
        let pins = match saved {
            Ok(p) => p,
            Err(e) => return format!("Couldn't save the config: {e:#}"),
        };
        let original = self.original.lock().unwrap();
        let Some(original) = original.as_ref() else {
            return "Saved. Press Ctrl+R to see the change.".into();
        };
        cx.account.outbox.push(Val::Map(vec![
            (Val::Str("op".into()), Val::Int(0)),
            (
                Val::Str("t".into()),
                Val::Str("USER_GUILD_SETTINGS_UPDATE".into()),
            ),
            (Val::Str("s".into()), Val::Null),
            (Val::Str("d".into()), with_pins(original, &pins)),
        ]));
        match (pin, has_flag(original, channel)) {
            (true, _) => "📌 Pinned.".into(),
            (false, false) => "Unpinned.".into(),
            (false, true) => "This DM is pinned on your Discord account (from the mobile app, for \
                              example), so it has to be unpinned there."
                .into(),
        }
    }
}

impl Plugin for PinDms {
    fn info(&self) -> Info {
        Info {
            id: "pin_dms",
            vencord: "PinDMs",
            about: "Send /pin or /unpin in a DM to keep it at the top of the list",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.pin_dms.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, pin) = match (command(req, "/pin"), command(req, "/unpin")) {
            (Some((c, _)), _) => (c, true),
            (_, Some((c, _))) => (c, false),
            _ => return None,
        };
        let text = self.set(cx, channel, pin);
        reply(req, channel, &text)
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let pins = &cx.cfg.plugins.pin_dms.channels;
        match d.event() {
            Some("READY") => {
                if let Some(s) = d.data().and_then(|d| d.get_mut("user_guild_settings")) {
                    self.ready(s, pins);
                    d.changed = true;
                }
            }
            Some("USER_GUILD_SETTINGS_UPDATE") => {
                if let Some(s) = d.data().filter(|s| is_dm_settings(s)) {
                    *self.original.lock().unwrap() = Some(s.clone());
                    *s = with_pins(s, pins);
                    d.changed = true;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    fn send(w: &mut World, p: &PinDms, channel: u64, text: &str) -> String {
        let mut req = Request {
            method: "POST".into(),
            route: format!("/channels/{channel}/messages"),
            body: Some(j(&format!(r#"{{"content":"{text}","nonce":"5"}}"#))),
            body_changed: false,
            reply: None,
        };
        match p.on_request(&mut w.cx(), &mut req) {
            Some(200) => req.reply.unwrap().str_at(&["content"]).unwrap().into(),
            _ => "sent".into(),
        }
    }

    #[test]
    fn pins_and_unpins_without_losing_other_settings() {
        let mut w = World::new();
        w.cfg.plugins.pin_dms.enabled = true;
        w.cfg.plugins.pin_dms.channels = vec!["20".into()];
        w.cfg.save(&w.paths.config).unwrap();
        let p = PinDms::default();
        let ready = w.dispatch(
            &p,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},
                "guilds":[{"id":"10","channels":[{"id":"11","name":"general"}]}],
                "user_guild_settings":{"partial":false,"version":3,"entries":[
                    {"guild_id":"10","channel_overrides":[]},
                    {"guild_id":null,"channel_overrides":[{"channel_id":"20","muted":true,"flags":1}]}]}}}"#,
        );
        assert!(ready.changed);
        let entries = ready
            .payload
            .at(&["d", "user_guild_settings", "entries"])
            .unwrap()
            .as_list();
        assert!(!has_flag(&entries[0], 20) && has_flag(&entries[1], 20));
        let o = &entries[1].get("channel_overrides").unwrap().as_list()[0];
        assert_eq!(o.get("muted"), Some(&Val::Bool(true)), "still muted");
        assert_eq!(o.get("flags"), Some(&Val::Int(2049)));

        assert_eq!(send(&mut w, &p, 21, "/pinned?"), "sent");
        assert!(send(&mut w, &p, 11, "/pin").contains("Only DMs"));
        assert!(w.account.outbox.is_empty());

        // Two in a row, before the config reload: both count, and the client hears at once.
        assert!(send(&mut w, &p, 21, "/pin").contains("Pinned"));
        assert_eq!(send(&mut w, &p, 20, "/unpin"), "Unpinned.");
        let last = w.account.outbox.pop().unwrap();
        let d = last.get("d").unwrap();
        assert!(has_flag(d, 21) && !has_flag(d, 20));
        assert_eq!(
            Config::load(&w.paths.config)
                .unwrap()
                .plugins
                .pin_dms
                .channels,
            ["21"]
        );
        std::fs::remove_dir_all(&w.paths.data).ok();
    }

    #[test]
    fn works_without_any_dm_settings_yet() {
        let mut s = j(r#"{"partial":false,"entries":[]}"#);
        let p = PinDms::default();
        p.ready(&mut s, &["20".into()]);
        assert!(has_flag(&s.get("entries").unwrap().as_list()[0], 20));
        // The client's cache is current: inventing an entry would wipe its other settings.
        let mut s = j(r#"{"partial":true,"entries":[]}"#);
        PinDms::default().ready(&mut s, &["20".into()]);
        assert!(s.get("entries").unwrap().as_list().is_empty());
    }
}
