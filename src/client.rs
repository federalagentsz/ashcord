//! Changes to the client's own code, for what data alone can't do: buttons, menus and a settings page.
//!
//! Discord's window loads its page and its code from discord.com, through Ashcord. The page gets one
//! more script (`client/*.js`), and the main bundle hands it each part of the code before running it. If
//! Discord changes so that this no longer fits, its code goes through untouched and works as usual.

use crate::app::App;
use crate::config::Config;
use crate::notify;
use crate::web;
use anyhow::Result;
use hyper::StatusCode;
use regex::Regex;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Discord's function that runs one of its modules the first time it's needed (`ID` = a minified name).
/// Each module goes through `ashcord.module` first, which applies the changes in `client/*.js`.
static RUNTIME: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = r"(function ID\(\w\)\{var ID=ID\[\w\];if\(void 0!==ID\)return ID\.exports;var ID=ID\[(\w)\]=\{id:\w,exports:\{\}\};return )(ID)\[\w\](\.call\(ID\.exports,ID,ID\.exports,(ID)\))";
    Regex::new(&pattern.replace("ID", r"[\w$]+")).unwrap()
});

/// Added to the bundle's address, so the client's cache keeps ours apart from Discord's.
const MARK: &str = "ashcord=2";

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"/assets/web\.[0-9a-f]+\.js").unwrap());

/// Discord's code was there, but had no place for our hook.
static MISFIT: AtomicBool = AtomicBool::new(false);

pub fn active(cfg: &Config) -> bool {
    cfg.ui
}

/// Whether our script can show things, as far as is known.
pub fn draws(cfg: &Config) -> bool {
    cfg.ui && !MISFIT.load(Ordering::Relaxed)
}

/// Whether this is the bundle at the address [`page`] gave it.
pub fn is_bundle(path: &str, query: Option<&str>) -> bool {
    query == Some(MARK) && BUNDLE.is_match(path)
}

/// Discord's page with our script before its own, or `None` if it's another page.
pub fn page(html: &str) -> Option<String> {
    let first = html.find("<script")?;
    BUNDLE.is_match(html).then(|| {
        format!(
            "{}<script src=\"/ashcord/client.js\"></script>{}",
            &html[..first],
            BUNDLE.replace_all(&html[first..], format!("$0?{}", MARK))
        )
    })
}

/// The bundle with our hook in it, or `None` if there's no place for it.
pub fn bundle(js: &str) -> Option<String> {
    let new = hook(js);
    MISFIT.store(new.is_none(), Ordering::Relaxed);
    if new.is_none() {
        tracing::warn!("the client's code has changed: no buttons, menus or settings page");
        notify::desktop(
            "Ashcord's buttons and menus are off",
            "Discord changed its code. They come back with an Ashcord update.",
        );
    }
    new
}

fn hook(js: &str) -> Option<String> {
    let with = "${1}(window.ashcord?.module($3,$2,$5)??$3[$2])$4";
    (RUNTIME.find_iter(js).take(2).count() == 1).then(|| RUNTIME.replace(js, with).into_owned())
}

/// Our script, with the plugins and their settings in it.
pub fn script(app: &App) -> Result<String> {
    let list: Vec<_> = app
        .plugins
        .iter()
        .map(|p| {
            let i = p.info();
            // Discord's connection only goes through a plugin that was on when it was made.
            let reload = p.uses_gateway();
            serde_json::json!({"id": i.id, "name": i.vencord, "about": i.about, "reload": reload})
        })
        .collect();
    let data = serde_json::json!({"plugins": app.cfg().plugins, "list": list});
    Ok(format!(
        "(() => {{\n\"use strict\";\nconst data = {data};\n{}\n}})();",
        concat!(
            include_str!("client/core.js"),
            include_str!("client/plugins.js"),
            include_str!("client/tweaks.js"),
            include_str!("client/pin_dms.js"),
            include_str!("client/settings.js"),
        )
    ))
}

/// The plugins' settings, for our script to notice changes made elsewhere.
pub fn settings(app: &App) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec(&app.cfg().plugins)?)
}

