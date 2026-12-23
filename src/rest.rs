//! HTTPS requests to Discord's API (everything that isn't the gateway websocket).

use crate::app::App;
use crate::client;
use crate::plugins::{Request as PReq, route_of};
use crate::val::Val;
use anyhow::{Context, Result};
use bytes::Bytes;
use http_body_util::{BodyExt, Empty, Full, Limited, combinators::BoxBody};
use hyper::body::{Body as _, Incoming};
use hyper::client::conn::{http1, http2};
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Request, Response, StatusCode, Uri, Version};
use hyper_util::rt::{TokioExecutor, TokioIo, TokioTimer};
use rustls::pki_types::ServerName;
use std::convert::Infallible;
use std::io::Read;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Mutex;

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
pub type Body = BoxBody<Bytes, BoxError>;

pub fn full(b: impl Into<Bytes>) -> Body {
    Full::new(b.into()).map_err(|e| match e {}).boxed()
}

pub fn empty() -> Body {
    Empty::new().map_err(|e| match e {}).boxed()
}

pub fn incoming(b: Incoming) -> Body {
    b.map_err(|e| Box::new(e) as BoxError).boxed()
}

const HOP_BY_HOP: &[&str] = &[
    "connection",
    "keep-alive",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "te",
    "trailer",
    "transfer-encoding",
    "upgrade",
];

fn strip_hop_by_hop(h: &mut HeaderMap) {
    for name in HOP_BY_HOP {
        h.remove(*name);
    }
}

fn is_json(h: &HeaderMap) -> bool {
    h.get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.starts_with("application/json"))
}

/// The whole body, unpacked.
async fn read_plain(h: &HeaderMap, body: Incoming) -> Result<Bytes> {
    let raw = body.collect().await?.to_bytes();
    if !h
        .get(header::CONTENT_ENCODING)
        .is_some_and(|v| v.as_bytes().eq_ignore_ascii_case(b"gzip"))
    {
        return Ok(raw);
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut out)?;
    Ok(Bytes::from(out))
}

/// Discord's cookies and client details don't fit in the 16 KB HTTP/2 allows by default.
pub const MAX_HEADERS: u32 = 1 << 18;

#[derive(Clone)]
enum Sender {
    /// Any number of requests at the same time.
    H2(http2::SendRequest<Body>),
    /// One after the other.
    H1(Arc<Mutex<http1::SendRequest<Body>>>),
}

/// One kept-alive HTTPS connection to the real host, opened on first use and re-opened when it drops.
pub struct Upstream {
    host: String,
    tls: Arc<rustls::ClientConfig>,
    sender: Mutex<Option<Sender>>,
}

impl Upstream {
    pub fn new(host: String, tls: Arc<rustls::ClientConfig>) -> Upstream {
        let mut tls = (*tls).clone();
        tls.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
        Upstream {
            host,
            tls: Arc::new(tls),
            sender: Mutex::new(None),
        }
    }

    async fn connect(&self) -> Result<Sender> {
        let tcp = TcpStream::connect((self.host.as_str(), 443))
            .await
            .with_context(|| format!("connecting to {}", self.host))?;
        tcp.set_nodelay(true).ok();
        let name = ServerName::try_from(self.host.clone())?;
        let tls = tokio_rustls::TlsConnector::from(self.tls.clone())
            .connect(name, tcp)
            .await?;
        if tls.get_ref().1.alpn_protocol() == Some(b"h2") {
            let (sender, conn) = http2::Builder::new(TokioExecutor::new())
                .timer(TokioTimer::new())
                .max_header_list_size(MAX_HEADERS)
                // Notices a dead connection (after sleep, or on another network) before the system does.
                .keep_alive_interval(Duration::from_secs(10))
                .keep_alive_while_idle(true)
                .keep_alive_timeout(Duration::from_secs(5))
                .handshake(TokioIo::new(tls))
                .await?;
            tokio::spawn(log_end(conn));
            return Ok(Sender::H2(sender));
        }
        let (sender, conn) = http1::handshake(TokioIo::new(tls)).await?;
        tokio::spawn(log_end(conn));
        Ok(Sender::H1(Arc::new(Mutex::new(sender))))
    }

