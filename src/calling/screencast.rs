//! Your screen, for sharing it in a call: the desktop's ScreenCast portal
//! (xdg-desktop-portal: Hyprland, GNOME, KDE and others) shows its own
//! picker for a screen or window, and PipeWire delivers that source's
//! frames. They're converted to I420, scaled to fit [`MAX_W`]x[`MAX_H`],
//! for the H.264 encoder.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;

use anyhow::{Context, Result};
use ashpd::desktop::PersistMode;
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use pipewire as pw;
use pw::spa;

use super::camera::YuvFrame;

/// The largest picture we send; bigger screens are scaled down to fit.
pub const MAX_W: u32 = 1280;
pub const MAX_H: u32 = 720;

/// The shortest time between two captured frames that are converted: the
/// sender takes at most 30 a second (Optimize for video; 10 otherwise),
/// pacing to 0.8 of its interval, while a compositor may offer 60. Frames
/// in between are let go before the conversion, not after it.
const MIN_FRAME_GAP: std::time::Duration = std::time::Duration::from_millis(1000 / 30 * 8 / 10);

/// Whether a frame captured `now` is converted and sent (and if so, it
/// becomes the last one).
fn take_frame(last: &mut Option<std::time::Instant>, now: std::time::Instant) -> bool {
    if last.is_some_and(|t| now.saturating_duration_since(t) < MIN_FRAME_GAP) {
        return false;
    }
    *last = Some(now);
    true
}

/// What the desktop's picker offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Any,
    Screen,
    Window,
}

/// A running screen capture; drop it to stop (and end the portal session).
pub struct ScreenCapture {
    stop: Arc<AtomicBool>,
    session: Option<ashpd::desktop::Session<Screencast>>,
    /// The runtime the portal session was made on: its close runs there
    /// even when the capture is dropped on a thread outside any runtime
    /// (the share's sender thread), or the portal session stays open.
    runtime: Option<tokio::runtime::Handle>,
    /// Content from camera: the camera capture, kept running.
    _camera: Option<super::camera::CameraCapture>,
    /// Content from camera after its dialog: the processed camera.
    _content: Option<super::content_camera::ContentCamera>,
    /// A window share's restore token (asked for only to name the window):
    /// its restore data is forgotten again once the portal session has
    /// closed, as closing it saves the data once more.
    forget: Option<String>,
}

impl ScreenCapture {
    /// Ask the portal what to share (it shows its picker) and start
    /// capturing it. Fails if the person cancels the picker.
    pub async fn start() -> Result<(Self, mpsc::Receiver<YuvFrame>)> {
        Self::start_kind(Source::Any).await
    }

    /// The same, offering only screens or only windows (Teams' share
    /// tray: its Screen and Window tiles).
    pub async fn start_kind(kind: Source) -> Result<(Self, mpsc::Receiver<YuvFrame>)> {
        let sources = match kind {
            Source::Any => SourceType::MONITOR | SourceType::WINDOW,
            Source::Screen => SourceType::MONITOR,
            Source::Window => SourceType::WINDOW,
        };
        let proxy = Screencast::new()
            .await
            .context("The desktop's screen-sharing portal isn't available")?;
        let session = proxy.create_session(Default::default()).await?;
        let restore = RestoreFile::from_env();
        let token = restore.as_ref().and_then(RestoreFile::token);
        proxy
            .select_sources(
                &session,
                SelectSourcesOptions::default()
                    .set_cursor_mode(CursorMode::EMBEDDED)
                    .set_sources(sources)
                    .set_multiple(false)
                    // A window's share asks the portal to keep it too: its
                    // restore data is what names the window (for Teams'
                    // sharer border); it's read and forgotten at once
                    // (`restored_window`), so the picker still asks every
                    // time. (KDE's picker shows its "Allow the application
                    // to do this without asking next time" box either way.)
                    // Not in the Flatpak: it can't reach the permission
                    // store to read or forget it (nor KWin to follow).
                    .set_persist_mode(
                        if restore.is_some()
                            || (sources.contains(SourceType::WINDOW) && !in_flatpak())
                        {
                            PersistMode::ExplicitlyRevoked
                        } else {
                            PersistMode::DoNot
                        },
                    )
                    .set_restore_token(token.as_deref()),
            )
            .await?
            .response()
            .context("The screen-sharing portal refused the request")?;
        let streams = proxy
            .start(&session, None, Default::default())
            .await?
            .response()
            .context("Sharing was cancelled")?;
        if let Some(file) = &restore {
            file.keep(streams.restore_token());
        }
        set_shared_window(None);
        let mut forget = None;
        if restore.is_none()
            && sources.contains(SourceType::WINDOW)
            && let Some(token) = streams.restore_token()
        {
            forget = Some(token.to_string());
            let window = restored_window(token).await;
            tracing::info!(
                named = window.is_some(),
                "the shared window, from the portal's restore data"
            );
            set_shared_window(window);
        }
        let first = streams
            .streams()
            .first()
            .context("Nothing was picked to share")?;
        let node = first.pipe_wire_node_id();
        set_shared_source(match first.source_type() {
            Some(SourceType::MONITOR) => Some("screen"),
            Some(SourceType::WINDOW) => Some("window"),
            _ => None,
        });
        let geometry = StreamGeometry::of(first.position(), first.size());
        set_shared_geometry(Some(geometry));
        tracing::info!(?geometry, "the shared stream's place on the desktop");
        let fd = proxy
            .open_pipe_wire_remote(&session, Default::default())
            .await?;
        let (tx, rx) = mpsc::sync_channel::<YuvFrame>(2);
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        std::thread::Builder::new()
            .name("ost-screencast".into())
            .spawn(move || {
                if let Err(e) = capture(fd, node, tx, &stop2) {
                    tracing::warn!("screen capture ended: {e:#}");
                }
            })?;
        tracing::info!(node, "screen capture started");
        Ok((
            Self {
                stop,
                session: Some(session),
                runtime: Some(tokio::runtime::Handle::current()),
                _camera: None,
                _content: None,
                forget,
            },
            rx,
        ))
    }

