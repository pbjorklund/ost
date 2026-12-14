//! The handshake OST's loopback WebSocket servers share (the filters app's
//! frames, video_effects.rs; Avatars' frames, avatars.rs; PowerPoint
//! Live's Cameo pictures, cameo_feed.rs). Each listens on 127.0.0.1 at a
//! random port with a secret path that only OST's own page is given, and
//! (Q25, TASK-0572) takes a connection only:
//! - on that path (else 404);
//! - from the page's own origin, as the browser names it in `Origin`
//!   (else 403): a page elsewhere, or a client that names none, is refused;
//! - while no other connection is open (else 409): the page has one, and
//!   reconnects once it closed.
//!
//! The handshake must finish within [`HANDSHAKE`].

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};

/// How long a client has to finish its handshake.
pub const HANDSHAKE: Duration = Duration::from_secs(5);

/// A server's one connection: held while it is open.
pub struct Busy(&'static AtomicBool);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Whether `origin` (an `Origin` header) is `expected` (`https://host`,
/// without case); never when either is empty.
pub fn origin_is(origin: &str, expected: &str) -> bool {
    let (o, e) = (origin.trim(), expected.trim().trim_end_matches('/'));
    !o.is_empty() && !e.is_empty() && o.eq_ignore_ascii_case(e)
}

fn refuse(status: u16) -> ErrorResponse {
    let mut r = ErrorResponse::new(None);
    *r.status_mut() =
        tokio_tungstenite::tungstenite::http::StatusCode::from_u16(status).unwrap_or_default();
    r
}

/// Accept the page's connection on `stream`: on `path`, from an origin
/// `origin_ok` takes, and only while `slot` is free (it is held until the
/// returned [`Busy`] drops).
pub async fn accept<F>(
    stream: tokio::net::TcpStream,
    path: &str,
    origin_ok: F,
    slot: &'static AtomicBool,
) -> anyhow::Result<(WebSocketStream<tokio::net::TcpStream>, Busy)>
where
    F: FnOnce(&str) -> bool + Send + Unpin,
{
    let claimed = Arc::new(AtomicBool::new(false));
    let mine = claimed.clone();
    #[allow(
        clippy::result_large_err,
        reason = "tungstenite's handshake callback returns its own ErrorResponse"
    )]
    let check = move |req: &Request, resp: Response| -> Result<Response, ErrorResponse> {
        if req.uri().path() != path {
            return Err(refuse(404));
        }
        let origin = req
            .headers()
            .get("origin")
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default();
        if !origin_ok(origin) {
            tracing::info!("loopback socket: refused a page of another origin");
            return Err(refuse(403));
        }
        if slot
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(refuse(409));
        }
        mine.store(true, Ordering::Release);
        Ok(resp)
    };
    let r = tokio::time::timeout(
        HANDSHAKE,
        tokio_tungstenite::accept_hdr_async(stream, check),
    )
    .await;
    // Taken in the handshake: released when this guard drops, whatever
    // became of the handshake.
    // (Only when it was taken here: a Busy dropped frees the slot.)
    let busy = if claimed.load(Ordering::Acquire) {
        Some(Busy(slot))
    } else {
        None
    };
    let ws = r.map_err(|_| anyhow::anyhow!("handshake timed out"))??;
    let busy = busy.ok_or_else(|| anyhow::anyhow!("no slot"))?;
    Ok((ws, busy))
}

/// Tests: connect to `url` as a page of `origin` (none when empty).
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub async fn connect_as(
    url: &str,
    origin: &str,
) -> Result<
    WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
    tokio_tungstenite::tungstenite::Error,
> {
    use tokio_tungstenite::tungstenite::client::IntoClientRequest;
    let mut req = url.into_client_request()?;
    if !origin.is_empty() {
        req.headers_mut()
            .insert("origin", origin.parse().expect("an origin header"));
    }
    tokio_tungstenite::connect_async(req)
        .await
        .map(|(ws, _)| ws)
}

/// Tests: the status a refused connection to `url` as `origin` got.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub async fn refused_with(url: &str, origin: &str) -> u16 {
    match connect_as(url, origin).await {
        Err(tokio_tungstenite::tungstenite::Error::Http(r)) => r.status().as_u16(),
        Err(e) => panic!("{e}"),
        Ok(_) => 0,
    }
}

/// Tests: pages of other origins, or naming none, are refused.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub async fn assert_other_origins_refused(url: &str) {
    for o in ["", "null", "https://evil.example", "http://127.0.0.1"] {
        assert_eq!(refused_with(url, o).await, 403, "{o:?}");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn origins_match_exactly_without_case() {
        assert!(origin_is(
            "https://teams.cloud.microsoft",
            "https://teams.cloud.microsoft"
        ));
        assert!(origin_is(
            "https://Teams.Cloud.Microsoft",
            "https://teams.cloud.microsoft/"
        ));
        for bad in [
            "",
            "null",
            "https://evil.example",
            "https://teams.cloud.microsoft.evil.example",
            "http://teams.cloud.microsoft",
            "https://teams.cloud.microsoft:444",
        ] {
            assert!(!origin_is(bad, "https://teams.cloud.microsoft"), "{bad}");
        }
        assert!(!origin_is("https://a.example", ""));
    }
}