    /// The open connection, or a new one. Requests that come together share it.
    async fn sender(&self) -> Result<Sender> {
        let mut guard = self.sender.lock().await;
        let closed = match &*guard {
            None => true,
            Some(Sender::H2(s)) => s.is_closed(),
            Some(Sender::H1(s)) => match s.try_lock() {
                Ok(s) => s.is_closed(),
                Err(_) => false,
            },
        };
        if closed {
            let new = tokio::time::timeout(Duration::from_secs(10), self.connect());
            *guard = Some(
                new.await
                    .with_context(|| format!("{} took too long", self.host))??,
            );
        }
        Ok(guard.clone().unwrap())
    }

    pub async fn send(&self, mut req: Request<Body>) -> Result<Response<Incoming>> {
        let path = req.uri().path_and_query().map_or("/", |p| p.as_str());
        let full: Uri = format!("https://{}{path}", self.host).parse()?;
        let path: Uri = path.parse()?;
        *req.version_mut() = Version::HTTP_11;
        // The connection can end at any time. What wasn't sent, or only asks for something, goes again on a
        // new one, as in a browser: one missing file would leave a part of Discord empty.
        let copy = repeat(&req);
        let mut last = None;
        for _ in 0..3 {
            let failed = match self.sender().await? {
                Sender::H2(mut s) => {
                    *req.uri_mut() = full.clone();
                    req.headers_mut().remove(header::HOST);
                    if s.ready().await.is_err() {
                        continue;
                    }
                    s.try_send_request(req).await
                }
                Sender::H1(s) => {
                    *req.uri_mut() = path.clone();
                    let h = req.headers_mut();
                    h.insert(header::HOST, HeaderValue::from_str(&self.host)?);
                    join_cookies(h)?;
                    let mut s = s.lock().await;
                    if s.ready().await.is_err() {
                        continue;
                    }
                    s.try_send_request(req).await
                }
            };
            match failed {
                Ok(r) => return Ok(r),
                Err(mut e) => match e.take_message() {
                    Some(r) => req = r,
                    None => {
                        let e = e.into_error();
                        let Some(again) = copy.as_ref().and_then(repeat) else {
                            return Err(e.into());
                        };
                        tracing::debug!("asking again: {e}");
                        (req, last) = (again, Some(e));
                    }
                },
            }
        }
        match last {
            Some(e) => Err(e.into()),
            None => anyhow::bail!("{} keeps closing the connection", self.host),
        }
    }
}

/// The same request once more, if it has no body and changes nothing.
fn repeat(req: &Request<Body>) -> Option<Request<Body>> {
    if !req.method().is_safe() || !req.body().is_end_stream() {
        return None;
    }
    let mut again = Request::new(empty());
    *again.method_mut() = req.method().clone();
    *again.uri_mut() = req.uri().clone();
    *again.headers_mut() = req.headers().clone();
    Some(again)
}

/// HTTP/2 clients may send every cookie as a header of its own; HTTP/1.1 allows only one.
fn join_cookies(h: &mut HeaderMap) -> Result<()> {
    let all: Vec<&[u8]> = h
        .get_all(header::COOKIE)
        .iter()
        .map(|c| c.as_bytes())
        .collect();
    if all.len() > 1 {
        let one = HeaderValue::from_bytes(&all.join(&b"; "[..]))?;
        h.insert(header::COOKIE, one);
    }
    Ok(())
}

async fn log_end(conn: impl Future<Output = hyper::Result<()>>) {
    if let Err(e) = conn.await {
        tracing::debug!("upstream connection closed: {e}");
    }
}

pub async fn handle(
    app: Arc<App>,
    up: Arc<Upstream>,
    req: Request<Incoming>,
) -> Result<Response<Body>, Infallible> {
    let what = format!("{} {}", req.method(), req.uri().path());
    match forward(app, up, req).await {
        Ok(r) => Ok(r),
        Err(e) => {
            tracing::warn!("{what}: {e:#}");
            let mut r = Response::new(full("Ashcord could not reach Discord"));
            *r.status_mut() = StatusCode::BAD_GATEWAY;
            Ok(r)
        }
    }
}