    /// Teams' Content from camera: a camera (a whiteboard, a document or
    /// live video in front of it) shared as the screen is, at 1280x720.
    pub fn from_camera(device: &str) -> Result<(Self, mpsc::Receiver<YuvFrame>)> {
        let (camera, frames) = super::camera::CameraCapture::start(Some(device), MAX_W, MAX_H, 15)?;
        tracing::info!(device, "content from camera started");
        Ok((
            Self {
                stop: Arc::new(AtomicBool::new(false)),
                session: None,
                runtime: None,
                _camera: Some(camera),
                _content: None,
                forget: None,
            },
            frames,
        ))
    }

    /// Teams' Content from camera after its setup dialog: the processed
    /// camera ([`super::content_camera`]) goes out as the screen does;
    /// the share keeps the camera running until it stops.
    pub fn from_content_camera(
        camera: &super::content_camera::ContentCamera,
    ) -> (Self, mpsc::Receiver<YuvFrame>) {
        let (frames, ended) = camera.share();
        tracing::info!(device = camera.device(), "content from camera shared");
        set_shared_source(None);
        set_shared_window(None);
        (
            Self {
                stop: ended,
                session: None,
                runtime: None,
                _camera: None,
                _content: Some(camera.clone()),
                forget: None,
            },
            frames,
        )
    }

    /// Whether the capture has stopped (the shared window closed, or the
    /// person ended it from the desktop).
    pub fn ended(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

/// Where a portal stream sits on the desktop and its size (logical
/// pixels), as far as the portal says: a monitor's place in the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamGeometry {
    pub position: Option<(i32, i32)>,
    pub size: Option<(i32, i32)>,
}

impl StreamGeometry {
    pub fn of(position: Option<(i32, i32)>, size: Option<(i32, i32)>) -> Self {
        Self { position, size }
    }

    /// Whether two streams are the same place on the desktop. Only what
    /// both portals said is compared; with nothing to compare they are
    /// taken as the same.
    pub fn same_place(&self, other: &Self) -> bool {
        let same = |a: Option<(i32, i32)>, b: Option<(i32, i32)>| match (a, b) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        };
        same(self.position, other.position) && same(self.size, other.size)
    }

