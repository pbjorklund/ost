//! PowerPoint Live's Cameo pictures (docs/spec/content-sharing.md §3):
//! with the Cameo layout every client composites the presenter's camera
//! into PowerPoint's frame itself — the presenter its own camera, each
//! attendee the presenter's incoming video — at the size of the slide view
//! PowerPoint reports (Teams' PptSharingContainer cameo compositor and
//! `VideoFrameToPptForCameo`: `postMessage({bufferMetadata, arrayBuffer})`
//! with BGRA). The slide-show page (ppt_host.js) connects to a WebSocket
//! on 127.0.0.1 with a secret path, says which picture and size it wants
//! (`{"key": "self" | <a remote stream>, "width", "height"}`, as text,
//! again whenever that changes), and gets frames as binary messages: a
//! u32 width and u32 height (little endian), then BGRA. A 0 × 0 frame
//! means there's no picture (Teams' blank frame).

use std::time::Duration;

/// The origin of the page that connects: PowerPoint Live's host page
/// (PptLiveStage.qml loads it on Teams' origin).
pub const PAGE_ORIGIN: &str = "https://teams.microsoft.com";

/// The page's address (`ws://127.0.0.1:<port>/<secret>`), starting the
/// server on first use.
pub fn socket() -> String {
    static URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    URL.get_or_init(|| {
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let std_listener = match std::net::TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(e) => {
                tracing::warn!("cameo frames: {e}");
                return String::new();
            }
        };
        let port = std_listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let _ = std_listener.set_nonblocking(true);
        let path = format!("/{secret}");
        crate::backend::runtime().spawn(async move {
            let Ok(listener) = tokio::net::TcpListener::from_std(std_listener) else {
                return;
            };
            while let Ok((stream, _)) = listener.accept().await {
                let path = path.clone();
                tokio::spawn(async move {
                    if let Err(e) = serve(stream, &path).await {
                        tracing::debug!("cameo frames: {e:#}");
                    }
                });
            }
        });
        format!("ws://127.0.0.1:{port}/{secret}")
    })
    .clone()
}

/// What the page asked for.
#[derive(Debug, Clone, Default, PartialEq, serde::Deserialize)]
struct Want {
    key: String,
    width: u32,
    height: u32,
}

/// The largest picture sent (PowerPoint scales it into the cameo).
const MAX_WIDTH: u32 = 1280;
/// And at most this tall (a portrait slide view's height comes from the
/// presentation's frame; the picture's bytes stay bounded).
const MAX_HEIGHT: u32 = 1280;
/// Teams sends the camera's frames as they come; 15 a second is plenty.
const INTERVAL: Duration = Duration::from_millis(66);

async fn serve(stream: tokio::net::TcpStream, path: &str) -> anyhow::Result<()> {
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    // Only the slide-show host page (ppt_host.js) that was given the
    // secret path, one connection at a time.
    static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let origin_ok = |o: &str| crate::loopback_ws::origin_is(o, PAGE_ORIGIN);
    let (mut ws, _busy) = crate::loopback_ws::accept(stream, path, origin_ok, &BUSY).await?;
    let mut want = Want::default();
    let mut last_seq = 0u64;
    let mut blank_sent = false;
    let mut tick = tokio::time::interval(INTERVAL);
    loop {
        tokio::select! {
            msg = ws.next() => match msg {
                Some(Ok(Message::Text(t))) => {
                    if let Ok(w) = serde_json::from_str::<Want>(&t) {
                        want = w;
                        last_seq = 0;
                        blank_sent = false;
                    }
                }
                Some(Ok(Message::Close(_))) | None => return Ok(()),
                Some(Err(e)) => return Err(e.into()),
                _ => {}
            },
            _ = tick.tick() => {
                if want.key.is_empty() || want.width == 0 || want.height == 0 {
                    continue;
                }
                match teams_cli::calling::frames::latest(&want.key) {
                    Some(f) if f.seq != last_seq => {
                        last_seq = f.seq;
                        blank_sent = false;
                        let (w, h) = fit(want.width, want.height);
                        let out = tokio::task::spawn_blocking(move || compose(&f, w, h)).await?;
                        ws.send(Message::Binary(out.into())).await?;
                    }
                    Some(_) => {}
                    None if !blank_sent => {
                        blank_sent = true;
                        ws.send(Message::Binary(vec![0u8; 8].into())).await?;
                    }
                    None => {}
                }
            }
        }
    }
}

