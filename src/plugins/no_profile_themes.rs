//! No profile theme colours except your own (Vencord: NoProfileThemes).

use super::{Cx, Info, Plugin, profile_route_user};
use crate::config::Config;
use crate::val::Val;

pub struct NoProfileThemes;

impl Plugin for NoProfileThemes {
    fn info(&self) -> Info {
        Info {
            id: "no_profile_themes",
            vencord: "NoProfileThemes",
            about: "Other people's profiles show without their theme colours",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.no_profile_themes.enabled
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        let Some(user) = profile_route_user(method, route) else {
            return false;
        };
        if cx.account.is_me(Some(user)) {
            return false;
        }
        let mut changed = false;
        for k in ["user_profile", "guild_member_profile"] {
            if let Some(p) = body.get_mut(k)
                && p.get("theme_colors")
                    .is_some_and(|t| !t.as_list().is_empty())
            {
                p.set("theme_colors", Val::Null);
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn strips_others_only() {
        let mut w = World::new();
        w.account.user_id = Some(1);
        let prof = r#"{"user_profile":{"theme_colors":[1,2]},"guild_member_profile":null}"#;
        let mut p = j(prof);
        assert!(NoProfileThemes.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut p));
        assert_eq!(p.at(&["user_profile", "theme_colors"]), Some(&Val::Null));
        let mut mine = j(prof);
        assert!(!NoProfileThemes.on_response(&mut w.cx(), "GET", "/users/1/profile", &mut mine));
    }
}
