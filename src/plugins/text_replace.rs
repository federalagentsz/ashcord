//! Replace text in messages you send (Vencord: TextReplace).
//!
//! Rules in `config.toml`, applied in order to messages you send or edit:
//!
//! ```toml
//! [[plugins.text_replace.rules]]
//! find = "shrug"
//! replace = "¯\\_(ツ)_/¯"
//!
//! [[plugins.text_replace.rules]]
//! find = "\\bteh\\b"
//! replace = "the"
//! regex = true
//! ```

use super::{Cx, Info, Plugin, Request, message_route_channel, outgoing_text};
use crate::config::{Config, ReplaceRule};
use crate::val::Val;

pub struct TextReplace;

pub fn apply(rules: &[ReplaceRule], text: &str) -> String {
    rules
        .iter()
        .filter(|r| !r.find.is_empty())
        .fold(text.to_string(), |t, r| {
            if !r.regex {
                return t.replace(&r.find, &r.replace);
            }
            match regex::Regex::new(&r.find) {
                Ok(re) => re.replace_all(&t, r.replace.as_str()).into_owned(),
                Err(e) => {
                    tracing::warn!("text_replace: bad pattern {:?}: {e}", r.find);
                    t
                }
            }
        })
}

/// What the settings page asks for: a text after the rules, and which patterns can't be read.
pub fn try_out(rules: &[ReplaceRule], text: &str) -> serde_json::Value {
    let bad: Vec<_> = rules
        .iter()
        .filter(|r| r.regex && regex::Regex::new(&r.find).is_err())
        .map(|r| &r.find)
        .collect();
    serde_json::json!({"text": apply(rules, text), "bad": bad})
}

impl Plugin for TextReplace {
    fn info(&self) -> Info {
        Info {
            id: "text_replace",
            vencord: "TextReplace",
            about: "Find-and-replace rules (text or regex) for messages you send",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.text_replace.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        matches!(method, "POST" | "PATCH") && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (body, text) = outgoing_text(req)?;
        let fixed = apply(&cx.cfg.plugins.text_replace.rules, &text);
        if fixed != text {
            body.set("content", Val::Str(fixed));
            req.body_changed = true;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(find: &str, replace: &str, regex: bool) -> ReplaceRule {
        ReplaceRule {
            find: find.into(),
            replace: replace.into(),
            regex,
        }
    }

    #[test]
    fn text_and_regex_rules() {
        let rules = [
            rule("shrug", r"¯\_(ツ)_/¯", false),
            rule(r"\bteh\b", "the", true),
            rule("(", "x", true),
        ];
        assert_eq!(apply(&rules, "teh cat shrug"), r"the cat ¯\_(ツ)_/¯");
        assert_eq!(
            apply(&[rule(r"(\w+)@(\w+)", "$2 at $1", true)], "me@home"),
            "home at me"
        );
    }
}
