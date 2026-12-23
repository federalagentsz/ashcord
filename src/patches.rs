//! Applies the `patch(...)` calls of `client/*.js` to Discord's code as it passes through.
//!
//! They're written in the scripts, next to the hooks they call, but they run here: the client's window
//! then loads finished code that it can keep in its cache, instead of changing it at every start.

use fancy_regex::{Captures, Regex, RegexBuilder};
use std::ops::Range;
use std::sync::LazyLock;

struct Patch {
    plugin: Option<String>,
    /// Modules that contain this...
    find: String,
    /// ...have this replaced...
    pattern: Regex,
    /// ...everywhere, or only the first time.
    all: bool,
    change: String,
}

pub struct Patches {
    patches: Vec<Patch>,
    /// What `find("a", "b")` in the scripts looks for: the module whose code has all of these.
    wanted: Vec<Vec<String>>,
}

static MODULE: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"[,{](\d+)(?:\([\w$,]*\)\{|:function\([\w$,]*\)\{|:\(?[\w$,]*\)?=>)")
        .unwrap()
});

impl Patches {
    /// Reads the calls in our scripts. They're our own, so one that can't be read is a bug: it panics.
    pub fn read(js: &str) -> Patches {
        let patches = js
            .match_indices("\npatch(")
            .map(|(at, call)| {
                let mut rest = &js[at + call.len()..];
                let plugin = match rest.strip_prefix("null") {
                    Some(after) => {
                        rest = after;
                        None
                    }
                    None => Some(literal(&mut rest).0),
                };
                let (find, _) = literal(&mut rest);
                let (source, flags) = literal(&mut rest);
                let (change, _) = literal(&mut rest);
                let source = source.replace(r"\i", r"[A-Za-z_$][\w$]*");
                let dots = if flags.contains('s') { "(?s)" } else { "" };
                let pattern = RegexBuilder::new(&format!("{dots}{source}"))
                    .backtrack_limit(50_000_000)
                    .build()
                    .unwrap_or_else(|e| panic!("pattern {source}: {e}"));
                let all = flags.contains('g');
                Patch {
                    plugin,
                    find,
                    pattern,
                    all,
                    change,
                }
            })
            .collect();
        let mut wanted: Vec<Vec<String>> = js
            .match_indices("find(")
            .filter(|(at, _)| {
                !js[..*at].ends_with(['.', '_']) && js[at + 5..].starts_with(['"', '\''])
            })
            .map(|(at, call)| {
                let mut rest = &js[at + call.len()..];
                let mut texts = vec![literal(&mut rest).0];
                while rest.starts_with(',') {
                    texts.push(literal(&mut rest).0);
                }
                texts
            })
            .collect();
        wanted.sort();
        wanted.dedup();
        Patches { patches, wanted }
    }

    /// The plugins that have a patch in this file (made by [`Patches::apply`]) with no place for it.
    pub fn misfits(&self, js: &str) -> Vec<&str> {
        let told = js.split_once("window.ashcord?.file(").map(|(_, rest)| {
            let mut json =
                serde_json::Deserializer::from_str(rest).into_iter::<serde_json::Value>();
            json.next().and_then(Result::ok).unwrap_or_default()
        });
        let told = told.unwrap_or_default();
        let list = |key| told[key].as_array().cloned().unwrap_or_default();
        let fit = list("fit");
        let mut plugins: Vec<_> = list("missed")
            .iter()
            .filter(|i| !fit.contains(i))
            .filter_map(|i| self.patches.get(i.as_u64()? as usize)?.plugin.as_deref())
            .collect();
        plugins.dedup();
        plugins
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.patches.len()
    }

    /// One of Discord's code files with our changes. It starts by telling our script which patches found
    /// their place (by number, in the order of the calls) and where the modules it wants are.
    pub fn apply(&self, js: &str) -> String {
        let mut out = String::with_capacity(js.len() + 4096);
        let (mut fit, mut missed) = (vec![], vec![]);
        let mut ids: Vec<Option<u64>> = vec![None; self.wanted.len()];
        let mut done = 0;
        for (id, at) in modules(js) {
            let source = &js[at.clone()];
            for (texts, found) in self.wanted.iter().zip(&mut ids) {
                if texts.iter().all(|t| source.contains(t.as_str())) {
                    // The lowest, like the first of the object's keys.
                    *found = Some(found.map_or(id, |f| f.min(id)));
                }
            }
            let mut code = None;
            for (i, p) in self.patches.iter().enumerate() {
                if !source.contains(&p.find) {
                    continue;
                }
                match p.change(code.as_deref().unwrap_or(source)) {
                    Some(new) => {
                        code = Some(new);
                        fit.push(i);
                    }
                    // Those with `g` are for something in several modules.
                    None if !p.all => missed.push(i),
                    None => {}
                }
            }
            if let Some(code) = code {
                out.push_str(&js[done..at.start]);
                out.push_str(&code);
                done = at.end;
            }
        }
        out.push_str(&js[done..]);
        let ids: serde_json::Map<_, _> = self
            .wanted
            .iter()
            .zip(ids)
            .filter_map(|(texts, id)| Some((texts.join("|"), id?.into())))
            .collect();
        if fit.is_empty() && missed.is_empty() && ids.is_empty() {
            return out;
        }
        let told = serde_json::json!({"fit": fit, "missed": missed, "ids": ids});
        // A file's own "use strict" only counts at its very start.
        let strict = if out.starts_with("\"use strict\";") {
            "\"use strict\";"
        } else {
            ""
        };
        format!("{strict}window.ashcord?.file({told});{out}")
    }
}