    /// Where this (shared) screen lies inside `controlled`, the stream the
    /// desktop's RemoteDesktop dialog gave for control, in that stream's
    /// pixels: its offset and size. The same screen: all of it. KDE with
    /// more than one monitor gives the whole workspace (no position, the
    /// layout's size, from its top-left corner): the shared monitor's part
    /// of it. None when the shared screen isn't in it.
    /// `fallback`: the stream's size when neither portal said one.
    pub fn area_within(
        &self,
        controlled: &Self,
        fallback: (f64, f64),
    ) -> Option<((f64, f64), (f64, f64))> {
        let whole = |s: Option<(i32, i32)>| s.map(|(w, h)| (f64::from(w), f64::from(h)));
        // A controlled stream without a position starts at the layout's
        // top-left: the shared screen has to lie inside it (a stream of the
        // same size may still be another monitor).
        let unplaced = self.position.is_some()
            && self.size.is_some()
            && controlled.position.is_none()
            && controlled.size.is_some();
        if !unplaced && self.same_place(controlled) {
            let size = whole(controlled.size.or(self.size)).unwrap_or(fallback);
            return Some(((0.0, 0.0), size));
        }
        let (px, py) = self.position?;
        let (sw, sh) = self.size?;
        let (cw, ch) = controlled.size?;
        let (ox, oy) = controlled.position.unwrap_or((0, 0));
        let (x, y) = (px - ox, py - oy);
        if x >= 0 && y >= 0 && x + sw <= cw && y + sh <= ch {
            Some(((f64::from(x), f64::from(y)), (f64::from(sw), f64::from(sh))))
        } else {
            None
        }
    }
}

/// The screen being shared now (a portal share), for give control: the
/// desktop's RemoteDesktop dialog may hand over another monitor.
static SHARED_GEOMETRY: std::sync::Mutex<Option<StreamGeometry>> = std::sync::Mutex::new(None);

fn set_shared_geometry(g: Option<StreamGeometry>) {
    *SHARED_GEOMETRY.lock().unwrap_or_else(|e| e.into_inner()) = g;
}

/// Where the screen we share sits on the desktop, while a portal share
/// runs.
pub fn shared_geometry() -> Option<StreamGeometry> {
    *SHARED_GEOMETRY.lock().unwrap_or_else(|e| e.into_inner())
}

/// The window being shared now, as the portal's restore data names it
/// (KDE), for Teams' sharer border around it.
static SHARED_WINDOW: std::sync::Mutex<Option<super::shared_window::SharedWindow>> =
    std::sync::Mutex::new(None);

fn set_shared_window(w: Option<super::shared_window::SharedWindow>) {
    *SHARED_WINDOW.lock().unwrap_or_else(|e| e.into_inner()) = w;
}

/// The window a portal share shows, when the portal named it.
pub fn shared_window() -> Option<super::shared_window::SharedWindow> {
    SHARED_WINDOW
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The window a persisted share's restore data names (the frontend keeps
/// it in the permission store's "screencast" table under the token), then
/// the entry deleted at once: nothing stays restorable, and the picker asks
/// again next time, as Teams' share tray does.
async fn restored_window(token: &str) -> Option<super::shared_window::SharedWindow> {
    use ashpd::zbus;
    let conn = zbus::Connection::session().await.ok()?;
    let store = zbus::Proxy::new(
        &conn,
        "org.freedesktop.impl.portal.PermissionStore",
        "/org/freedesktop/impl/portal/PermissionStore",
        "org.freedesktop.impl.portal.PermissionStore",
    )
    .await
    .ok()?;
    let found: Result<
        (
            std::collections::HashMap<String, Vec<String>>,
            zbus::OwnedVariant,
        ),
        _,
    > = store.call("Lookup", &("screencast", token)).await;
    delete_restore_data(&store, token).await;
    let (_, data) = found.ok()?;
    // (Its payload is an opaque blob inside the variant: searched in the
    // variant's D-Bus encoding, which carries the blob's bytes as they are.)
    let ctx = zbus::wire::serialized::Context::new(zbus::wire::LE, 0);
    let bytes = zbus::wire::to_bytes(ctx, &*data).ok()?;
    super::shared_window::kde_restore_windows(&bytes)
        .into_iter()
        .next()
}

async fn delete_restore_data(store: &ashpd::zbus::Proxy<'_>, token: &str) {
    let deleted: Result<(), _> = store.call("Delete", &("screencast", token)).await;
    if let Err(e) = deleted {
        tracing::debug!("forgetting the share's restore data: {e}");
    }
}

/// Forget a share's restore data in the permission store (its "screencast"
/// entry under `token`).
async fn forget_restore_data(token: &str) {
    use ashpd::zbus;
    let Ok(conn) = zbus::Connection::session().await else {
        return;
    };
    let Ok(store) = zbus::Proxy::new(
        &conn,
        "org.freedesktop.impl.portal.PermissionStore",
        "/org/freedesktop/impl/portal/PermissionStore",
        "org.freedesktop.impl.portal.PermissionStore",
    )
    .await
    else {
        return;
    };
    delete_restore_data(&store, token).await;
}

/// OST runs in the Flatpak sandbox.
fn in_flatpak() -> bool {
    std::path::Path::new("/.flatpak-info").exists()
}

/// What the portal says the running share is: "screen" or "window".
static SHARED_SOURCE: std::sync::Mutex<Option<&'static str>> = std::sync::Mutex::new(None);

fn set_shared_source(s: Option<&'static str>) {
    *SHARED_SOURCE.lock().unwrap_or_else(|e| e.into_inner()) = s;
}

/// The kind of source the portal share shows ("screen" or "window"), when
/// the portal says.
pub fn shared_source() -> Option<&'static str> {
    *SHARED_SOURCE.lock().unwrap_or_else(|e| e.into_inner())
}

