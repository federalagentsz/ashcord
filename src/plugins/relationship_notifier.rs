//! A desktop notification when someone unfriends you, cancels a friend request, or removes you from a
//! server or group DM (Vencord: RelationshipNotifier). Things you did yourself are not reported. What
//! happened while Discord was closed is found by comparing with a list kept in `relationships/`.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::{Config, RelationshipNotifier as Options};
use crate::state::Account;
use crate::val::Val;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct RelationshipNotifier {
    known: Mutex<Known>,
}

/// Names by ID, as they were last seen.
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Known {
    friends: BTreeMap<u64, String>,
    requests: BTreeMap<u64, String>,
    servers: BTreeMap<u64, String>,
    groups: BTreeMap<u64, String>,
}

impl Known {
    fn file(cx: &Cx) -> Option<PathBuf> {
        let me = cx.account.user_id?;
        Some(cx.paths.data.join(format!("relationships/{me}.json")))
    }

    /// Take in an event. `track` has seen it already, so the names are there.
    fn update(&mut self, a: &Account, t: &str, d: &Val) {
        let Some(id) = d.id_at(&["id"]) else { return };
        let kind = d.get("type").and_then(Val::as_i64);
        match t {
            "RELATIONSHIP_ADD" | "RELATIONSHIP_REMOVE" => {
                self.friends.remove(&id);
                self.requests.remove(&id);
                match kind.filter(|_| t == "RELATIONSHIP_ADD") {
                    Some(1) => self.friends.insert(id, a.name_of(id)),
                    Some(3) => self.requests.insert(id, a.name_of(id)),
                    _ => None,
                };
            }
            "GUILD_CREATE" => {
                let name = a.guild_names.get(&id).cloned();
                self.servers.insert(id, name.unwrap_or_default());
            }
            // Unavailable is an outage: you're still in it.
            "GUILD_DELETE" if d.get("unavailable").and_then(Val::as_bool) != Some(true) => {
                self.servers.remove(&id);
            }
            "CHANNEL_CREATE" if kind == Some(3) => {
                let name = a.group_names.get(&id).cloned();
                self.groups.insert(id, name.unwrap_or_default());
            }
            "CHANNEL_DELETE" => {
                self.groups.remove(&id);
            }
            _ => {}
        }
    }

    fn from_ready(a: &Account, d: &Val) -> Known {
        let mut now = Known::default();
        for (list, event) in [
            ("relationships", "RELATIONSHIP_ADD"),
            ("guilds", "GUILD_CREATE"),
            ("private_channels", "CHANNEL_CREATE"),
        ] {
            for v in d.get(list).map(Val::as_list).unwrap_or_default() {
                now.update(a, event, v);
            }
        }
        now
    }

    /// What's gone since then, one line each.
    fn missing(&self, now: &Known, o: &Options) -> Vec<String> {
        let gone = |on: bool, old: &BTreeMap<u64, String>, new: &[&BTreeMap<u64, String>]| {
            let left = |id: &&u64| on && !new.iter().any(|n| n.contains_key(id));
            let names = old.keys().filter(left).map(|id| old[id].clone());
            names.collect::<Vec<_>>()
        };
        let lines = [
            (
                gone(o.friends, &self.friends, &[&now.friends]),
                "is no longer your friend.",
            ),
            // One that was accepted is a friend now.
            (
                gone(
                    o.friend_requests,
                    &self.requests,
                    &[&now.requests, &now.friends],
                ),
                "cancelled their friend request.",
            ),
            (
                gone(o.servers, &self.servers, &[&now.servers]),
                "is a server you're no longer in.",
            ),
            (
                gone(o.groups, &self.groups, &[&now.groups]),
                "is a group you're no longer in.",
            ),
        ];
        let lines = lines.into_iter();
        lines
            .flat_map(|(names, what)| names.into_iter().map(move |n| format!("{n} {what}")))
            .collect()
    }
}

/// The notification for an event, if any: (title, body).
pub fn notice(cx: &Cx, t: &str, d: &Val) -> Option<(String, String)> {
    let o = &cx.cfg.plugins.relationship_notifier;
    let a = &cx.account;
    match t {
        "RELATIONSHIP_REMOVE" => {
            let id = d.id_at(&["id"])?;
            if a.did_myself(&format!("friend:{id}")) {
                return None;
            }
            let who = a.name_of(id);
            match d.at(&["type"]).and_then(Val::as_i64) {
                Some(1) if o.friends => Some((
                    "Friend removed".into(),
                    format!("{who} is no longer your friend."),
                )),
                Some(3) if o.friend_requests => Some((
                    "Friend request cancelled".into(),
                    format!("{who} cancelled their friend request."),
                )),
                Some(4) if o.friend_requests => Some((
                    "Friend request declined".into(),
                    format!("{who} declined your friend request."),
                )),
                _ => None,
            }
        }
        "GUILD_DELETE" if o.servers => {
            let id = d.id_at(&["id"])?;
            if d.at(&["unavailable"]).and_then(Val::as_bool) == Some(true)
                || a.did_myself(&format!("guild:{id}"))
            {
                return None;
            }
            let name = a
                .guild_names
                .get(&id)
                .cloned()
                .unwrap_or_else(|| format!("server {id}"));
            Some((
                "Removed from a server".into(),
                format!(
                    "You're no longer in {name}. You were kicked or banned, or it was deleted."
                ),
            ))
        }
        // To you, a group you're removed from is a deleted channel (3 = group DM).
        "CHANNEL_DELETE" if o.groups => {
            let ch = d.id_at(&["id"])?;
            if d.get("type").and_then(Val::as_i64) != Some(3)
                || a.did_myself(&format!("group:{ch}"))
            {
                return None;
            }
            let name = a
                .group_names
                .get(&ch)
                .cloned()
                .unwrap_or_else(|| "a group DM".into());
            Some((
                "Removed from a group".into(),
                format!("You were removed from {name}."),
            ))
        }
        _ => None,
    }
}