async fn forward(
    app: Arc<App>,
    up: Arc<Upstream>,
    req: Request<Incoming>,
) -> Result<Response<Body>> {
    let (mut parts, body) = req.into_parts();
    let method = parts.method.as_str().to_string();
    let route = route_of(parts.uri.path());

    let ours = app.cfg().ui;
    if ours && let Some(what) = parts.uri.path().strip_prefix("/ashcord/") {
        // Browsers put this on every request; no other site may read or change your settings.
        let own = parts
            .headers
            .get("sec-fetch-site")
            .is_some_and(|v| v == "same-origin");
        return match (parts.method.as_str(), what) {
            ("GET", "client.js") if own => {
                let mut r = Response::new(full(client::script(&app)?));
                r.headers_mut().insert(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/javascript; charset=utf-8"),
                );
                r.headers_mut()
                    .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
                Ok(r)
            }
            ("GET", "settings") if own => Ok(Response::new(full(client::settings(&app)?))),
            ("GET", _) if own && what.starts_with("reviews/") => Ok(Response::new(full(
                client::reviews(&what["reviews/".len()..]).await?,
            ))),
            ("PUT", "plugin") if own => {
                let status = match Limited::new(body, 1 << 20).collect().await {
                    Ok(b) => client::save(&app, &b.to_bytes()),
                    Err(_) => StatusCode::BAD_REQUEST,
                };
                let mut r = Response::new(empty());
                *r.status_mut() = status;
                Ok(r)
            }
            ("POST", "text_replace") if own => {
                let body = Limited::new(body, 1 << 16).collect().await;
                let body = body.map_err(|e| anyhow::anyhow!("reading the text: {e}"))?;
                let text = String::from_utf8_lossy(&body.to_bytes()).into_owned();
                let rules = &app.cfg().plugins.text_replace.rules;
                let tried = crate::plugins::text_replace::try_out(rules, &text);
                Ok(Response::new(full(serde_json::to_vec(&tried)?)))
            }
            ("POST", "open") if own => {
                let body = Limited::new(body, 1 << 12).collect().await;
                let body = body.map_err(|e| anyhow::anyhow!("reading the link: {e}"))?;
                let link: String = serde_json::from_slice(&body.to_bytes())?;
                let o = app.cfg().plugins.open_in_app.clone();
                let open = move || crate::plugins::open_in_app::open(&o, &link);
                let mut r = Response::new(empty());
                if !tokio::task::spawn_blocking(open).await? {
                    *r.status_mut() = StatusCode::NOT_FOUND;
                }
                Ok(r)
            }
            ("GET", _) if own && what.starts_with("thumb/") => {
                let picture = crate::plugins::dearrow::thumbnail(&what["thumb/".len()..]).await;
                let mut r = Response::new(empty());
                match picture {
                    Ok(p) => {
                        let headers = r.headers_mut();
                        headers.insert(header::CONTENT_TYPE, "image/webp".parse()?);
                        headers.insert(header::CACHE_CONTROL, "max-age=86400".parse()?);
                        *r.body_mut() = full(p);
                    }
                    Err(e) => {
                        tracing::debug!("thumbnail: {e:#}");
                        *r.status_mut() = StatusCode::NOT_FOUND;
                    }
                }
                Ok(r)
            }
            // Discord's code didn't run with our changes. The script reloads the page after this.
            ("PUT", "misfit") if own => {
                client::misfit("Discord's code didn't run with our changes");
                Ok(Response::new(empty()))
            }
            _ => {
                let mut r = Response::new(empty());
                *r.status_mut() = StatusCode::NOT_FOUND;
                Ok(r)
            }
        };
    }
    let is_get = parts.method == hyper::Method::GET;
    let ours = client::draws(&app.cfg());
    let is_code = is_get && client::is_code(parts.uri.path(), parts.uri.query());
    let is_page = is_get
        && ours
        && parts
            .headers
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("text/html"));
    if is_code || is_page {
        // Otherwise Discord could answer "same as the copy you have", which may be without our changes.
        parts.headers.remove(header::IF_NONE_MATCH);
        parts.headers.remove(header::IF_MODIFIED_SINCE);
    }

    let mut kept: Option<Bytes> = None;
    let mut stream = Some(body);
    let mut json = None;
    if app.wants_request(&method, &route) && is_json(&parts.headers) {
        let b = stream.take().unwrap().collect().await?.to_bytes();
        json = serde_json::from_slice(&b).ok().map(Val::from_json);
        kept = Some(b);
    }

    let mut preq = PReq {
        method,
        route,
        body: json,
        ..Default::default()
    };
    if let Some(status) = app.on_request(&mut preq) {
        let mut r = Response::new(empty());
        r.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        *r.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::NO_CONTENT);
        return Ok(r);
    }

    let out: Body = match (preq.body_changed, preq.body, kept, stream) {
        (true, Some(v), _, _) => {
            let b = serde_json::to_vec(&v.to_json())?;
            parts
                .headers
                .insert(header::CONTENT_LENGTH, HeaderValue::from(b.len()));
            full(b)
        }
        (_, _, Some(b), _) => full(b),
        (_, _, None, Some(s)) => incoming(s),
        _ => empty(),
    };

    strip_hop_by_hop(&mut parts.headers);
    let pq = parts
        .uri
        .path_and_query()
        .map(|p| if is_code { p.path() } else { p.as_str() }.to_string())
        .unwrap_or_else(|| "/".into());
    parts.uri = pq.parse()?;
    let wants_response = app.wants_response(&preq.method, &preq.route);
    if wants_response || is_code || is_page {
        parts
            .headers
            .insert(header::ACCEPT_ENCODING, HeaderValue::from_static("gzip"));
    }

    let path = parts.uri.path().to_string();
    let req = Request::from_parts(parts, out);
    let again = repeat(&req).filter(|_| is_code || is_page);
    let resp = up.send(req).await?;
    let (mut rp, rb) = resp.into_parts();
    rp.version = Version::HTTP_11;
    strip_hop_by_hop(&mut rp.headers);

    if (is_code || is_page) && rp.status.is_success() {
        let plain = match (read_plain(&rp.headers, rb).await, again) {
            (Err(_), Some(again)) => {
                let (head, body) = up.send(again).await?.into_parts();
                anyhow::ensure!(head.status.is_success(), "Discord answered {}", head.status);
                read_plain(&head.headers, body).await?
            }
            (plain, _) => plain?,
        };
        // The patterns are searched in up to 13 MB of code, so not on a thread that serves other requests.
        let (plain, changed) = tokio::task::spawn_blocking(move || {
            let text = std::str::from_utf8(&plain).ok();
            let new = text.filter(|_| ours).and_then(|t| {
                if is_code {
                    client::code(&path, t)
                } else {
                    client::page(t)
                }
            });
            let changed = new.is_some();
            (new.map_or(plain, Bytes::from), changed)
        })
        .await?;
        rp.headers.remove(header::CONTENT_ENCODING);
        rp.headers
            .insert(header::CONTENT_LENGTH, HeaderValue::from(plain.len()));
        if changed == is_page {
            rp.headers.remove(header::ETAG);
            rp.headers.remove(header::LAST_MODIFIED);
            rp.headers
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        }
        return Ok(Response::from_parts(rp, full(plain)));
    }

    if wants_response && rp.status.is_success() && is_json(&rp.headers) {
        let mut plain = read_plain(&rp.headers, rb).await?;
        if let Ok(j) = serde_json::from_slice(&plain) {
            let mut v = Val::from_json(j);
            if app.on_response(&preq.method, &preq.route, &mut v) {
                plain = Bytes::from(serde_json::to_vec(&v.to_json())?);
            }
        }
        rp.headers.remove(header::CONTENT_ENCODING);
        rp.headers
            .insert(header::CONTENT_LENGTH, HeaderValue::from(plain.len()));
        return Ok(Response::from_parts(rp, full(plain)));
    }
    Ok(Response::from_parts(rp, incoming(rb)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_only_what_is_safe() {
        let get = Request::get("/x").header("a", "b").body(empty()).unwrap();
        assert_eq!(repeat(&get).unwrap().headers()["a"], "b");
        assert!(repeat(&Request::post("/x").body(empty()).unwrap()).is_none());
        assert!(repeat(&Request::get("/x").body(full("y")).unwrap()).is_none());
    }

    #[test]
    fn joins_split_cookies() {
        let mut h = HeaderMap::new();
        for c in ["a=1", "b=2"] {
            h.append(header::COOKIE, HeaderValue::from_static(c));
        }
        join_cookies(&mut h).unwrap();
        let all: Vec<_> = h.get_all(header::COOKIE).iter().collect();
        assert_eq!(all, ["a=1; b=2"]);
    }
}
