//! JSON and pictures from services other than Discord, for the plugins that need one. Nothing from your account goes
//! along: no token, no key, no cookies, only what the plugin puts in the address.

use crate::rest::{Body, Upstream, empty};
use anyhow::{Context, Result, ensure};
use http_body_util::{BodyExt, Limited};
use serde_json::Value;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

static TLS: LazyLock<Arc<rustls::ClientConfig>> = LazyLock::new(|| crate::app::upstream_tls(None));
const MAX_BYTES: usize = 2 << 20;

pub async fn get_json(host: &str, path: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&get(host, path).await?)?)
}

pub async fn get(host: &str, path: &str) -> Result<Vec<u8>> {
    let req: hyper::Request<Body> = hyper::Request::get(path)
        .header("host", host)
        .header("user-agent", "ashcord")
        .body(empty())?;
    let fetch = async {
        let resp = Upstream::new(host.into(), TLS.clone()).send(req).await?;
        ensure!(
            resp.status().is_success(),
            "{host} answered {}",
            resp.status()
        );
        let body = Limited::new(resp.into_body(), MAX_BYTES).collect().await;
        let body = body.map_err(|e| anyhow::anyhow!("reading {host}: {e}"))?;
        Ok(body.to_bytes().to_vec())
    };
    tokio::time::timeout(Duration::from_secs(10), fetch)
        .await
        .with_context(|| format!("{host} took too long"))?
}

/// Percent-encode a value for a web address.
pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn encodes() {
        assert_eq!(super::encode("a b&c=é/?"), "a%20b%26c%3D%C3%A9%2F%3F");
    }
}
