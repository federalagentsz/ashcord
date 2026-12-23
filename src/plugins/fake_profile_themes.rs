//! Profile theme colours without Nitro (Vencord: FakeProfileThemes).
//!
//! People using this hide two colours in their About Me with invisible characters ("3y3"). Ashcord
//! reads them from profiles as your client receives them and shows them as the profile's theme. A real
//! Nitro theme wins. To make your own code, run `ashcord theme-code '#ff0066' '#2b2d31'` and paste it at
//! the end of your About Me; Vencord users with the plugin see it too.

use super::{Cx, Info, Plugin, profile_route_user};
use crate::config::Config;
use crate::val::Val;
use regex::Regex;
use std::sync::LazyLock;

pub struct FakeProfileThemes;

static COLORS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[#([a-fA-F0-9]{1,6}),#([a-fA-F0-9]{1,6})\]").unwrap());

/// The hidden `[#primary,#accent]` in a bio.
pub fn decode(bio: &str) -> Option<(i64, i64)> {
    let ascii: String = bio
        .chars()
        .filter(|&c| (0xE0000..=0xE007F).contains(&(c as u32)))
        .filter_map(|c| char::from_u32(c as u32 - 0xE0000))
        .collect();
    let c = COLORS.captures(&ascii)?;
    Some((
        i64::from_str_radix(&c[1], 16).ok()?,
        i64::from_str_radix(&c[2], 16).ok()?,
    ))
}

/// The invisible code for two colours (`#rrggbb`), as Vencord makes it.
pub fn encode(primary: u32, accent: u32) -> String {
    let msg = format!("[#{primary:06x},#{accent:06x}]");
    let hidden: String = msg
        .chars()
        .filter_map(|c| char::from_u32(c as u32 + 0xE0000))
        .collect();
    format!(" {hidden}")
}

impl Plugin for FakeProfileThemes {
    fn info(&self) -> Info {
        Info {
            id: "fake_profile_themes",
            vencord: "FakeProfileThemes",
            about: "Show profile theme colours hidden in About Me (ashcord theme-code makes yours)",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.fake_profile_themes.enabled
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        if profile_route_user(method, route).is_none() {
            return false;
        }
        let Some(p) = body.get_mut("user_profile") else {
            return false;
        };
        if p.get("theme_colors")
            .is_some_and(|t| !t.as_list().is_empty())
            && cx.cfg.plugins.fake_profile_themes.nitro_first
        {
            return false;
        }
        let Some((a, b)) = p.str_at(&["bio"]).and_then(decode) else {
            return false;
        };
        p.set("theme_colors", Val::List(vec![Val::Int(a), Val::Int(b)]));
        // The client only draws the whole theme on Nitro profiles.
        body.set("premium_type", Val::Int(2));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn roundtrip_and_apply() {
        let code = encode(0xff0066, 0x2b2d31);
        assert_eq!(
            decode(&format!("hi there{code}")),
            Some((0xff0066, 0x2b2d31))
        );
        assert_eq!(decode("plain bio"), None);
        let mut w = World::new();
        let mut prof = Val::from_json(
            serde_json::json!({"user_profile": {"bio": format!("hey{code}"), "theme_colors": null}}),
        );
        assert!(FakeProfileThemes.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut prof));
        assert_eq!(
            prof.at(&["user_profile", "theme_colors"])
                .unwrap()
                .as_list(),
            [Val::Int(0xff0066), Val::Int(0x2b2d31)]
        );
        assert_eq!(prof.get("premium_type"), Some(&Val::Int(2)));
        let mut nitro = j(r#"{"user_profile":{"bio":"x","theme_colors":[1,2]}}"#);
        assert!(!FakeProfileThemes.on_response(&mut w.cx(), "GET", "/users/2/profile", &mut nitro));
    }
}
