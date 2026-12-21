//! Show usernames next to server nicknames (Vencord: ShowMeYourName).
//!
//! Vencord changes how chat draws names. Here the nickname itself is changed as your client receives it,
//! so it shows everywhere on a server: chat, member list, mentions. DMs have no nicknames and stay as
//! they are. Your own name is left alone, so editing your profile doesn't save the change.

use super::{Cx, Dispatch, Info, Plugin, profile_route_user};
use crate::config::Config;
use crate::state::Account;
use crate::val::Val;

pub struct ShowMeYourName;

/// Events that carry server members.
pub fn has_members(event: Option<&str>) -> bool {
    matches!(
        event,
        Some(
            "READY"
                | "READY_SUPPLEMENTAL"
                | "GUILD_CREATE"
                | "GUILD_MEMBER_ADD"
                | "GUILD_MEMBER_UPDATE"
                | "GUILD_MEMBERS_CHUNK"
                | "GUILD_MEMBER_LIST_UPDATE"
                | "MESSAGE_CREATE"
                | "MESSAGE_UPDATE"
                | "VOICE_STATE_UPDATE"
                | "TYPING_START"
                | "PASSIVE_UPDATE_V2"
                | "THREAD_MEMBERS_UPDATE"
                | "THREAD_MEMBER_LIST_UPDATE"
        )
    )
}

pub struct Who {
    pub id: u64,
    pub username: Option<String>,
    pub global_name: Option<String>,
}

fn who(u: &Val) -> Option<Who> {
    Some(Who {
        id: u.id_at(&["id"])?,
        username: u.str_at(&["username"]).map(str::to_string),
        global_name: u.str_at(&["global_name"]).map(str::to_string),
    })
}

/// Visit every server member in a payload, with the user it belongs to: members name their user
/// themselves, except in messages (the author) and mentions (the user around them).
pub fn each_member(v: &mut Val, account: &Account, f: &mut dyn FnMut(Who, &mut Val)) {
    v.walk_maps(&mut |m| {
        if m.get("roles").is_some() {
            if let Some(w) = m.get("user").and_then(who) {
                f(w, m);
            } else if let Some(id) = m.id_at(&["user_id"]) {
                let w = Who {
                    id,
                    username: account.handles.get(&id).cloned(),
                    global_name: account.user_names.get(&id).cloned(),
                };
                f(w, m);
            }
        }
        let owner = match m.get("author") {
            Some(a) => who(a),
            None if m.get("username").is_some() => who(m),
            None => None,
        };
        if let (Some(w), Some(member)) = (owner, m.get_mut("member"))
            && member.get("roles").is_some()
            && member.get("user").is_none()
        {
            f(w, member);
        }
    });
}

fn label(mode: &str, shown: &str, username: &str) -> String {
    if mode == "user" || shown.eq_ignore_ascii_case(username) {
        username.to_string()
    } else if mode == "nick-user" {
        format!("{shown} ({username})")
    } else {
        format!("{username} ({shown})")
    }
}

fn rename(cx: &Cx, v: &mut Val) -> bool {
    let mode = &cx.cfg.plugins.show_me_your_name.mode;
    let mut changed = false;
    each_member(v, cx.account, &mut |w, member| {
        let Some(username) = w.username.filter(|_| !cx.account.is_me(Some(w.id))) else {
            return;
        };
        let shown = member
            .str_at(&["nick"])
            .map(str::to_string)
            .or(w.global_name)
            .unwrap_or_else(|| username.clone());
        member.set("nick", Val::Str(label(mode, &shown, &username)));
        changed = true;
    });
    changed
}

impl Plugin for ShowMeYourName {
    fn info(&self) -> Info {
        Info {
            id: "show_me_your_name",
            vencord: "ShowMeYourName",
            about: "Usernames next to nicknames on servers",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.show_me_your_name.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if has_members(d.event())
            && let Some(data) = d.data()
            && rename(cx, data)
        {
            d.changed = true;
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        profile_route_user(method, route).is_some() && rename(cx, body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn finds_members_wherever_they_are() {
        let mut w = World::new();
        let d = w.dispatch(
            &ShowMeYourName,
            r#"{"op":0,"t":"READY","d":{"user":{"id":"1","username":"me"},
                "users":[{"id":"2","username":"bo_99","global_name":"Bo"}],
                "merged_members":[[{"user_id":"1","nick":"Boss","roles":[]},{"user_id":"2","nick":null,"roles":[]}]]}}"#,
        );
        let l = d.payload.at(&["d", "merged_members"]).unwrap().as_list()[0].as_list();
        assert_eq!(l[0].str_at(&["nick"]), Some("Boss"), "not your own");
        assert_eq!(l[1].str_at(&["nick"]), Some("bo_99 (Bo)"));

        w.cfg.plugins.show_me_your_name.mode = "nick-user".into();
        let d = w.dispatch(
            &ShowMeYourName,
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"9","channel_id":"11","content":"x",
                "author":{"id":"2","username":"bo_99"},"member":{"nick":"Captain","roles":[]},
                "mentions":[{"id":"3","username":"cy","global_name":"Cy","member":{"nick":null,"roles":[]}}]}}"#,
        );
        assert_eq!(
            d.payload.str_at(&["d", "member", "nick"]),
            Some("Captain (bo_99)")
        );
        let m = &d.payload.at(&["d", "mentions"]).unwrap().as_list()[0];
        assert_eq!(m.str_at(&["member", "nick"]), Some("cy"), "same name once");
    }
}