impl Drop for ScreenCapture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // (What the portal said goes with its capture: a Content from
        // camera share after it isn't a screen.)
        if self.session.is_some() {
            set_shared_geometry(None);
            set_shared_source(None);
            set_shared_window(None);
        }
        let forget = self.forget.take();
        if let Some(session) = self.session.take() {
            close_on(self.runtime.as_ref(), async move {
                if let Err(e) = session.close().await {
                    tracing::debug!("screen-share portal session close: {e}");
                }
                // (xdg-desktop-portal saves the restore data again as the
                // session closes: forgotten after it.)
                if let Some(token) = forget {
                    forget_restore_data(&token).await;
                }
            });
        }
    }
}

/// Run `close` on `runtime` (the one the session was made on), else on
/// the current one; whether it was started. Called from `drop`, which
/// may run on any thread.
fn close_on(
    runtime: Option<&tokio::runtime::Handle>,
    close: impl std::future::Future<Output = ()> + Send + 'static,
) -> bool {
    let current = tokio::runtime::Handle::try_current().ok();
    match runtime.or(current.as_ref()) {
        Some(rt) => {
            rt.spawn(close);
            true
        }
        None => {
            tracing::warn!("screen-share portal session left open: no runtime to close it on");
            false
        }
    }
}

/// The portal's restore token for a source picked before
/// (`OST_SCREENCAST_RESTORE=<file>`, for test runs): the portal shares that
/// source again without its picker, and gives a new token each time (a
/// token is good once), which is kept in the file for the next share.
/// Without it OST asks the portal not to remember anything, so the picker
/// asks every time, as Teams' share tray does.
struct RestoreFile(std::path::PathBuf);

impl RestoreFile {
    fn from_env() -> Option<Self> {
        // (A test hook, as the other OST_ variables are: release builds
        // don't take it.)
        crate::dev_env("OST_SCREENCAST_RESTORE")
            .filter(|p| !p.is_empty())
            .map(|p| Self(p.into()))
    }

    fn token(&self) -> Option<String> {
        std::fs::read_to_string(&self.0)
            .ok()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
    }

    fn keep(&self, token: Option<&str>) {
        tracing::info!(
            restorable = token.is_some(),
            "screen capture source kept for the next share"
        );
        if let Some(t) = token
            && let Err(e) = crate::private_fs::write_private(&self.0, t.as_bytes())
        {
            tracing::warn!("couldn't keep the screen capture restore token: {e}");
        }
    }
}

/// The pixel layouts we take from PipeWire (all 4 bytes a pixel).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Layout {
    Bgrx,
    Rgbx,
}