/// The picture's size: the slide view's, at most [`MAX_WIDTH`] wide and
/// [`MAX_HEIGHT`] tall (shrunk to fit, its shape kept).
fn fit(width: u32, height: u32) -> (u32, u32) {
    let (w, h) = (width.max(1) as f64, height.max(1) as f64);
    let s = (MAX_WIDTH as f64 / w).min(MAX_HEIGHT as f64 / h).min(1.0);
    (
        ((w * s).round() as u32).clamp(1, MAX_WIDTH),
        ((h * s).round() as u32).clamp(1, MAX_HEIGHT),
    )
}

/// The camera picture covering `w` × `h` (centred, cropped to fill, as a
/// video tile), as BGRA after the 8-byte size header.
/// A picture with no pixels (or fewer than its size says) is the blank
/// picture (a zero size).
fn compose(f: &teams_cli::calling::frames::Frame, w: u32, h: u32) -> Vec<u8> {
    let (w, h) = (w.min(MAX_WIDTH), h.min(MAX_HEIGHT));
    let (fw, fh) = (f.width as usize, f.height as usize);
    // (A camera's planes are converted here, off the GUI thread.)
    let rgba = f.rgba();
    let need = fw.checked_mul(fh).and_then(|n| n.checked_mul(4));
    if w == 0 || h == 0 || fw == 0 || fh == 0 || need.is_none_or(|n| rgba.len() < n) {
        return vec![0u8; 8];
    }
    let mut out = Vec::with_capacity(8 + w as usize * h as usize * 4);
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    let (sw, sh) = (f.width as f64, f.height as f64);
    let scale = (w as f64 / sw).max(h as f64 / sh);
    let (ox, oy) = ((sw - w as f64 / scale) / 2.0, (sh - h as f64 / scale) / 2.0);
    for y in 0..h {
        let sy = ((oy + (y as f64 + 0.5) / scale) as u32).min(f.height - 1);
        let row = sy as usize * fw * 4;
        for x in 0..w {
            let sx = ((ox + (x as f64 + 0.5) / scale) as u32).min(f.width - 1);
            let i = row + sx as usize * 4;
            let p = &rgba[i..i + 4];
            out.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
        }
    }
    out
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn fits_and_composes_bgra() {
        assert_eq!(fit(800, 450), (800, 450));
        assert_eq!(fit(2560, 1440), (1280, 720));
        // A slide view far taller than wide (its size comes from the
        // presentation's frame) is shrunk to fit, its shape kept.
        assert_eq!(fit(800, u32::MAX), (1, MAX_HEIGHT));
        assert_eq!(fit(640, 2560), (320, 1280));
        assert_eq!(fit(u32::MAX, u32::MAX), (1280, 1280));
        assert_eq!(fit(0, 0), (1, 1));
        // A 2 × 1 red | blue picture covering 2 × 2: the centre column pair.
        let f = teams_cli::calling::frames::Frame::from_rgba(
            2,
            1,
            vec![255, 0, 0, 255, 0, 0, 255, 255],
        );
        let out = compose(&f, 2, 2);
        assert_eq!(&out[0..8], &[2, 0, 0, 0, 2, 0, 0, 0]);
        assert_eq!(out.len(), 8 + 16);
        // BGRA: red is 0,0,255.
        assert_eq!(&out[8..12], &[0, 0, 255, 255]);
        assert_eq!(&out[12..16], &[255, 0, 0, 255]);
    }

    #[test]
    fn a_picture_without_its_pixels_is_blank() {
        let f = teams_cli::calling::frames::Frame::from_rgba(4, 4, vec![0; 8]);
        assert_eq!(compose(&f, 2, 2), vec![0u8; 8]);
        let empty = teams_cli::calling::frames::Frame::from_rgba(0, 0, Vec::new());
        assert_eq!(compose(&empty, 2, 2), vec![0u8; 8]);
        // A size whose pixel count doesn't fit is blank too.
        let huge = teams_cli::calling::frames::Frame::from_rgba(u32::MAX, u32::MAX, vec![0; 8]);
        assert_eq!(compose(&huge, 2, 2), vec![0u8; 8]);
    }
}

#[cfg(test)]
#[path = "cameo_feed_ws_tests.rs"]
mod ws_tests;