impl Plugin for RelationshipNotifier {
    fn info(&self) -> Info {
        Info {
            id: "relationship_notifier",
            vencord: "RelationshipNotifier",
            about: "Notify you when you're unfriended or removed from a server or group",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.relationship_notifier.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let (Some(t), Some(data)) = (d.event(), d.payload.get("d")) else {
            return;
        };
        if let Some((title, body)) = notice(cx, t, data) {
            crate::notify::desktop(&title, &body);
        }
        let o = &cx.cfg.plugins.relationship_notifier;
        let Some(file) = Known::file(cx).filter(|_| o.offline_removals) else {
            return;
        };
        let mut known = self.known.lock().unwrap();
        let before = known.clone();
        if t == "READY" {
            *known = Known::from_ready(cx.account, data);
            let old = std::fs::read(&file).ok();
            if let Some(old) = old.and_then(|f| serde_json::from_slice::<Known>(&f).ok()) {
                let lines = old.missing(&known, o);
                if !lines.is_empty() {
                    crate::notify::desktop("While you were away", &lines.join("\n"));
                }
            }
        } else {
            known.update(cx.account, t, data);
        }
        if *known != before {
            let saved = std::fs::create_dir_all(file.parent().unwrap())
                .and_then(|_| std::fs::write(&file, serde_json::to_vec(&*known).unwrap()));
            if let Err(e) = saved {
                tracing::warn!("{}: {e}", file.display());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn finds_what_happened_meanwhile() {
        let mut w = World::new();
        let p = RelationshipNotifier::default();
        let ready = |friends: &str, guilds: &str| {
            format!(
                r#"{{"op":0,"t":"READY","d":{{"user":{{"id":"1"}},"guilds":[{guilds}],"relationships":[{friends}],"private_channels":[]}}}}"#
            )
        };
        let bo = r#"{"id":"3","type":1,"user":{"id":"3","username":"bo"}}"#;
        let al = r#"{"id":"4","type":1,"user":{"id":"4","username":"al"}}"#;
        let ember = r#"{"id":"10","name":"Ember"}"#;
        w.dispatch(&p, &ready(&format!("{bo},{al}"), ember));
        // Told about already.
        w.dispatch(
            &p,
            r#"{"op":0,"t":"RELATIONSHIP_REMOVE","d":{"id":"4","type":1}}"#,
        );
        w.dispatch(
            &p,
            r#"{"op":0,"t":"GUILD_DELETE","d":{"id":"10","unavailable":true}}"#,
        );
        let file = Known::file(&w.cx()).unwrap();
        let old: Known = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let now = Known::default();
        let o = Options::default();
        assert_eq!(
            old.missing(&now, &o),
            [
                "bo is no longer your friend.",
                "Ember is a server you're no longer in."
            ]
        );
        assert!(old.missing(&old, &o).is_empty());
        std::fs::remove_file(file).unwrap();
    }

    #[test]
    fn reports_removals_but_not_own_actions() {
        let mut w = World::new();
        w.account.track(
            "READY",
            &j(r#"{"user":{"id":"1"},"guilds":[{"id":"10","name":"Ember"}],
            "private_channels":[{"id":"20","type":3,"name":"Game Night","recipient_ids":["3"]}],
            "relationships":[{"id":"3","type":1,"user":{"id":"3","username":"bo"}}]}"#),
        );
        let n = notice(&w.cx(), "RELATIONSHIP_REMOVE", &j(r#"{"id":"3","type":1}"#)).unwrap();
        assert_eq!(n.1, "bo is no longer your friend.");
        let n = notice(&w.cx(), "GUILD_DELETE", &j(r#"{"id":"10"}"#)).unwrap();
        assert!(n.1.contains("Ember"));
        assert!(
            notice(
                &w.cx(),
                "GUILD_DELETE",
                &j(r#"{"id":"10","unavailable":true}"#)
            )
            .is_none()
        );
        w.account
            .record_request("DELETE", "/users/@me/guilds/10", None);
        assert!(notice(&w.cx(), "GUILD_DELETE", &j(r#"{"id":"10"}"#)).is_none());
        w.account
            .record_request("DELETE", "/users/@me/relationships/3", None);
        assert!(notice(&w.cx(), "RELATIONSHIP_REMOVE", &j(r#"{"id":"3","type":1}"#)).is_none());

        let gone = j(r#"{"id":"20","type":3}"#);
        w.account.track("CHANNEL_DELETE", &gone);
        let n = notice(&w.cx(), "CHANNEL_DELETE", &gone).unwrap();
        assert_eq!(n.1, "You were removed from Game Night.");
        assert!(notice(&w.cx(), "CHANNEL_DELETE", &j(r#"{"id":"30","type":1}"#)).is_none());
        w.account.record_request("DELETE", "/channels/20", None);
        assert!(notice(&w.cx(), "CHANNEL_DELETE", &gone).is_none());
    }
}
