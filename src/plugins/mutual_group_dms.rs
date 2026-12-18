//! Show which group DMs you share with someone (Vencord: MutualGroupDMs).
//!
//! Vencord adds a profile tab. Here a line "Mutual group DMs: …" is added under their About Me as your
//! client receives the profile. Only you see it.

use super::{Cx, Info, Plugin, add_profile_line, profile_route_user};
use crate::config::Config;
use crate::state::Account;
use crate::val::Val;

pub struct MutualGroupDms;

const SHOWN: usize = 5;

pub fn mutual_line(account: &Account, user: u64) -> Option<String> {
    let mut names: Vec<&str> = account
        .group_members
        .iter()
        .filter(|(_, members)| members.contains(&user))
        .filter_map(|(id, _)| account.group_names.get(id).map(String::as_str))
        .collect();
    if names.is_empty() {
        return None;
    }
    names.sort_unstable();
    let more = names.len().saturating_sub(SHOWN);
    names.truncate(SHOWN);
    let mut line = format!("Mutual group DMs: {}", names.join(", "));
    if more > 0 {
        line.push_str(&format!(" and {more} more"));
    }
    Some(line)
}

impl Plugin for MutualGroupDms {
    fn info(&self) -> Info {
        Info {
            id: "mutual_group_dms",
            vencord: "MutualGroupDMs",
            about: "Profiles list the group DMs you share with that person",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.mutual_group_dms.enabled
    }
    /// Group DMs are learned from the gateway (READY), so it has to be decoded.
    fn uses_gateway(&self) -> bool {
        true
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let Some(line) = profile_route_user(method, route).and_then(|u| mutual_line(cx.account, u))
        else {
            return false;
        };
        add_profile_line(body, &line);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn lists_shared_groups() {
        let mut w = World::new();
        w.dispatch(
            &MutualGroupDms,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1"},"users":[{"id":"2","username":"bo"}],
                "private_channels":[{"id":"20","type":3,"name":"raid night","recipient_ids":["2","3"]},
                                    {"id":"21","type":1,"recipient_ids":["2"]}]}}"#,
        );
        let mut prof = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(MutualGroupDms.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
        assert_eq!(
            prof.str_at(&["user_profile", "bio"]),
            Some("Mutual group DMs: raid night")
        );
        let mut prof = j(r#"{"user_profile":{"bio":""}}"#);
        assert!(!MutualGroupDms.on_response(&mut w.cx(), "GET", "/users/4/profile", &mut prof));
    }
}
