//! See when a message took long to send (Vencord: MessageLatency): a small line under it. Only for
//! messages that arrive while you're online, because only those say when they were written.

use super::{Cx, Dispatch, Info, Plugin, created_at};
use crate::config::Config;
use crate::val::Val;

pub struct MessageLatency;

fn line(sent: u64, written: u64, threshold: u32) -> Option<String> {
    let secs = ((created_at(sent)? - created_at(written)?).num_milliseconds() as f64 / 1000.0)
        .round() as i64;
    let n = secs.unsigned_abs();
    // Over a day apart it isn't a time at all: some clients send other numbers here.
    if n < u64::from(threshold.max(1)) || n > 86_400 {
        return None;
    }
    let long = match n {
        0..60 => format!("{n}s"),
        60..3600 => format!("{}m {}s", n / 60, n % 60),
        _ => format!("{}h {}m", n / 3600, n / 60 % 60),
    };
    Some(if secs > 0 {
        format!("-# Sent with a delay of {long}")
    } else {
        format!("-# Their clock is {long} ahead")
    })
}

impl Plugin for MessageLatency {
    fn info(&self) -> Info {
        Info {
            id: "message_latency",
            vencord: "MessageLatency",
            about: "A line under messages that took more than 2 seconds to send",
        }
    }
    fn enabled(&self, cfg: &Config) -> bool {
        cfg.plugins.message_latency.enabled
    }
    fn uses_gateway(&self) -> bool {
        true
    }
    fn on_dispatch(&self, cx: &mut Cx, d: &mut Dispatch) {
        if d.event() != Some("MESSAGE_CREATE") {
            return;
        }
        let Some(m) = d.data() else { return };
        let bot = m.at(&["author", "bot"]).and_then(Val::as_bool) == Some(true);
        if bot || cx.account.is_me(m.id_at(&["author", "id"])) {
            return;
        }
        let threshold = cx.cfg.plugins.message_latency.seconds;
        let Some(line) = m
            .id_at(&["id"])
            .zip(m.id_at(&["nonce"]))
            .and_then(|(id, nonce)| line(id, nonce, threshold))
        else {
            return;
        };
        let text = m.str_at(&["content"]).unwrap_or("");
        let text = format!("{text}\n{line}");
        m.set("content", Val::Str(text.trim_start().into()));
        d.changed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugins::testing::World;

    #[test]
    fn measures_the_delay() {
        let at = |ms: u64| ms << 22;
        let t = 300_000_000_000;
        let l = |id, nonce| line(at(id), at(nonce), 2);
        assert_eq!(l(t + 1000, t), None);
        assert_eq!(l(t + 5000, t).unwrap(), "-# Sent with a delay of 5s");
        assert_eq!(l(t, t + 90_000).unwrap(), "-# Their clock is 1m 30s ahead");
        assert_eq!(line(at(t), 5, 2), None, "not a time");
        let mut w = World::new();
        let d = w.dispatch(
            &MessageLatency,
            &format!(
                r#"{{"op":0,"t":"MESSAGE_CREATE","d":{{"id":"{}","nonce":"{}","author":{{"id":"2"}},"content":"hi"}}}}"#,
                at(t + 5000),
                at(t)
            ),
        );
        assert_eq!(
            d.payload.str_at(&["d", "content"]),
            Some("hi\n-# Sent with a delay of 5s")
        );
    }
}
