//! Blocks Discord's analytics and crash reporting (Vencord: NoTrack).
//!
//! With `allow_badge_tracking` (the default, as in Vencord) the few analytics events Discord counts for
//! badges and quests still go through: games launched and played, and streams you share. Every other
//! event in the same batch is removed first.

use super::{Cx, Info, Plugin, Request};
use crate::config::Config;
use crate::val::Val;

pub struct NoTrack;

fn is_analytics(method: &str, route: &str) -> bool {
    method == "POST" && matches!(route.trim_end_matches('/'), "/science" | "/track")
}

fn is_tracking(method: &str, route: &str) -> bool {
    let r = route.trim_end_matches('/');
    is_analytics(method, route)
        || (method == "POST" && matches!(r, "/metrics" | "/metrics/v2"))
        || r.starts_with("/error-reporting-proxy")
}

/// Vencord's `isBadgeEvent`: game time, and streams you share (not ones you watch).
fn is_badge_event(e: &Val) -> bool {
    let props = e.get("properties");
    let prop = |k: &str| props.and_then(|p| p.str_at(&[k]));
    match e.str_at(&["type"]) {
        Some("launch_game" | "running_game_heartbeat") => true,
        Some("media_session_joined" | "video_stream_started" | "video_stream_ended") => {
            prop("context") == Some("stream") && prop("participant_type") != Some("receiver")
        }
        _ => false,
    }
}

/// Keep only the badge events of an analytics batch. Returns how many are left.
fn keep_badge_events(body: &mut Val) -> usize {
    let Some(events) = body.get_mut("events").and_then(Val::as_list_mut) else {
        return 0;
    };
    events.retain(is_badge_event);
    events.len()
}

impl Plugin for NoTrack {
    fn info(&self) -> Info {
        Info {
            id: "no_track",
            vencord: "NoTrack",
            about: "Block Discord's analytics and crash reports",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.no_track.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_analytics(method, route)
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        if !is_tracking(&req.method, &req.route) {
            return None;
        }
        if cx.cfg.plugins.no_track.allow_badge_tracking
            && is_analytics(&req.method, &req.route)
            && let Some(body) = req.body.as_mut()
        {
            let before = body.get("events").map(|e| e.as_list().len()).unwrap_or(0);
            let left = keep_badge_events(body);
            if left > 0 {
                req.body_changed = left != before;
                return None;
            }
        }
        Some(204)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn matches_tracking_only() {
        assert!(is_tracking("POST", "/science"));
        assert!(is_tracking("POST", "/metrics/v2"));
        assert!(is_tracking("POST", "/error-reporting-proxy/web"));
        assert!(!is_tracking("GET", "/science"));
        assert!(!is_tracking("POST", "/channels/1/messages"));
    }

    fn science(body: &str) -> Request {
        Request {
            method: "POST".into(),
            route: "/science".into(),
            body: Some(j(body)),
            body_changed: false,
            reply: None,
        }
    }

    #[test]
    fn badge_events_get_through_alone() {
        let mut w = World::new();
        let mut req = science(
            r#"{"token":"x","events":[
                {"type":"channel_opened","properties":{}},
                {"type":"running_game_heartbeat","properties":{"game_id":"1"}},
                {"type":"video_stream_started","properties":{"context":"stream","participant_type":"streamer"}},
                {"type":"video_stream_started","properties":{"context":"stream","participant_type":"receiver"}}]}"#,
        );
        assert_eq!(NoTrack.on_request(&mut w.cx(), &mut req), None);
        assert!(req.body_changed);
        let events = req.body.unwrap();
        let kinds: Vec<_> = events
            .get("events")
            .unwrap()
            .as_list()
            .iter()
            .filter_map(|e| e.str_at(&["type"]).map(str::to_string))
            .collect();
        assert_eq!(kinds, ["running_game_heartbeat", "video_stream_started"]);

        // A batch with nothing badge-related is answered locally, as before.
        let mut req = science(r#"{"events":[{"type":"channel_opened"}]}"#);
        assert_eq!(NoTrack.on_request(&mut w.cx(), &mut req), Some(204));

        // Switched off: everything is blocked.
        w.cfg.plugins.no_track.allow_badge_tracking = false;
        let mut req = science(r#"{"events":[{"type":"launch_game"}]}"#);
        assert_eq!(NoTrack.on_request(&mut w.cx(), &mut req), Some(204));
    }
}
