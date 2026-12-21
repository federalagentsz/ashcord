//! Changes to the client's own code, for what data alone can't do: pinned DM sections.
//!
//! Discord's window loads its page and its code from discord.com, through Ashcord. The page gets one
//! more script (`client.js`), and the main bundle gets a few calls to it. If Discord changes its code
//! so that a pattern no longer fits, the bundle goes through untouched and Discord works as usual.

use crate::app::App;
use crate::config::{Config, PinCategory};
use crate::notify;
use anyhow::Result;
use hyper::StatusCode;
use regex::Regex;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

/// Pattern (`ID` = a minified name) and replacement. Each has to match exactly once.
const PATCHES: &[(&str, &str)] = &[
    // The DM list: swap its class for ours, and let that decide the sections.
    (
        r#"(?s)(class (ID) extends (ID)\.Component\{static getDerivedStateFromProps\(\w\)\{let\{children:\w,privateChannelIds:\w\}=\w;.*?jsxs\)\((ID\.ID),\{className:(ID\.ID),children:\[\(0,ID\.jsx\)\("span",\{className:(ID\.ID),.*?sections:)(\[(ID),Math\.max\(ID\.length,1\)\])(.*?\}\})(let ID=function\(\w\)\{let\{density:)"#,
        "${1}this.pinSections?.($8)??$7${9}window.ashcord&&($2=window.ashcord.list($2,{React:$3,Header:$4,container:$5,text:$6}));$10",
    ),
    // The menu of a DM in that list: remember which DM it's for.
    (
        r",(ID)(\.isMultiUserDM\(\)\?\(0,ID\.ID\)\(ID,async)",
        ",window.ashcord&&(window.ashcord.next=$1.id),$1$2",
    ),
    // Opening any menu.
    (
        r#"(function ID\(\w\)\{(ID\.ID)\.dispatch\(\{type:"CONTEXT_MENU_OPEN",contextMenu:\w\}\)\}function (ID)\(\w,\w,\w,\w\)\{)"#,
        "window.ashcord&&(window.ashcord.openMenu=$3,window.ashcord.flux=$2);${1}window.ashcord?.opening();",
    ),
    // Drawing any menu.
    (
        r#"(?s)function (ID)\((\w)\)\{(let\{navId:\w,variant:.*?\.type===(ID\.ID)\)return \w\.push\(\{type:"separator",navigable:!1\}\),\w;if\(\w\.type===(ID\.ID)\)\{.{0,250}?\w\.type===(ID\.ID)\)return)"#,
        "window.ashcord&&(window.ashcord.ui={Menu:$1,Separator:$4,Group:$5,Item:$6});function $1($2){window.ashcord&&($2=window.ashcord.menu($2));$3",
    ),
    // Alt+Up/Down and Alt+Shift+Up/Down go through DMs in the order shown.
    (
        r"(ID=)(ID\.ID\.getPrivateChannelIds\(\))(,ID=__OVERLAY__\?)",
        "${1}window.ashcord?.order($2)??$2$3",
    ),
    (
        r"\?(ID\.ID\.getPrivateChannelIds\(\))(:\(0,ID\.ID\)\(ID,\{withVoiceChannels:)",
        "?(window.ashcord?.order($1)??$1)$2",
    ),
];

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/assets/web\.[0-9a-f]+\.js").unwrap());

/// Added to the bundle's address, so the client's cache keeps ours apart from Discord's and from
/// another version's.
static MARK: LazyLock<String> = LazyLock::new(|| {
    let mut h = DefaultHasher::new();
    PATCHES.hash(&mut h);
    format!("ashcord={:x}", h.finish())
});

pub fn active(cfg: &Config) -> bool {
    cfg.plugins.pin_dms.enabled
}

/// Whether this is the bundle at the address [`page`] gave it.
pub fn is_bundle(path: &str, query: Option<&str>) -> bool {
    query == Some(MARK.as_str()) && BUNDLE.is_match(path)
}

/// Discord's page with our script before its own, or `None` if it's another page.
pub fn page(html: &str) -> Option<String> {
    let first = html.find("<script")?;
    BUNDLE.is_match(html).then(|| {
        format!(
            "{}<script src=\"/ashcord/client.js\"></script>{}",
            &html[..first],
            BUNDLE.replace_all(&html[first..], format!("$0?{}", MARK.as_str()))
        )
    })
}

