//! Read the reviews people leave about each other on ReviewDB (Vencord: ReviewDB): `/reviews @someone`, or
//! as a reply. That person's user ID goes to ReviewDB, not your account. Writing reviews needs a ReviewDB
//! login, which isn't included.

use super::{Cx, Info, Plugin, Request, command, message_route_channel, reply, target_user};
use crate::config::Config;
use crate::web;
use serde_json::Value;

pub struct ReviewDb;

const SHOWN: usize = 10;
const SYSTEM: i64 = 3;

fn list(user: u64, v: &Value) -> String {
    let reviews: Vec<String> = v["reviews"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["type"].as_i64() != Some(SYSTEM))
        .take(SHOWN)
        .filter_map(|r| {
            let text = r["comment"].as_str()?.split_whitespace();
            let text: String = text.collect::<Vec<_>>().join(" ");
            let text: String = text.chars().take(300).collect();
            let who = r["sender"]["username"].as_str().unwrap_or("someone");
            Some(format!("**{who}:** {text}"))
        })
        .collect();
    if reviews.is_empty() {
        return format!("Nobody has reviewed <@{user}>.");
    }
    let total = v["reviewCount"].as_u64().unwrap_or(reviews.len() as u64);
    format!("{total} reviews of <@{user}>\n{}", reviews.join("\n"))
}

impl Plugin for ReviewDb {
    fn info(&self) -> Info {
        Info {
            id: "review_db",
            vencord: "ReviewDB",
            about: "/reviews @someone shows what people wrote about them on ReviewDB",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.review_db.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn needs_messages(&self) -> bool {
        true
    }
    fn wants_request(&self, method: &str, route: &str) -> bool {
        method == "POST" && message_route_channel(route).is_some()
    }
    fn on_request(&self, cx: &mut Cx, req: &mut Request) -> Option<u16> {
        let (channel, args) = command(req, "/reviews")?;
        let Some(user) = target_user(cx.account, req, &args) else {
            return reply(req, channel, "Mention someone: `/reviews @name`.");
        };
        req.later = Some(Box::pin(async move {
            let path = format!("/api/reviewdb/users/{user}/reviews");
            match web::get_json("manti.vendicated.dev", &path).await {
                Ok(v) => list(user, &v),
                Err(e) => format!("Couldn't get the reviews: {e:#}"),
            }
        }));
        reply(req, channel, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_reviews() {
        let v = serde_json::json!({"reviewCount": 7, "reviews": [
            {"type": 3, "comment": "Be respectful", "sender": {"username": "Warning"}},
            {"type": 0, "comment": "nice\n# person", "sender": {"username": "bo"}}]});
        assert_eq!(list(2, &v), "7 reviews of <@2>\n**bo:** nice # person");
        let none = serde_json::json!({"reviews": []});
        assert_eq!(list(2, &none), "Nobody has reviewed <@2>.");
    }
}