/// Someone's reviews on ReviewDB. Our script can't ask for them itself: Discord's page only lets it
/// talk to Discord.
pub async fn reviews(user: &str) -> Result<Vec<u8>> {
    let user: u64 = user.parse()?;
    let path = format!("/api/reviewdb/users/{user}/reviews");
    Ok(serde_json::to_vec(
        &web::get_json("manti.vendicated.dev", &path).await?,
    )?)
}

/// Change settings of one plugin, as our script sends them: `{"id": "pin_dms", "set": {"order": "custom"}}`.
pub fn save(app: &App, body: &[u8]) -> StatusCode {
    #[derive(serde::Deserialize)]
    struct Change {
        id: String,
        set: serde_json::Map<String, serde_json::Value>,
    }
    let Ok(new) = serde_json::from_slice::<Change>(body) else {
        return StatusCode::BAD_REQUEST;
    };
    match app.update_config(|cfg| cfg.set_plugin(&new.id, &new.set)) {
        Ok(()) => {
            // What the client keeps from before may have gone through the plugin, or not.
            let mut plugins = app.plugins.iter();
            if new.set.contains_key("enabled")
                && plugins.any(|p| p.info().id == new.id && p.uses_gateway())
            {
                app.account.lock().unwrap().stale = true;
            }
            StatusCode::NO_CONTENT
        }
        Err(e) => {
            tracing::warn!("settings of {} not saved: {e:#}", new.id);
            StatusCode::BAD_REQUEST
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
        let url = format!("/assets/web.0a1.js?{}", MARK);
        assert_eq!(out.matches(&url).count(), 2);
        assert!(is_bundle("/assets/web.0a1.js", Some(MARK)));
        assert!(!is_bundle("/assets/web.0a1.js", None));
        assert!(page("<script src=\"/assets/other.js\"></script>").is_none());
    }

    #[test]
    fn hooks_the_function_that_runs_modules() {
        let js = r#"let m={},c={};function r(e){var n=c[e];if(void 0!==n)return n.exports;var t=c[e]={id:e,exports:{}};return m[e].call(t.exports,t,t.exports,r),t.exports}"#;
        let out = hook(js).unwrap();
        assert!(out.contains(
            "return (window.ashcord?.module(m,e,r)??m[e]).call(t.exports,t,t.exports,r),"
        ));
        assert!(hook("class J extends r.Component{}").is_none());
    }

    #[test]
    fn saves_one_plugins_settings_and_keeps_the_rest() {
        let mut w = World::new();
        w.cfg.plugins.pin_dms.order = "custom".into();
        let app = App::new(w.paths.clone(), w.cfg.clone(), false).unwrap();
        // Changed on disk, not loaded yet.
        w.cfg.plugins.unindent.enabled = true;
        w.cfg.save(&w.paths.config).unwrap();

        let bad = [
            "{}",
            r#"{"id":"nope","set":{}}"#,
            r#"{"id":"pin_dms","set":{"order":5}}"#,
        ];
        for body in bad {
            assert_eq!(save(&app, body.as_bytes()), StatusCode::BAD_REQUEST);
        }
        let body = r##"{"id":"pin_dms","set":{"categories":{"1":[{"id":"a","name":"Best \"friends\"","color":"#e91e63","collapsed":true,"channels":["20"]}]}}}"##;
        assert_eq!(save(&app, body.as_bytes()), StatusCode::NO_CONTENT);

        let disk = Config::load(&w.paths.config).unwrap().plugins;
        assert!(disk.unindent.enabled && !app.cfg().plugins.unindent.enabled);
        for pins in [&disk.pin_dms, &app.cfg().plugins.pin_dms] {
            let c = &pins.categories["1"][0];
            assert!(c.collapsed && c.name == "Best \"friends\"" && c.channels == ["20"]);
            assert_eq!(pins.order, "custom");
        }
        assert!(script(&app).unwrap().contains(r##""color":"#e91e63""##));
        std::fs::remove_dir_all(&w.paths.data).ok();
    }
}
