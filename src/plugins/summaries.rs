//! Discord's AI conversation summaries on every server (Vencord: Summaries).
//!
//! The client only shows them on servers Discord switched on. This switches them on in the server list
//! your client gets. Summaries still come from Discord, so quiet servers may simply have none.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;

pub struct Summaries;

const FEATURES: [&str; 2] = ["SUMMARIES_ENABLED_GA", "SUMMARIES_ENABLED_BY_USER"];

fn unlock(guild: &mut Val) -> bool {
    let list = if guild.get("features").is_some() {
        guild.get_mut("features")
    } else {
        guild
            .get_mut("properties")
            .and_then(|p| p.get_mut("features"))
    };
    let Some(list) = list.and_then(Val::as_list_mut) else {
        return false;
    };
    for f in FEATURES {
        if !list.iter().any(|v| v.as_str() == Some(f)) {
            list.push(Val::Str(f.into()));
        }
    }
    true
}

impl Plugin for Summaries {
    fn info(&self) -> Info {
        Info {
            id: "summaries",
            vencord: "Summaries",
            about: "Discord's conversation summaries on every server",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.summaries.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, _cx: &mut Cx, d: &mut Dispatch) {
        d.changed |= match d.event() {
            Some("READY") => {
                let guilds = d.data().and_then(|d| d.get_mut("guilds"));
                let guilds = guilds.and_then(Val::as_list_mut);
                guilds.is_some_and(|l| l.iter_mut().fold(false, |any, g| unlock(g) | any))
            }
            Some("GUILD_CREATE" | "GUILD_UPDATE") => d.data().is_some_and(unlock),
            _ => false,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn switches_the_feature_on_once() {
        let mut w = World::new();
        let d = w.dispatch(
            &Summaries,
            r#"{"op":0,"t":"READY","d":{"guilds":[{"id":"1","properties":null},
                {"id":"2","properties":{"features":["NEWS","SUMMARIES_ENABLED_GA"]}}]}}"#,
        );
        assert!(d.changed);
        let g = &d.payload.at(&["d", "guilds"]).unwrap().as_list()[1];
        assert_eq!(
            g.at(&["properties", "features"]).unwrap().as_list().len(),
            3
        );
        let d = w.dispatch(
            &Summaries,
            r#"{"op":0,"t":"GUILD_UPDATE","d":{"id":"2","features":[]}}"#,
        );
        assert_eq!(d.payload.at(&["d", "features"]).unwrap().as_list().len(), 2);
    }
}