/// Run PipeWire's loop for one stream until `stop`, sending each frame.
fn capture(
    fd: std::os::fd::OwnedFd,
    node: u32,
    tx: mpsc::SyncSender<YuvFrame>,
    stop: &Arc<AtomicBool>,
) -> Result<()> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_fd_rc(fd, None)?;
    let stream = pw::stream::StreamBox::new(
        &core,
        "ost-screen-share",
        pw::properties::properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Screen",
        },
    )?;
    struct Negotiated {
        layout: Option<Layout>,
        width: u32,
        height: u32,
        /// When the last frame was converted.
        last: Option<std::time::Instant>,
    }
    let ended = stop.clone();
    let _listener = stream
        .add_local_listener_with_user_data(Negotiated {
            layout: None,
            width: 0,
            height: 0,
            last: None,
        })
        .state_changed(move |_, _, _, new| {
            if matches!(
                new,
                pw::stream::StreamState::Error(_) | pw::stream::StreamState::Unconnected
            ) {
                ended.store(true, Ordering::Relaxed);
            }
        })
        .param_changed(|_, n, id, param| {
            let Some(param) = param else { return };
            if id != spa::param::ParamType::Format.as_raw() {
                return;
            }
            let mut info = spa::param::video::VideoInfoRaw::default();
            if info.parse(param).is_err() {
                return;
            }
            n.layout = match info.format() {
                spa::param::video::VideoFormat::BGRx | spa::param::video::VideoFormat::BGRA => {
                    Some(Layout::Bgrx)
                }
                spa::param::video::VideoFormat::RGBx | spa::param::video::VideoFormat::RGBA => {
                    Some(Layout::Rgbx)
                }
                _ => None,
            };
            (n.width, n.height) = (info.size().width, info.size().height);
            tracing::info!(format = ?info.format(), n.width, n.height, "screen capture format");
            LAST_SIZE.store(
                ((n.width as u64) << 32) | n.height as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
        })
        .process(move |stream, n| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let Some(layout) = n.layout else { return };
            if !take_frame(&mut n.last, std::time::Instant::now()) {
                return;
            }
            let datas = buffer.datas_mut();
            let Some(d) = datas.first_mut() else { return };
            let (offset, size, stride) = (
                d.chunk().offset() as usize,
                d.chunk().size() as usize,
                d.chunk().stride(),
            );
            let Some(bytes) = d.data() else { return };
            let stride = if stride > 0 {
                stride as usize
            } else {
                n.width as usize * 4
            };
            let Some(pixels) = bytes.get(offset..offset + size) else {
                return;
            };
            if let Some(frame) = to_i420(pixels, n.width, n.height, stride, layout) {
                // The encoder takes what it can; a full queue drops frames.
                let _ = tx.try_send(frame);
            }
        })
        .register()?;

    let format = spa::pod::object!(
        spa::utils::SpaTypes::ObjectParamFormat,
        spa::param::ParamType::EnumFormat,
        spa::pod::property!(
            spa::param::format::FormatProperties::MediaType,
            Id,
            spa::param::format::MediaType::Video
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::MediaSubtype,
            Id,
            spa::param::format::MediaSubtype::Raw
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::VideoFormat,
            Choice,
            Enum,
            Id,
            spa::param::video::VideoFormat::BGRx,
            spa::param::video::VideoFormat::BGRx,
            spa::param::video::VideoFormat::BGRA,
            spa::param::video::VideoFormat::RGBx,
            spa::param::video::VideoFormat::RGBA
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            spa::utils::Rectangle {
                width: 1920,
                height: 1080
            },
            spa::utils::Rectangle {
                width: 16,
                height: 16
            },
            spa::utils::Rectangle {
                width: 8192,
                height: 8192
            }
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            spa::utils::Fraction { num: 15, denom: 1 },
            spa::utils::Fraction { num: 0, denom: 1 },
            spa::utils::Fraction { num: 60, denom: 1 }
        ),
    );
    let bytes: Vec<u8> = spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &spa::pod::Value::Object(format),
    )
    .map_err(|e| anyhow::anyhow!("format pod: {e:?}"))?
    .0
    .into_inner();
    let mut params = [spa::pod::Pod::from_bytes(&bytes).context("format pod")?];
    stream.connect(
        spa::utils::Direction::Input,
        Some(node),
        pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
        &mut params,
    )?;

    // Check for the stop flag a few times a second.
    let weak = mainloop.downgrade();
    let stop_check = stop.clone();
    let timer = mainloop.loop_().add_timer(move |_| {
        if stop_check.load(Ordering::Relaxed)
            && let Some(l) = weak.upgrade()
        {
            l.quit();
        }
    });
    timer
        .update_timer(
            Some(std::time::Duration::from_millis(200)),
            Some(std::time::Duration::from_millis(200)),
        )
        .into_result()?;
    mainloop.run();
    stop.store(true, Ordering::Relaxed);
    Ok(())
}

