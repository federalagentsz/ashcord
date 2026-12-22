//! Give people names of your own (Vencord: EditUsers). Only you see them, on every server and in DMs.
//! Vencord can also change avatars, banners and colours; from here only names can be.

use super::{Cx, Dispatch, Info, Plugin, is_history, profile_route_user};
use crate::config::Config;
use crate::val::Val;

pub struct EditUsers;

/// Events that carry server members.
fn has_members(event: Option<&str>) -> bool {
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

/// Visit every server member in a payload, with the ID of its user: members name their user themselves,
/// except in messages (the author) and mentions (the user around them).
fn each_member(v: &mut Val, f: &mut dyn FnMut(u64, &mut Val)) {
    v.walk_maps(&mut |m| {
        if m.get("roles").is_some()
            && let Some(id) = m.id_at(&["user", "id"]).or_else(|| m.id_at(&["user_id"]))
        {
            f(id, m);
        }
        let owner = match m.get("author") {
            Some(a) => a.id_at(&["id"]),
            None if m.get("username").is_some() => m.id_at(&["id"]),
            None => None,
        };
        if let (Some(id), Some(member)) = (owner, m.get_mut("member"))
            && member.get("roles").is_some()
            && member.get("user").is_none()
        {
            f(id, member);
        }
    });
}

fn rename(cx: &Cx, v: &mut Val) -> bool {
    let names = &cx.cfg.plugins.edit_users.names;
    if names.is_empty() {
        return false;
    }
    // Your own name stays, so that editing your profile doesn't save the change.
    let name = |id: Option<u64>| {
        id.filter(|_| !cx.account.is_me(id))
            .and_then(|id| names.get(&id.to_string()))
    };
    let mut changed = false;
    v.walk_maps(&mut |m| {
        if m.get("username").is_some()
            && let Some(n) = name(m.id_at(&["id"]))
        {
            m.set("global_name", Val::Str(n.clone()));
            changed = true;
        }
    });
    each_member(v, &mut |id, member| {
        if let Some(n) = name(Some(id)) {
            member.set("nick", Val::Str(n.clone()));
            changed = true;
        }
    });
    changed
}

impl Plugin for EditUsers {
    fn info(&self) -> Info {
        Info {
            id: "edit_users",
            vencord: "EditUsers",
            about: "Right-click someone to give them a name that only you see",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.edit_users.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        let t = d.event();
        if (has_members(t)
            || matches!(
                t,
                Some("PRESENCE_UPDATE" | "RELATIONSHIP_ADD" | "CHANNEL_CREATE" | "USER_UPDATE")
            ))
            && let Some(data) = d.data()
            && rename(cx, data)
        {
            d.changed = true;
        }
    }
    fn wants_response(&self, method: &str, route: &str) -> bool {
        is_history(method, route) || profile_route_user(method, route).is_some()
    }
    fn on_response(&self, cx: &mut Cx, method: &str, route: &str, body: &mut Val) -> bool {
        self.wants_response(method, route) && rename(cx, body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn renames_users_and_members() {
        let mut w = World::new();
        w.account.user_id = Some(1);
        for id in ["1", "2"] {
            let names = &mut w.cfg.plugins.edit_users.names;
            names.insert(id.into(), "Dentist".into());
        }
        let d = w.dispatch(
            &EditUsers,
            r#"{"op":0,"t":"MESSAGE_CREATE","d":{"id":"9","channel_id":"11","content":"x",
                "author":{"id":"2","username":"bo"},"member":{"nick":"Captain","roles":[]},
                "mentions":[{"id":"1","username":"me","global_name":"Me"}]}}"#,
        );
        assert_eq!(d.payload.str_at(&["d", "member", "nick"]), Some("Dentist"));
        assert_eq!(
            d.payload.str_at(&["d", "author", "global_name"]),
            Some("Dentist")
        );
        let me = &d.payload.at(&["d", "mentions"]).unwrap().as_list()[0];
        assert_eq!(me.str_at(&["global_name"]), Some("Me"));
    }
}
