//! Changes to the client's own code, for what data alone can't do: buttons, menus and a settings page.
//!
//! Discord's window loads its page and its code from discord.com, through Ashcord. The page gets one
//! more script (`client/*.js`), and Discord's code gets calls to it (see patches.rs). If Discord changes
//! so that this no longer fits, its code goes through untouched and works as usual.

use crate::app::App;
use crate::config::Config;
use crate::notify;
use crate::patches::Patches;
use crate::web;
use anyhow::Result;
use hyper::StatusCode;
use regex::Regex;
use std::hash::{Hash, Hasher};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Our script.
const SCRIPT: &str = concat!(
    include_str!("client/core.js"),
    include_str!("client/plugins.js"),
    include_str!("client/tweaks.js"),
    include_str!("client/pin_dms.js"),
    include_str!("client/settings.js"),
);

pub static PATCHES: LazyLock<Patches> = LazyLock::new(|| Patches::read(SCRIPT));

/// Where the main bundle has its function that gives a module's exports. Our script needs it.
static RUNTIME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b([\w$]+)\.m=[\w$]+,([\w$]+)\.c=[\w$]+,").unwrap());

/// Added to the address of Discord's code, so the client's cache keeps ours apart from Discord's and
/// from that of other versions of Ashcord.
static MARK: LazyLock<String> = LazyLock::new(|| {
    let mut hash = std::hash::DefaultHasher::new();
    SCRIPT.hash(&mut hash);
    format!("ashcord={:x}", hash.finish())
});

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^/assets/web\.[0-9a-f]+\.js$").unwrap());
static CODE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/assets/[\w.-]+\.js\b").unwrap());

/// Discord's code was there, but had no place for our script, or didn't run with our changes.
static MISFIT: AtomicBool = AtomicBool::new(false);

/// Whether our script can show things, as far as is known.
pub fn draws(cfg: &Config) -> bool {
    cfg.ui && !MISFIT.load(Ordering::Relaxed)
}

/// Whether this is code at the address that [`page`] or our script gave it.
pub fn is_code(path: &str, query: Option<&str>) -> bool {
    query.is_some_and(|q| q.starts_with(MARK.as_str())) && CODE.is_match(path)
}

/// Discord's page with our script before its own, or `None` if it's another page.
pub fn page(html: &str) -> Option<String> {
    let first = html.find("<script")?;
    html.contains("/assets/web.").then(|| {
        format!(
            "{}<script src=\"/ashcord/client.js\"></script>{}",
            &html[..first],
            CODE.replace_all(&html[first..], format!("$0?{}", *MARK))
        )
    })
}

/// A file of Discord's code with our changes, or `None` if it's the main bundle and has no place for them.
pub fn code(path: &str, js: &str) -> Option<String> {
    if !BUNDLE.is_match(path) {
        return Some(PATCHES.apply(js));
    }
    let hooked = hook(js);
    if hooked.is_none() {
        misfit("the main bundle has no place for our script");
    }
    Some(PATCHES.apply(&hooked?))
}

fn hook(js: &str) -> Option<String> {
    (RUNTIME.captures_iter(js).filter(|c| c[1] == c[2]).count() == 1).then(|| {
        RUNTIME
            .replace(js, "${0}window.ashcord?.ready($1),")
            .into_owned()
    })
}

/// Leave Discord as it is from here on, and say so.
pub fn misfit(why: &str) {
    if !MISFIT.swap(true, Ordering::Relaxed) {
        tracing::warn!("no buttons, menus or settings page: {why}");
        notify::desktop(
            "Ashcord's buttons and menus are off",
            "Discord changed its code. They come back with an Ashcord update.",
        );
    }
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
    let data = serde_json::json!({"plugins": app.cfg().plugins, "list": list, "mark": *MARK});
    Ok(format!(
        "(() => {{\n\"use strict\";\nconst data = {data};\n{SCRIPT}\n}})();"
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
        let html = r#"<head><script>x</script><link href="/assets/1.0a1.js"><script defer src="/assets/web.0a1.js"></script><link href="/assets/web.css">"#;
        let out = page(html).unwrap();
        assert!(out.starts_with(r#"<head><script src="/ashcord/client.js"></script><script>x"#));
        for file in ["1.0a1", "web.0a1"] {
            assert!(out.contains(&format!("\"/assets/{file}.js?{}\"", *MARK)));
            assert!(is_code(&format!("/assets/{file}.js"), Some(&MARK)));
        }
        assert!(out.contains("\"/assets/web.css\""));
        assert!(!is_code("/assets/web.0a1.js", None));
        assert!(page("<script src=\"/assets/other.js\"></script>").is_none());
    }

    #[test]
    fn hands_our_script_the_function_that_gives_modules() {
        let out = hook("return n.exports}p.m=h,p.c=I,t=1").unwrap();
        assert!(out.ends_with("p.m=h,p.c=I,window.ashcord?.ready(p),t=1"));
        assert!(hook("class J extends r.Component{}").is_none());
        // Every patch in the scripts can be read.
        let calls = Regex::new(r"\bpatch\(").unwrap();
        assert_eq!(PATCHES.len(), calls.find_iter(SCRIPT).count());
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
