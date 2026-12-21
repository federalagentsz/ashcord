//! Give people names of your own (Vencord: EditUsers). Only you see them, on every server and in DMs.
//! Vencord can also change avatars, banners and colours; from here only names can be.

use super::show_me_your_name::{each_member, has_members};
use super::{Cx, Dispatch, Info, Plugin, is_history, profile_route_user};
use crate::config::Config;
use crate::val::Val;

pub struct EditUsers;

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
    each_member(v, cx.account, &mut |w, member| {
        if let Some(n) = name(Some(w.id)) {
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
            about: "Your own names for people (set in config.toml), seen only by you",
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