/// The size a `w`x`h` source is sent at: fitted inside MAX_W x MAX_H,
/// never enlarged, with even sides (I420 halves them).
/// The size of the latest screen capture (as the desktop gives it).
static LAST_SIZE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The size of what the latest screen capture shares, once known.
pub fn last_size() -> Option<(u32, u32)> {
    let v = LAST_SIZE.load(std::sync::atomic::Ordering::Relaxed);
    let (w, h) = ((v >> 32) as u32, v as u32);
    (w > 0 && h > 0).then_some((w, h))
}

pub fn fitted(w: u32, h: u32) -> (u32, u32) {
    let scale = (MAX_W as f64 / w as f64)
        .min(MAX_H as f64 / h as f64)
        .min(1.0);
    let even = |v: f64| ((v as u32) & !1).max(2);
    (even(w as f64 * scale), even(h as f64 * scale))
}

/// Convert (and scale down) a 4-byte-a-pixel picture to I420 (BT.601,
/// studio range, as H.264 decoders expect). `None` if it's too short.
fn to_i420(px: &[u8], w: u32, h: u32, stride: usize, layout: Layout) -> Option<YuvFrame> {
    if w < 2 || h < 2 || px.len() < stride * (h as usize - 1) + w as usize * 4 {
        return None;
    }
    let (ow, oh) = fitted(w, h);
    let (ow_, oh_) = (ow as usize, oh as usize);
    // Source column and row for each output column and row.
    let xs: Vec<usize> = (0..ow_).map(|x| x * w as usize / ow_).collect();
    let ys: Vec<usize> = (0..oh_).map(|y| y * h as usize / oh_).collect();
    let rgb = |x: usize, y: usize| {
        let i = y * stride + x * 4;
        let (a, b, c) = (px[i] as i32, px[i + 1] as i32, px[i + 2] as i32);
        match layout {
            Layout::Bgrx => (c, b, a),
            Layout::Rgbx => (a, b, c),
        }
    };
    let mut data = vec![0u8; ow_ * oh_ * 3 / 2];
    let (y_plane, uv) = data.split_at_mut(ow_ * oh_);
    let (u_plane, v_plane) = uv.split_at_mut(ow_ * oh_ / 4);
    for (oy, &sy) in ys.iter().enumerate() {
        for (ox, &sx) in xs.iter().enumerate() {
            let (r, g, b) = rgb(sx, sy);
            y_plane[oy * ow_ + ox] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
        }
    }
    for cy in 0..oh_ / 2 {
        for cx in 0..ow_ / 2 {
            // Average the 2x2 block's colour.
            let (mut r, mut g, mut b) = (0, 0, 0);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (pr, pg, pb) = rgb(xs[cx * 2 + dx], ys[cy * 2 + dy]);
                (r, g, b) = (r + pr, g + pg, b + pb);
            }
            let (r, g, b) = (r / 4, g / 4, b / 4);
            let i = cy * (ow_ / 2) + cx;
            u_plane[i] = (((-38 * r - 74 * g + 112 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
            v_plane[i] = (((112 * r - 94 * g - 18 * b + 128) >> 8) + 128).clamp(0, 255) as u8;
        }
    }
    Some(YuvFrame {
        width: ow,
        height: oh,
        data,
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    #[test]
    fn streams_compare_by_their_place_on_the_desktop() {
        let left = StreamGeometry::of(Some((0, 0)), Some((1920, 1080)));
        let right = StreamGeometry::of(Some((1920, 0)), Some((1920, 1080)));
        assert!(left.same_place(&left));
        assert!(!left.same_place(&right), "another monitor of the same size");
        assert!(!left.same_place(&StreamGeometry::of(Some((0, 0)), Some((1280, 720)))));
        // What a portal leaves out isn't held against it.
        assert!(left.same_place(&StreamGeometry::of(None, Some((1920, 1080)))));
        assert!(left.same_place(&StreamGeometry::of(None, None)));
    }

    const FALLBACK: (f64, f64) = (1920.0, 1080.0);

    #[test]
    fn the_shared_monitor_is_found_inside_the_controlled_workspace() {
        // linuxlt 2026-12-03: the laptop screen at 0,0 and a second
        // monitor right of it, both 1920x1080; the second shared. KDE's
        // RemoteDesktop dialog gave the whole workspace: no position,
        // 3840x1080.
        let shared = StreamGeometry::of(Some((1920, 0)), Some((1920, 1080)));
        let workspace = StreamGeometry::of(None, Some((3840, 1080)));
        assert_eq!(
            shared.area_within(&workspace, FALLBACK),
            Some(((1920.0, 0.0), (1920.0, 1080.0)))
        );
        // The same monitor: all of it.
        assert_eq!(
            shared.area_within(&shared, FALLBACK),
            Some(((0.0, 0.0), (1920.0, 1080.0)))
        );
        // Another monitor alone: not there.
        let laptop = StreamGeometry::of(Some((0, 0)), Some((1920, 1080)));
        assert_eq!(shared.area_within(&laptop, FALLBACK), None);
        // Portals that say nothing: the whole stream at the fallback size.
        let unknown = StreamGeometry::of(None, None);
        assert_eq!(
            unknown.area_within(&unknown, (1280.0, 720.0)),
            Some(((0.0, 0.0), (1280.0, 720.0)))
        );
        // One monitor: the desktop's stream (no position) is all of it.
        assert_eq!(
            laptop.area_within(&StreamGeometry::of(None, Some((1920, 1080))), FALLBACK),
            Some(((0.0, 0.0), (1920.0, 1080.0)))
        );
        // A workspace that doesn't reach it: not there.
        assert_eq!(
            shared.area_within(&StreamGeometry::of(None, Some((1920, 1080))), FALLBACK),
            None
        );
    }

    use super::*;

    /// The share's sender thread drops the capture outside any runtime:
    /// the portal session's close still runs, on the runtime kept for it.
    #[test]
    fn the_portal_close_runs_when_dropped_off_the_runtime() {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let handle = rt.handle().clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let started = std::thread::spawn(move || {
            assert!(tokio::runtime::Handle::try_current().is_err());
            close_on(Some(&handle), async move {
                let _ = tx.send(());
            })
        })
        .join()
        .unwrap();
        assert!(started);
        rx.recv_timeout(std::time::Duration::from_secs(5))
            .expect("the close ran");
        // Without a kept runtime, off the runtime, nothing can run it.
        let none = std::thread::spawn(|| close_on(None, async {}))
            .join()
            .unwrap();
        assert!(!none);
    }

    #[test]
    fn frames_past_thirty_a_second_are_let_go_before_conversion() {
        let t0 = std::time::Instant::now();
        let mut last = None;
        let ms = std::time::Duration::from_millis;
        // A compositor offering 60 a second: every other frame is taken.
        let taken: Vec<bool> = (0..8)
            .map(|i| take_frame(&mut last, t0 + ms(1000 * i / 60)))
            .collect();
        assert_eq!(taken, [true, false, true, false, true, false, true, false]);
        // At 30 a second (or slower), every frame is.
        let mut last = None;
        assert!((0..6).all(|i| take_frame(&mut last, t0 + ms(1000 * i / 30))));
    }

    #[test]
    fn screens_are_fitted_to_720p_with_even_sides() {
        assert_eq!(fitted(1920, 1080), (1280, 720));
        assert_eq!(fitted(2560, 1600), (1152, 720));
        assert_eq!(fitted(1271, 681), (1270, 680));
        assert_eq!(fitted(800, 3000), (192, 720));
    }

    #[test]
    fn colours_convert_to_studio_range_i420() {
        // 4x2 BGRx: white on the left half, pure red on the right.
        let mut px = Vec::new();
        for _ in 0..2 {
            px.extend_from_slice(&[255, 255, 255, 0, 255, 255, 255, 0]);
            px.extend_from_slice(&[0, 0, 255, 0, 0, 0, 255, 0]);
        }
        let f = to_i420(&px, 4, 2, 16, Layout::Bgrx).unwrap();
        assert_eq!((f.width, f.height, f.data.len()), (4, 2, 12));
        assert_eq!(f.data[0], 235, "white is Y 235");
        assert_eq!(f.data[2], 82, "red is Y 82");
        // Chroma: white is neutral; red has V well above 128.
        assert_eq!((f.data[8], f.data[10]), (128, 128));
        assert!(f.data[11] > 200 && f.data[9] < 128);
        // RGBx reads the same picture with red and blue swapped.
        let f2 = to_i420(&px, 4, 2, 16, Layout::Rgbx).unwrap();
        assert_ne!(f2.data[2], 82);
        assert!(to_i420(&px[..10], 4, 2, 16, Layout::Bgrx).is_none());
    }
}

#[cfg(test)]
#[path = "screencast_more_tests.rs"]
mod more_tests;
