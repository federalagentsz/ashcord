//! Show an activity of your own in your status (Vencord: CustomRPC).
//!
//! Set the activity in `config.toml` (`[plugins.custom_rpc]`): name, details, state, images, buttons.
//! It's added to every status update your client sends, and re-sent at once when you change it. Images
//! are asset keys of the application in `application_id` (Discord developer portal); Vencord's upload
//! of image links needs your account token, which Ashcord doesn't use.

use super::{Cx, Info, Plugin, presence};
use crate::config::{self, Config};
use crate::val::Val;
use serde_json::{Map, Value, json};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct CustomRpc;

static STARTED_MS: LazyLock<u64> = LazyLock::new(|| {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
});

pub fn activity(c: &config::CustomRpc) -> Option<Val> {
    if c.name.trim().is_empty() {
        return None;
    }
    let mut a = Map::new();
    let mut put = |k: &str, v: &str| {
        if !v.is_empty() {
            a.insert(k.into(), Value::String(v.into()));
        }
    };
    put("name", &c.name);
    put("application_id", &c.application_id);
    put("details", &c.details);
    put("state", &c.state);
    a.insert("type".into(), json!(c.kind));
    let mut assets = Map::new();
    for (k, v) in [
        ("large_image", &c.large_image),
        ("large_text", &c.large_text),
        ("small_image", &c.small_image),
        ("small_text", &c.small_text),
    ] {
        if !v.is_empty() {
            assets.insert(k.into(), Value::String(v.clone()));
        }
    }
    if !assets.is_empty() {
        a.insert("assets".into(), Value::Object(assets));
    }
    if c.show_elapsed {
        a.insert("timestamps".into(), json!({ "start": *STARTED_MS }));
    }
    let buttons: Vec<&config::RpcButton> = c
        .buttons
        .iter()
        .filter(|b| !b.label.is_empty())
        .take(2)
        .collect();
    if !buttons.is_empty() {
        a.insert(
            "buttons".into(),
            json!(buttons.iter().map(|b| &b.label).collect::<Vec<_>>()),
        );
        a.insert(
            "metadata".into(),
            json!({ "button_urls": buttons.iter().map(|b| &b.url).collect::<Vec<_>>() }),
        );
    }
    Some(Val::from_json(Value::Object(a)))
}

impl Plugin for CustomRpc {
    fn info(&self) -> Info {
        Info {
            id: "custom_rpc",
            vencord: "CustomRPC",
            about: "Show an activity of your own (set in config.toml) in your status",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.custom_rpc.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_send(&self, cx: &mut Cx, payload: &mut Val) -> bool {
        let Some(act) = activity(&cx.cfg.plugins.custom_rpc) else {
            return false;
        };
        let Some(list) = presence(payload)
            .and_then(|d| d.get_mut("activities"))
            .and_then(Val::as_list_mut)
        else {
            return false;
        };
        list.push(act);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn adds_the_configured_activity() {
        let mut w = World::new();
        w.cfg.plugins.custom_rpc = config::CustomRpc {
            enabled: true,
            name: "Ashcord".into(),
            details: "hacking".into(),
            large_image: "logo".into(),
            buttons: vec![config::RpcButton {
                label: "Site".into(),
                url: "https://example.com".into(),
            }],
            ..Default::default()
        };
        let mut p = j(
            r#"{"op":3,"d":{"status":"online","activities":[{"type":4,"name":"Custom Status"}]}}"#,
        );
        assert!(CustomRpc.on_send(&mut w.cx(), &mut p));
        let a = &p.at(&["d", "activities"]).unwrap().as_list()[1];
        assert_eq!(a.str_at(&["name"]), Some("Ashcord"));
        assert_eq!(a.str_at(&["assets", "large_image"]), Some("logo"));
        assert_eq!(
            a.at(&["metadata", "button_urls"]).unwrap().as_list().len(),
            1
        );
        assert!(a.get("state").is_none() && a.get("timestamps").is_none());
        // No name, nothing added.
        w.cfg.plugins.custom_rpc.name.clear();
        let mut p = j(r#"{"op":3,"d":{"activities":[]}}"#);
        assert!(!CustomRpc.on_send(&mut w.cx(), &mut p));
    }
}