impl Patch {
    fn change(&self, code: &str) -> Option<String> {
        let expand = |c: &Captures| {
            let mut out = String::new();
            let mut rest = self.change.as_str();
            while let Some(at) = rest.find('$') {
                out.push_str(&rest[..at]);
                rest = &rest[at + 1..];
                // Like in JavaScript, `$12` is group 12 if there is one, or else group 1 and a 2.
                let digits = rest.bytes().take(2).take_while(u8::is_ascii_digit).count();
                let group = (1..=digits).rev().find_map(|n| {
                    let group = rest[..n].parse().ok()?;
                    (group > 0 && group < c.len()).then_some((n, group))
                });
                let (used, text) = match group {
                    Some((n, group)) => (n, c.get(group).map_or("", |m| m.as_str())),
                    None if rest.starts_with('&') => (1, c.get(0).unwrap().as_str()),
                    None => (0, "$"),
                };
                out.push_str(text);
                rest = &rest[used..];
            }
            out + rest
        };
        let times = if self.all { 0 } else { 1 };
        match self.pattern.try_replacen(code, times, expand) {
            Ok(std::borrow::Cow::Owned(new)) => Some(new),
            Ok(_) => None,
            Err(e) => {
                tracing::warn!("looking for {}: {e}", self.find);
                None
            }
        }
    }
}

/// The modules in a file: their number and where their code is.
fn modules(js: &str) -> Vec<(u64, Range<usize>)> {
    let starts: Vec<_> = MODULE
        .captures_iter(js)
        .filter_map(|c| Some((c[1].parse().ok()?, c.get(1)?.start())))
        .collect();
    let ends = starts.iter().skip(1).map(|s| s.1).chain([js.len()]);
    starts
        .iter()
        .zip(ends)
        .map(|(s, end)| (s.0, s.1..end))
        .collect()
}

/// Takes a string or a regular expression (its source and flags) from JavaScript that starts with one,
/// after commas, spaces and comments.
fn literal(js: &mut &str) -> (String, String) {
    loop {
        *js = js.trim_start_matches([',', ' ', '\n']);
        if !js.starts_with("//") {
            break;
        }
        *js = &js[js.find('\n').unwrap()..];
    }
    let quote = js.chars().next().unwrap();
    assert!(
        "\"'/".contains(quote),
        "no literal at {}",
        &js[..40.min(js.len())]
    );
    let (mut text, mut class) = (String::new(), false);
    let mut chars = js.char_indices().skip(1);
    let end = loop {
        let (i, c) = chars.next().unwrap();
        match c {
            '\\' => {
                let next = chars.next().unwrap().1;
                if quote == '/' {
                    text.push('\\');
                } else {
                    assert!("\\\"'".contains(next), "escape \\{next} isn't supported");
                }
                text.push(next);
                continue;
            }
            '[' => class = true,
            ']' => class = false,
            _ if c == quote && !(quote == '/' && class) => break i + 1,
            _ => {}
        }
        text.push(c);
    };
    let flags = if quote == '/' {
        js[end..]
            .chars()
            .take_while(char::is_ascii_lowercase)
            .collect()
    } else {
        String::new()
    };
    *js = &js[end + flags.len()..];
    (text, flags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_only_the_modules_that_a_patch_is_for() {
        let p = Patches::read(
            r#"
patch("a", 'say:"hi"', /say:(\i)?"hi"(?=,(\i))/, "$&,to:our($2)"); find("b/", 'it"s');
patch(null, "more", // why
  /[/x]+(\d)/g, "<$1$>");
patch("c", "more", /nowhere/, "");
patch("d", "ten", /(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)/, "$10$1$11$0");
"#,
        );
        assert_eq!((p.patches.len(), p.wanted.len()), (4, 1));
        let js = r#""use strict";push([[1],{12(e,t){say:"hi",w;say:"hi",w},3(e){say:"ho"},45:(e)=>{more/1x2 b/it"s}}])"#;
        assert_eq!(
            p.apply(js),
            r#""use strict";window.ashcord?.file({"fit":[0,1],"missed":[2],"ids":{"b/|it\"s":45}});"use strict";push([[1],{12(e,t){say:"hi",to:our(w),w;say:"hi",w},3(e){say:"ho"},45:(e)=>{more<1$><2$> b/it"s}}])"#
        );
        assert_eq!(p.misfits(&p.apply(js)), ["c"]);
        assert_eq!(p.apply("({3(e){}})"), "({3(e){}})");
        assert!(
            p.apply("{1(){ten abcdefghij}")
                .ends_with("{1(){ten jaa1$0}")
        );
    }
}