/// The bundle with every patch, or `None` if one doesn't fit.
pub fn bundle(js: &str) -> Option<String> {
    let mut out = js.to_string();
    for (i, (pattern, with)) in PATCHES.iter().enumerate() {
        let re = Regex::new(&pattern.replace("ID", r"[\w$]+")).expect("patch pattern");
        if re.find_iter(&out).take(2).count() != 1 {
            tracing::warn!("client patch {i} doesn't fit this version of Discord");
            notify::desktop(
                "Ashcord: pinned DM sections are off",
                "Discord changed its code. They come back with an Ashcord update.",
            );
            return None;
        }
        out = re.replace(&out, *with).into_owned();
    }
    Some(out)
}

/// `client.js` with your pins in it.
pub fn script(cfg: &Config) -> Result<String> {
    let data = serde_json::to_string(&cfg.plugins.pin_dms)?;
    Ok(include_str!("client.js").replacen("/*DATA*/null", &data, 1))
}

/// Save the categories of one account, as `client.js` sends them.
pub fn save_pins(app: &App, body: &[u8]) -> StatusCode {
    #[derive(serde::Deserialize)]
    struct Pins {
        user: String,
        categories: Vec<PinCategory>,
    }
    let Ok(new) = serde_json::from_slice::<Pins>(body) else {
        return StatusCode::BAD_REQUEST;
    };
    if new.user.parse::<u64>().is_err() {
        return StatusCode::BAD_REQUEST;
    }
    let saved = app.update_config(|cfg| {
        let pins = &mut cfg.plugins.pin_dms;
        pins.channels.clear();
        pins.categories
            .insert(new.user.clone(), new.categories.clone());
    });
    match saved {
        Ok(()) => StatusCode::NO_CONTENT,
        Err(e) => {
            tracing::warn!("pinned DMs not saved: {e:#}");
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    // Whether the patches fit Discord's real code is checked by `ashcord selftest`.
    #[test]
    fn adds_the_script_only_to_the_client_page() {
        let html = r#"<head><script>x</script><link href="/assets/web.0a1.js"><script defer src="/assets/web.0a1.js"></script>"#;
        let out = page(html).unwrap();
        assert!(out.starts_with(r#"<head><script src="/ashcord/client.js"></script><script>x"#));
        let url = format!("/assets/web.0a1.js?{}", MARK.as_str());
        assert_eq!(out.matches(&url).count(), 2);
        assert!(is_bundle("/assets/web.0a1.js", Some(&MARK)));
        assert!(!is_bundle("/assets/web.0a1.js", None));
        assert!(page("<script src=\"/assets/other.js\"></script>").is_none());
    }

    #[test]
    fn leaves_code_it_does_not_know_alone() {
        for (pattern, _) in PATCHES {
            Regex::new(&pattern.replace("ID", r"[\w$]+")).unwrap();
        }
        assert!(bundle("class J extends r.Component{}").is_none());
    }

    #[test]
    fn saves_pins_for_one_account_and_keeps_the_rest() {
        let mut w = World::new();
        w.cfg.plugins.pin_dms.channels = vec!["20".into()];
        w.cfg
            .plugins
            .pin_dms
            .categories
            .insert("2".into(), vec![PinCategory::default()]);
        let app = App::new(w.paths.clone(), w.cfg.clone(), false).unwrap();
        // Changed on disk, not loaded yet.
        w.cfg.plugins.unindent.enabled = true;
        w.cfg.save(&w.paths.config).unwrap();

        assert_eq!(save_pins(&app, b"{}"), StatusCode::BAD_REQUEST);
        assert_eq!(
            save_pins(&app, br#"{"user":"../x","categories":[]}"#),
            StatusCode::BAD_REQUEST
        );
        let body = r##"{"user":"1","categories":[{"id":"a","name":"Best \"friends\"","color":"#e91e63","collapsed":true,"channels":["20"]}]}"##;
        assert_eq!(save_pins(&app, body.as_bytes()), StatusCode::NO_CONTENT);

        let disk = Config::load(&w.paths.config).unwrap().plugins;
        assert!(disk.unindent.enabled && !app.cfg().plugins.unindent.enabled);
        for pins in [&disk.pin_dms, &app.cfg().plugins.pin_dms] {
            assert!(pins.channels.is_empty());
            assert_eq!(pins.categories.len(), 2);
            let c = &pins.categories["1"][0];
            assert!(c.collapsed && c.name == "Best \"friends\"" && c.channels == ["20"]);
        }
        assert!(
            script(&app.cfg())
                .unwrap()
                .contains(r##""color":"#e91e63""##)
        );
        std::fs::remove_dir_all(&w.paths.data).ok();
    }
}
