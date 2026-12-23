//! Upload files under random names (Vencord: AnonymiseFileNames).
//!
//! Files you upload get a random 7-letter name; the extension and a `SPOILER_` prefix are kept.
//! Today's client first asks for a place to upload to, then lists the uploads in the message. Both name the file.

use super::{Cx, Info, Plugin, Request};
use crate::config::Config;
use crate::val::Val;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

pub struct AnonymiseFileNames;

fn is_send(method: &str, route: &str) -> bool {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    matches!(method, "POST" | "PATCH") && matches!(seg.as_slice(), ["channels", _, "messages", ..])
}

fn is_upload(method: &str, route: &str) -> bool {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    method == "POST" && matches!(seg.as_slice(), ["channels", _, "attachments"])
}

fn random_name(len: usize) -> String {
    const ABC: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    // Each RandomState is freshly seeded by the OS, which is all the randomness a filename needs.
    let mut h = RandomState::new().build_hasher();
    (0..len)
        .map(|i| {
            h.write_usize(i);
            ABC[(h.finish() % ABC.len() as u64) as usize] as char
        })
        .collect()
}

pub fn anonymise(name: &str, o: &crate::config::AnonymiseFileNames) -> String {
    let (spoiler, rest) = match name.strip_prefix("SPOILER_") {
        Some(r) => ("SPOILER_", r),
        None => ("", name),
    };
    let lower = rest.to_ascii_lowercase();
    let ext = if let Some(i) = lower.find(".tar.") {
        &rest[i..]
    } else {
        rest.rfind('.')
            .filter(|&i| i > 0)
            .map_or("", |i| &rest[i..])
    };
    let fresh = match o.method.as_str() {
        "consistent" => o.consistent_name.clone(),
        "timestamp" => std::time::UNIX_EPOCH
            .elapsed()
            .map_or(0, |d| d.as_millis())
            .to_string(),
        _ => random_name(o.random_length.clamp(1, 100) as usize),
    };
    format!("{spoiler}{fresh}{ext}")
}

impl Plugin for AnonymiseFileNames {
    fn info(&self) -> Info {
        Info {
            id: "anonymise_file_names",
            vencord: "AnonymiseFileNames",
            about: "Files you upload get other names",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.anonymise_file_names.enabled
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        is_send(method, route) || is_upload(method, route)
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let upload = is_upload(&req.method, &req.route);
        if !upload && !is_send(&req.method, &req.route) {
            return None;
        }
        let list = if upload { "files" } else { "attachments" };
        let atts = req.body.as_mut()?.get_mut(list)?.as_list_mut()?;
        for a in atts.iter_mut() {
            // In messages, new uploads carry `uploaded_filename`; kept attachments on an edit don't.
            if !upload && a.get("uploaded_filename").is_none() {
                continue;
            }
            if let Some(n) = a.str_at(&["filename"]) {
                let fresh = anonymise(n, &cx.cfg.plugins.anonymise_file_names);
                a.set("filename", Val::Str(fresh));
                req.body_changed = true;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::{World, j};

    #[test]
    fn keeps_extension_and_spoiler() {
        let mut o = crate::config::AnonymiseFileNames::default();
        let a = anonymise("my holiday photo.JPG", &o);
        assert!(a.ends_with(".JPG") && a.len() == 11, "{a}");
        assert!(anonymise("SPOILER_x.png", &o).starts_with("SPOILER_"));
        assert!(anonymise("backup.tar.gz", &o).ends_with(".tar.gz"));
        assert_eq!(anonymise(".bashrc", &o).len(), 7);
        assert_ne!(random_name(7), random_name(7));
        o.method = "consistent".into();
        assert_eq!(anonymise("SPOILER_x.png", &o), "SPOILER_image.png");
        let mut w = World::new();
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/1/messages".into(),
            body: Some(j(
                r#"{"attachments":[{"id":"0","filename":"secret.png","uploaded_filename":"u/secret.png"},{"id":"5","filename":"old.png"}]}"#,
            )),
            ..Default::default()
        };
        AnonymiseFileNames.on_request(&mut w.cx(), &mut req);
        let b = req.body.unwrap();
        let atts = b.get("attachments").unwrap().as_list();
        assert_ne!(atts[0].str_at(&["filename"]), Some("secret.png"));
        assert_eq!(atts[1].str_at(&["filename"]), Some("old.png"));
        let mut req = Request {
            method: "POST".into(),
            route: "/channels/1/attachments".into(),
            body: Some(j(r#"{"files":[{"id":"0","filename":"secret.png"}]}"#)),
            ..Default::default()
        };
        assert!(AnonymiseFileNames.wants_request(&req.method, &req.route));
        AnonymiseFileNames.on_request(&mut w.cx(), &mut req);
        assert!(!req.body.unwrap().to_json().to_string().contains("secret"));
    }
}
