//! Get told when your account signs in from a new kind of device (Vencord: BetterSessions, its
//! new-session alerts).
//!
//! Discord tells your client which of your sessions are online (desktop, phone, browser, each with its
//! OS). Ashcord remembers every client and OS combination it has seen, in `known-sessions.txt` in the data
//! folder, and sends a desktop notification the first time a new one comes online, such as a browser on
//! Linux when you only use the desktop app on Windows. The first run only learns what's there. Vencord's
//! session names and exact timestamps are UI on the Devices page and aren't part of this.

use super::{Cx, Dispatch, Info, Plugin};
use crate::config::Config;
use crate::val::Val;
use std::collections::BTreeSet;
use std::path::Path;

pub struct BetterSessions;

/// `client/os` of each real session ("all" is Discord's summary entry, not a device).
pub fn kinds(sessions: &Val) -> BTreeSet<String> {
    sessions
        .as_list()
        .iter()
        .filter(|s| s.str_at(&["session_id"]) != Some("all"))
        .filter_map(|s| {
            let client = s.str_at(&["client_info", "client"])?;
            let os = s.str_at(&["client_info", "os"]).unwrap_or("unknown");
            Some(format!("{client}/{os}"))
        })
        .collect()
}

/// Remember the kinds in `file`; return the ones it didn't have (none on the very first run).
pub fn new_kinds(file: &Path, seen_now: &BTreeSet<String>) -> Vec<String> {
    let first_run = !file.exists();
    let known: BTreeSet<String> = std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    let fresh: Vec<String> = seen_now.difference(&known).cloned().collect();
    if first_run || !fresh.is_empty() {
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).ok();
        }
        let all: BTreeSet<&String> = known.iter().chain(&fresh).collect();
        let text: String = all.iter().map(|k| format!("{k}\n")).collect();
        if let Err(e) = std::fs::write(file, text) {
            tracing::warn!("better_sessions: {e}");
        }
    }
    if first_run { Vec::new() } else { fresh }
}

impl Plugin for BetterSessions {
    fn info(&self) -> Info {
        Info {
            id: "better_sessions",
            vencord: "BetterSessions",
            about: "Notification when your account comes online on a new kind of device",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.better_sessions.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if d.event() != Some("SESSIONS_REPLACE") {
            return;
        }
        let Some(sessions) = d.payload.get("d") else {
            return;
        };
        let file = cx.paths.data.join("known-sessions.txt");
        for k in new_kinds(&file, &kinds(sessions)) {
            let (client, os) = k.split_once('/').unwrap_or((&k, "unknown"));
            crate::notify::desktop(
                "New Discord session",
                &format!(
                    "Your account is now online on a {client} client ({os}). If that wasn't you, check Settings → Devices."
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::j;

    #[test]
    fn learns_then_reports_new_kinds() {
        let dir = std::env::temp_dir().join(format!("ashcord-sessions-{}", std::process::id()));
        let file = dir.join("known-sessions.txt");
        let s = j(r#"[{"session_id":"all","client_info":{"client":"unknown"}},
            {"session_id":"a","client_info":{"client":"desktop","os":"windows"}}]"#);
        assert_eq!(
            kinds(&s).into_iter().collect::<Vec<_>>(),
            ["desktop/windows"]
        );
        assert!(
            new_kinds(&file, &kinds(&s)).is_empty(),
            "first run only learns"
        );
        assert!(new_kinds(&file, &kinds(&s)).is_empty());
        let s2 = j(
            r#"[{"session_id":"a","client_info":{"client":"desktop","os":"windows"}},
            {"session_id":"b","client_info":{"client":"web","os":"linux"}}]"#,
        );
        assert_eq!(new_kinds(&file, &kinds(&s2)), ["web/linux"]);
        assert!(new_kinds(&file, &kinds(&s2)).is_empty());
        std::fs::remove_dir_all(dir).ok();
    }
}
