//! Open links to Spotify, Steam, Epic Games, Tidal and Apple Music in their apps (Vencord: OpenInApp).
//!
//! The client asks Ashcord to open the link (`/ashcord/open`), because Discord's window only opens web
//! pages. Only addresses made here from those sites' own links are ever opened.

use super::{Info, Plugin};
use crate::config::OpenInApp as Options;
use regex::Regex;
use std::process::{Command, Stdio};
use std::sync::LazyLock;

pub struct OpenInApp;

impl Plugin for OpenInApp {
    fn info(&self) -> Info {
        Info {
            id: "open_in_app",
            vencord: "OpenInApp",
            about: "Links to Spotify, Steam, Epic Games, Tidal and Apple Music open in their apps",
        }
    }
}

type Rule = (fn(&Options) -> bool, Regex, &'static str);

static RULES: LazyLock<[Rule; 5]> = LazyLock::new(|| {
    let re = |r| Regex::new(r).unwrap();
    [
        (
            |o| o.spotify,
            re(
                r"^https://open\.spotify\.com/(?:intl-[a-z]{2}/)?(track|album|artist|playlist|user|episode|show|prerelease)/([\w.-]+)(?:\?.*)?$",
            ),
            "spotify:$1:$2",
        ),
        (
            |o| o.steam,
            re(
                r"^(https://(?:steamcommunity|store\.steampowered|help\.steampowered)\.com/[\w./?=&%-]*)$",
            ),
            "steam://openurl/$1",
        ),
        (
            |o| o.epic,
            re(r"^https://store\.epicgames\.com/([\w./-]+)(?:\?.*)?$"),
            "com.epicgames.launcher://store/$1",
        ),
        (
            |o| o.tidal,
            re(
                r"^https://(?:listen\.)?tidal\.com/(?:browse/)?(track|album|artist|playlist|user|video|mix)/([a-f0-9-]+)(?:[/?].*)?$",
            ),
            "tidal://$1/$2",
        ),
        (
            |o| o.apple_music,
            re(
                r"^https://(?:geo\.)?(music\.apple\.com/(?:[a-z]{2}/)?(?:album|artist|playlist|song|curator)/[\w./%-]+(?:\?i=\d+)?)(?:[?&].*)?$",
            ),
            "itunes://$1",
        ),
    ]
});

/// The address that opens `link` in its app, if it has one.
fn address(o: &Options, link: &str) -> Option<String> {
    let (_, rule, app) = RULES.iter().find(|r| (r.0)(o) && r.1.is_match(link))?;
    Some(rule.replace(link, *app).into_owned())
}

/// Whether the system took it.
pub fn open(o: &Options, link: &str) -> bool {
    let Some(address) = address(o, link).filter(|_| o.enabled) else {
        return false;
    };
    let mut c = if cfg!(windows) {
        let mut c = Command::new("rundll32");
        c.arg("url.dll,FileProtocolHandler");
        c
    } else {
        Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        })
    };
    let c = c
        .arg(&address)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // Without the app, these tell so by failing (Windows shows its own message).
    c.status().is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn makes_app_addresses() {
        let mut o = Options::default();
        let at = |o: &Options, link| address(o, link).unwrap_or_default();
        assert_eq!(
            at(&o, "https://open.spotify.com/intl-de/track/4uL?si=1"),
            "spotify:track:4uL"
        );
        assert_eq!(
            at(&o, "https://store.steampowered.com/app/620/"),
            "steam://openurl/https://store.steampowered.com/app/620/"
        );
        assert_eq!(
            at(&o, "https://store.epicgames.com/en-US/p/fortnite"),
            "com.epicgames.launcher://store/en-US/p/fortnite"
        );
        assert_eq!(
            at(&o, "https://tidal.com/browse/track/12?u"),
            "tidal://track/12"
        );
        assert_eq!(
            at(&o, "https://music.apple.com/us/album/x/1?i=2&uo=4"),
            "itunes://music.apple.com/us/album/x/1?i=2"
        );
        for bad in [
            "https://evil.com/open.spotify.com/track/1",
            "steam://run/1",
            "https://open.spotify.com/track/1 & calc",
            "https://steamcommunity.com/\" x",
        ] {
            assert_eq!(address(&o, bad), None, "{bad}");
        }
        o.spotify = false;
        assert_eq!(address(&o, "https://open.spotify.com/track/4uL"), None);
    }
}
