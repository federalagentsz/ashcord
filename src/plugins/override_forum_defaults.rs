//! Your own default layout and sort order for forums (Vencord: OverrideForumDefaults).
//!
//! Forums open as a list or a gallery, sorted by latest activity or creation date, as you choose
//! (`layout`, `sort_order`) instead of each server's default. You can still change it per forum.
//! If you can edit a forum's settings, its defaults show as yours there.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::{self, Config};
use crate::val::Val;

pub struct OverrideForumDefaults;

fn apply(o: &config::OverrideForumDefaults, c: &mut Val) -> bool {
    // 15 = forum, 16 = media channel.
    if !matches!(c.get("type").and_then(Val::as_i64), Some(15 | 16)) {
        return false;
    }
    let layout = if o.layout == "gallery" { 2 } else { 1 };
    let sort = if o.sort_order == "created" { 1 } else { 0 };
    let mut changed = false;
    for (k, v) in [
        ("default_forum_layout", layout),
        ("default_sort_order", sort),
    ] {
        if c.get(k).and_then(Val::as_i64) != Some(v) {
            c.set(k, Val::Int(v));
            changed = true;
        }
    }
    changed
}

fn apply_guild(o: &config::OverrideForumDefaults, g: &mut Val) -> bool {
    g.get_mut("channels")
        .and_then(Val::as_list_mut)
        .map(|l| l.iter_mut().fold(false, |ch, c| apply(o, c) | ch))
        .unwrap_or(false)
}

impl Plugin for OverrideForumDefaults {
    fn info(&self) -> Info {
        Info {
            id: "override_forum_defaults",
            vencord: "OverrideForumDefaults",
            about: "Forums open in your chosen layout and sort order",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.override_forum_defaults.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let o = &cx.cfg.plugins.override_forum_defaults;
        let changed = match (d.event().map(str::to_string).as_deref(), d.data()) {
            (Some("READY"), Some(data)) => data
                .get_mut("guilds")
                .and_then(Val::as_list_mut)
                .map(|l| l.iter_mut().fold(false, |ch, g| apply_guild(o, g) | ch))
                .unwrap_or(false),
            (Some("GUILD_CREATE"), Some(g)) => apply_guild(o, g),
            (Some("CHANNEL_CREATE" | "CHANNEL_UPDATE"), Some(c)) => apply(o, c),
            _ => false,
        };
        d.changed |= changed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn sets_forum_defaults() {
        let mut w = World::new();
        w.cfg.plugins.override_forum_defaults.layout = "gallery".into();
        let d = w.dispatch(
            &OverrideForumDefaults,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"guilds":[{"id":"10","channels":[
                {"id":"11","type":15,"default_forum_layout":1,"default_sort_order":null},{"id":"12","type":0}]}]}}"#,
        );
        let chans = d.payload.at(&["d", "guilds"]).unwrap().as_list()[0]
            .get("channels")
            .unwrap()
            .as_list()
            .to_vec();
        assert_eq!(chans[0].get("default_forum_layout"), Some(&Val::Int(2)));
        assert_eq!(chans[0].get("default_sort_order"), Some(&Val::Int(0)));
        assert!(chans[1].get("default_forum_layout").is_none());
    }
}
