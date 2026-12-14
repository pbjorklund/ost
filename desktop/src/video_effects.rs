//! Teams' video effects on your camera: the background (None, Standard or
//! Portrait blur, one of Teams' catalog backgrounds, still or animated, or
//! a picture of your own), Adjust brightness and Soft focus. The choices are settings (shared with
//! the QML through backend.setting / setSetting); applying them hands the
//! engine (ost-vfx) what to do, downloading and playing a catalog
//! background (src/vfxplayer.cpp) when one is chosen.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::Context as _;
use ost_vfx::{Animated, Background, Blur, Picture, Settings};
use teams_cli::calling::webrtc_video::{SEND_H, SEND_W};

/// Teams' background catalog (the animated ones first, then the pictures),
/// as the calling app loads it.
pub const CATALOG_URL: &str =
    "https://statics.teams.cdn.office.net/evergreen-assets/backgroundimages/animated.json?v=7";
const CDN: &str = "https://statics.teams.cdn.office.net";
/// Your organization's backgrounds' ids here: "tenant:" and the AMS object
/// id (TASK-0641).
pub const TENANT_PREFIX: &str = "tenant:";
/// The most the catalog (about 22 KB) and one background (the animated
/// ones are 0.3 to 1.4 MB) may be: a bigger answer is given up as it
/// streams.
const CATALOG_MAX_BYTES: usize = 2 * 1024 * 1024;
const BACKGROUND_MAX_BYTES: usize = 32 * 1024 * 1024;

/// One of Teams' backgrounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub animated: bool,
    /// The background itself and its thumbnail (absolute URLs).
    pub src: String,
    pub thumb: String,
}

impl Entry {
    pub fn json(&self) -> serde_json::Value {
        serde_json::json!({ "id": self.id, "name": self.name, "animated": self.animated, "thumb": self.thumb })
    }
}

/// The catalog's entries from its JSON ({"videoBackgroundImages": [...]}).
pub fn parse_catalog(text: &str) -> Vec<Entry> {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    // An entry's addresses: https, or a path on Teams' CDN; anything
    // else (plain http) isn't fetched.
    let abs = |p: &str| {
        if p.starts_with("https://") {
            Some(p.to_string())
        } else if p.starts_with('/') {
            Some(format!("{CDN}{p}"))
        } else {
            None
        }
    };
    v.get("videoBackgroundImages")
        .and_then(|a| a.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|e| {
                    let s = |k: &str| {
                        e.get(k)
                            .and_then(|x| x.as_str())
                            .unwrap_or_default()
                            .to_string()
                    };
                    let (id, src) = (s("id"), s("src"));
                    if id.is_empty() || src.is_empty() {
                        return None;
                    }
                    Some(Entry {
                        name: s("name"),
                        animated: s("filetype") == "mp4",
                        thumb: abs(&s("thumb_src")).unwrap_or_default(),
                        src: abs(&src)?,
                        id,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn catalog_cell() -> &'static Mutex<Vec<Entry>> {
    static C: std::sync::OnceLock<Mutex<Vec<Entry>>> = std::sync::OnceLock::new();
    C.get_or_init(|| Mutex::new(Vec::new()))
}

/// The catalog as last loaded.
pub fn catalog() -> Vec<Entry> {
    catalog_cell().lock().unwrap().clone()
}

fn dir() -> PathBuf {
    crate::backend::cache_base().join("backgrounds")
}

/// The catalog's text from its answer's bytes: Teams' CDN may send it
/// gzip-encoded whatever was asked (seen on linuxlt 2026-12-10: "invalid
/// utf-8 sequence of 1 bytes from index 1", gzip's 1f 8b), with or without
/// saying so, and JSON never starts that way.
fn catalog_text(bytes: Vec<u8>) -> anyhow::Result<String> {
    let bytes = if teams_cli::net::looks_gzipped(&bytes) {
        teams_cli::net::gunzip_capped(&bytes, CATALOG_MAX_BYTES)?
    } else {
        bytes
    };
    Ok(String::from_utf8(bytes)?)
}

/// Load the catalog: from Teams' CDN, or the copy kept from last time when
/// it can't be reached.
pub async fn load_catalog() -> Vec<Entry> {
    let cached = dir().join("animated.json");
    let fresh = async {
        let r = teams_cli::auth::token_hosts::https_plain_client()
            .get(CATALOG_URL)
            .send()
            .await?
            .error_for_status()?;
        let bytes = teams_cli::net::read_capped_decoded(r, CATALOG_MAX_BYTES).await?;
        catalog_text(bytes)
    }
    .await;
    let text = match fresh {
        Ok(t) if !parse_catalog(&t).is_empty() => {
            let _ = std::fs::create_dir_all(dir());
            let _ = std::fs::write(&cached, &t);
            t
        }
        other => {
            if let Err(e) = other {
                tracing::warn!("background catalog: {e:#}");
            }
            std::fs::read_to_string(&cached).unwrap_or_default()
        }
    };
    let list = parse_catalog(&text);
    *catalog_cell().lock().unwrap() = list.clone();
    list
}

/// Your own backgrounds (Teams desktop's Add new keeps them on the device:
/// `<uuid>.jpeg` and `<uuid>_thumb.jpeg`).
pub fn uploads_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(std::env::temp_dir)
        .join("ost/backgrounds/uploads")
}

/// One of your own backgrounds: its id (Teams names it by its uuid) and
/// thumbnail.
#[derive(Clone, Debug, PartialEq)]
pub struct Upload {
    pub id: String,
    pub thumb: PathBuf,
}

/// Your backgrounds, oldest first.
pub fn uploads() -> Vec<Upload> {
    uploads_in(&uploads_dir())
}

fn uploads_in(dir: &Path) -> Vec<Upload> {
    let mut list: Vec<(std::time::SystemTime, Upload)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let id = name.strip_suffix(".jpeg")?;
            if id.ends_with("_thumb") || !is_upload_id(id) {
                return None;
            }
            let when = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::UNIX_EPOCH);
            Some((
                when,
                Upload {
                    id: id.to_string(),
                    thumb: dir.join(format!("{id}_thumb.jpeg")),
                },
            ))
        })
        .collect();
    list.sort_by_key(|(when, _)| *when);
    list.into_iter().map(|(_, u)| u).collect()
}

/// A uuid (an upload's id), never a path.
pub fn is_upload_id(id: &str) -> bool {
    uuid::Uuid::parse_str(id).is_ok()
}

/// Why Add new turned a picture down (Teams' messages).
#[derive(Debug, PartialEq)]
pub enum AddError {
    InvalidType,
    InvalidSize,
    Failed,
}

impl AddError {
    pub fn message(&self) -> String {
        match self {
            AddError::InvalidType => {
                crate::backend::tr("Couldn't add background: Invalid image type.")
            }
            AddError::InvalidSize => {
                crate::backend::tr("Couldn't add background: Invalid image size.")
            }
            AddError::Failed => crate::backend::tr("Couldn't add background."),
        }
    }
}

unsafe extern "C" {
    fn ost_vfx_import_picture(
        src: *const core::ffi::c_char,
        dst: *const core::ffi::c_char,
        thumb: *const core::ffi::c_char,
    ) -> i32;
}

/// Add the picture at `src` as one of your backgrounds; its id.
pub fn add_upload(src: &Path) -> Result<String, AddError> {
    add_upload_in(src, &uploads_dir())
}

/// [`add_upload`] into the folder `dir`.
fn add_upload_in(src: &Path, dir: &Path) -> Result<String, AddError> {
    // Teams' file picker offers these; anything else isn't an image to it.
    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !["png", "jpeg", "jpg", "bmp"].contains(&ext.as_str()) {
        return Err(AddError::InvalidType);
    }
    // Your own pictures: the folders owner-only (0700), the files 0600
    // (vfxpicture.cpp writes them so).
    teams_cli::private_fs::create_private_dir(dir).map_err(|_| AddError::Failed)?;
    let id = uuid::Uuid::new_v4().to_string();
    let c = |p: &Path| {
        std::ffi::CString::new(p.to_string_lossy().as_bytes()).map_err(|_| AddError::Failed)
    };
    let (s, d, t) = (
        c(src)?,
        c(&dir.join(format!("{id}.jpeg")))?,
        c(&dir.join(format!("{id}_thumb.jpeg")))?,
    );
    // SAFETY: three NUL-terminated paths alive for the call; vfxpicture.cpp
    // only reads them (QImage, no GUI objects, so any thread will do).
    match unsafe { ost_vfx_import_picture(s.as_ptr(), d.as_ptr(), t.as_ptr()) } {
        0 => Ok(id),
        1 => Err(AddError::InvalidType),
        2 => Err(AddError::InvalidSize),
        _ => {
            let _ = std::fs::remove_file(dir.join(format!("{id}.jpeg")));
            let _ = std::fs::remove_file(dir.join(format!("{id}_thumb.jpeg")));
            Err(AddError::Failed)
        }
    }
}

/// Remove one of your backgrounds.
pub fn remove_upload(id: &str) -> bool {
    if !is_upload_id(id) {
        return false;
    }
    let dir = uploads_dir();
    let gone = std::fs::remove_file(dir.join(format!("{id}.jpeg"))).is_ok();
    let _ = std::fs::remove_file(dir.join(format!("{id}_thumb.jpeg")));
    gone
}

/// Where a background is kept once downloaded: its address's file name,
/// in the backgrounds folder (None for a name that isn't one: empty, `.`
/// or `..`).
fn local_path(e: &Entry) -> Option<PathBuf> {
    let name = e
        .src
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .rsplit('/')
        .next()
        .unwrap_or_default();
    if name.is_empty() || name == "." || name == ".." || name.contains('\\') {
        return None;
    }
    Some(dir().join(name))
}

/// One of your organization's backgrounds as the views list it: its id
/// ("tenant:" and the object id), name, whether it's required, and its
/// thumbnail as a local file (the media store wants the Skype token, so
/// pictures are fetched here, not by the views).
#[derive(Clone, Debug, PartialEq)]
pub struct TenantEntry {
    pub id: String,
    pub name: String,
    pub required: bool,
    pub thumb: PathBuf,
    pub src: String,
    /// The thumbnail's AMS address.
    pub thumb_src: String,
}

impl TenantEntry {
    pub fn json(&self) -> serde_json::Value {
        // (A thumbnail not fetched yet: none; it's fetched again later.)
        let thumb = if self.thumb.exists() {
            format!("file://{}", self.thumb.display())
        } else {
            String::new()
        };
        serde_json::json!({ "id": self.id, "name": self.name, "isRequired": self.required, "thumb": thumb })
    }
}

/// Your organization's backgrounds: None until they've loaded.
static TENANT: Mutex<Option<Vec<TenantEntry>>> = Mutex::new(None);

/// Your organization's backgrounds as last loaded (none before).
pub fn tenant() -> Vec<TenantEntry> {
    TENANT.lock().unwrap().clone().unwrap_or_default()
}

/// Whether your organization's backgrounds have loaded (an answer, empty
/// or not).
pub fn tenant_loaded() -> bool {
    TENANT.lock().unwrap().is_some()
}

/// Forget them (signing out: they're the account's).
pub fn forget_tenant() {
    *TENANT.lock().unwrap() = None;
}

/// An ECS Calling flag as ECS sends it (a boolean or its text), else
/// Teams' default.
pub fn ecs_flag(key: &str, default: bool) -> bool {
    teams_cli::api::ecs::setting("calling", key).map_or(default, |v| {
        v.as_bool()
            .unwrap_or_else(|| v.as_str().is_some_and(|t| t.eq_ignore_ascii_case("true")))
    })
}

/// What your organization enforces on the background, as Teams'
/// useGetBackgroundEffect (26304) applies it: a required organization
/// image (ECS enableRequiredTenantBackground) whatever was chosen; Blur for
/// None while blur is mandatory (ECS enableMandatoryBackground and
/// enableMandatoryBackgroundPolicy); Blur for an organization image the
/// organization no longer offers.
#[derive(Debug, Default, PartialEq)]
pub struct Enforcement {
    pub required: Option<String>,
    pub mandatory_blur: bool,
    /// The organization's backgrounds' ids, once loaded.
    pub offered: Option<Vec<String>>,
}

impl Enforcement {
    fn current() -> Self {
        let list = TENANT.lock().unwrap().clone();
        let required = if ecs_flag("enableRequiredTenantBackground", true) {
            list.as_ref()
                .and_then(|l| l.iter().find(|e| e.required).map(|e| e.id.clone()))
        } else {
            None
        };
        Enforcement {
            required,
            mandatory_blur: ecs_flag("enableMandatoryBackground", true)
                && ecs_flag("enableMandatoryBackgroundPolicy", false),
            offered: list.map(|l| l.into_iter().map(|e| e.id).collect()),
        }
    }
}

/// The background to apply for `c` under `e` (Teams' blur here is its
/// standard blur).
pub fn enforce(c: Choice, e: &Enforcement) -> Choice {
    if let Some(id) = &e.required {
        return Choice::Catalog(id.clone());
    }
    match c {
        Choice::None if e.mandatory_blur => Choice::Blur(Blur::Standard),
        Choice::Catalog(id)
            if id.starts_with(TENANT_PREFIX)
                && e.offered.as_ref().is_some_and(|o| !o.contains(&id)) =>
        {
            Choice::Blur(Blur::Standard)
        }
        c => c,
    }
}

fn tenant_dir() -> PathBuf {
    crate::backend::cache_base().join("tenant-backgrounds")
}

/// A safe file name for an object id.
fn tenant_file(id: &str, kind: &str) -> Option<PathBuf> {
    let ok = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    ok.then(|| tenant_dir().join(format!("{id}.{kind}")))
}

/// Load your organization's backgrounds as Teams does (ECS Calling
/// enableTenantMeetingBackgroundImages, on by default; the meeting
/// branding policy), with their thumbnails.
pub async fn load_tenant() -> Vec<TenantEntry> {
    // (Its gates are ECS settings: wait a while for them.)
    teams_cli::api::ecs::wait_loaded(Duration::from_secs(30)).await;
    let with_ecs = teams_cli::api::ecs::loaded();
    let list = if ecs_flag("enableTenantMeetingBackgroundImages", true) {
        match fetch_tenant().await {
            Ok(l) => Some(l),
            Err(e) => {
                // (Not loaded: tried again later, see tenant_may_retry.)
                tracing::info!("organization backgrounds: {e:#}");
                None
            }
        }
    } else {
        Some(Vec::new())
    };
    tracing::info!(
        count = list.as_ref().map(Vec::len),
        "organization backgrounds"
    );
    if list.is_some() {
        *TENANT.lock().unwrap() = list.clone();
        TENANT_WITH_ECS.store(with_ecs, Ordering::SeqCst);
    }
    reapply_if_enforcement_changed();
    let thumbs = list.is_none() || fetch_tenant_thumbs().await;
    note_tenant(list.is_some() && thumbs);
    list.unwrap_or_default()
}

async fn fetch_tenant() -> anyhow::Result<Vec<TenantEntry>> {
    let client = teams_cli::api::client::TeamsClient::new().await?;
    let images = teams_cli::api::meeting_branding::tenant_backgrounds(&client).await?;
    Ok(images
        .into_iter()
        .filter_map(|i| {
            let thumb = tenant_file(&i.id, "thumb")?;
            Some(TenantEntry {
                id: format!("{TENANT_PREFIX}{}", i.id),
                name: i.name,
                required: i.required,
                thumb,
                src: i.src,
                thumb_src: i.thumb,
            })
        })
        .collect())
}

/// Whether some of your organization's backgrounds have no thumbnail yet.
pub fn tenant_thumbs_missing() -> bool {
    tenant().iter().any(|e| !e.thumb.exists())
}

/// Fetch the thumbnails not fetched yet; whether they all came.
pub async fn fetch_tenant_thumbs() -> bool {
    let missing: Vec<TenantEntry> = tenant().into_iter().filter(|e| !e.thumb.exists()).collect();
    if missing.is_empty() {
        return true;
    }
    let client = match teams_cli::api::client::TeamsClient::new().await {
        Ok(c) => c,
        Err(e) => {
            tracing::info!("organization background thumbnails: {e:#}");
            return false;
        }
    };
    let mut all = true;
    for e in missing {
        let got = async {
            let bytes = client
                .ams_get_capped(&e.thumb_src, BACKGROUND_MAX_BYTES)
                .await?;
            std::fs::create_dir_all(tenant_dir())?;
            write_atomic(&e.thumb, &bytes)
        }
        .await;
        if let Err(err) = got {
            tracing::info!("organization background thumbnail: {err:#}");
            all = false;
        }
    }
    all
}

/// [`fetch_tenant_thumbs`], a failure noted for [`tenant_may_retry`].
pub async fn fetch_tenant_thumbs_noting() {
    let ok = fetch_tenant_thumbs().await;
    note_tenant(ok);
}

/// Loads of your organization's backgrounds or their thumbnails wait a
/// while after one fails (no request loop on a lasting error).
static TENANT_FAILED: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Whether a load may start now.
pub fn tenant_may_retry() -> bool {
    TENANT_FAILED
        .lock()
        .unwrap()
        .is_none_or(|t| t.elapsed() >= Duration::from_secs(120))
}

fn note_tenant(ok: bool) {
    *TENANT_FAILED.lock().unwrap() = (!ok).then(std::time::Instant::now);
}

/// A required organization image didn't load: try again a while later
/// (three times at most), unless the effects changed meanwhile.
fn retry_required(generation: u64) {
    static TRIES: AtomicU64 = AtomicU64::new(0);
    let n = TRIES.fetch_add(1, Ordering::Relaxed);
    if n >= 3 {
        return;
    }
    crate::backend::runtime().spawn(async move {
        tokio::time::sleep(Duration::from_secs(60 * (n + 1))).await;
        if GENERATION.load(Ordering::SeqCst) == generation {
            apply(&crate::backend::load_settings());
        }
    });
}

/// A load of your organization's backgrounds (or their missing
/// thumbnails) is running.
static TENANT_LOADING: AtomicBool = AtomicBool::new(false);

/// Load your organization's backgrounds, or the thumbnails still missing,
/// unless a load is running or a failed one is waiting
/// ([`tenant_may_retry`]); `done` runs after. Whether it started.
pub fn start_tenant_load(done: impl FnOnce() + Send + 'static) -> bool {
    start_load(false, done)
}

/// [`start_tenant_load`]; `full` reads the list again even when loaded.
fn start_load(full: bool, done: impl FnOnce() + Send + 'static) -> bool {
    if !tenant_may_retry() || TENANT_LOADING.swap(true, Ordering::SeqCst) {
        return false;
    }
    crate::backend::runtime().spawn(async move {
        if tenant_loaded() && !full {
            fetch_tenant_thumbs_noting().await;
        } else {
            load_tenant().await;
        }
        // ECS loaded while that read used the defaults (ecs_loaded found
        // this load running): read it again with ECS' settings.
        if tenant_loaded()
            && !TENANT_WITH_ECS.load(Ordering::SeqCst)
            && teams_cli::api::ecs::loaded()
        {
            load_tenant().await;
        }
        TENANT_LOADING.store(false, Ordering::SeqCst);
        done();
    });
    true
}

/// Tell an open picker to read the organization's backgrounds and the
/// policy again.
fn notify_picker() {
    if let Some(qt) = PICKER_QT.get() {
        let _ = qt.queue(|this| this.video_tenant_backgrounds_ready());
    }
}

/// ECS loaded (after the start or a sign-in): load the organization's
/// backgrounds if they haven't loaded (what it enforces needs them), apply
/// what it now enforces, and have an open picker read the policy again.
pub fn ecs_loaded() {
    reapply_if_enforcement_changed();
    // (A list read before ECS loaded used Teams' defaults for its gates,
    // enableTenantMeetingBackgroundImages and the licence check: read it
    // again with ECS' settings.)
    let stale = tenant_loaded() && !TENANT_WITH_ECS.load(Ordering::SeqCst);
    let read = !tenant_loaded() || stale;
    if !read || !start_load(true, notify_picker) {
        notify_picker();
    }
}

/// The organization's backgrounds were read with ECS' settings loaded.
static TENANT_WITH_ECS: AtomicBool = AtomicBool::new(false);

/// The call backend's thread, once a picker has read the organization's
/// backgrounds (to tell it the policy changed).
pub static PICKER_QT: std::sync::OnceLock<
    cxx_qt::CxxQtThread<crate::backend::calling::qobject::CallBackend>,
> = std::sync::OnceLock::new();

/// The background last applied, after what the organization enforces.
static APPLIED: Mutex<Option<Choice>> = Mutex::new(None);

/// What the organization enforces changed what applies (its backgrounds or
/// ECS loaded): apply the settings again.
fn reapply_if_enforcement_changed() {
    let map = crate::backend::load_settings();
    let now = enforce(choice(&map), &Enforcement::current());
    if APPLIED.lock().unwrap().as_ref() != Some(&now) {
        apply(&map);
    }
}

/// Write `bytes` to `path` through a temporary file of its own (writers of
/// other files, or of this one at once, never share one).
fn write_atomic(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    static N: AtomicU64 = AtomicU64::new(0);
    let name = path
        .file_name()
        .context("No file name")?
        .to_string_lossy()
        .into_owned();
    let tmp = path.with_file_name(format!(
        "{name}.{}.{}.part",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })?;
    Ok(())
}

/// Fetch one of your organization's backgrounds (once; kept after).
async fn download_tenant(e: &TenantEntry) -> anyhow::Result<PathBuf> {
    let id = e.id.trim_start_matches(TENANT_PREFIX);
    let path = tenant_file(id, "img").context("Not an organization background")?;
    if path.exists() {
        return Ok(path);
    }
    let client = teams_cli::api::client::TeamsClient::new().await?;
    let bytes = client.ams_get_capped(&e.src, BACKGROUND_MAX_BYTES).await?;
    std::fs::create_dir_all(tenant_dir())?;
    write_atomic(&path, &bytes)?;
    Ok(path)
}

async fn download(e: &Entry) -> anyhow::Result<PathBuf> {
    let path = local_path(e).context("Not a background's address")?;
    if path.exists() {
        return Ok(path);
    }
    anyhow::ensure!(
        e.src.starts_with("https://"),
        "Backgrounds load over https only"
    );
    let r = teams_cli::auth::token_hosts::https_plain_client()
        .get(&e.src)
        .send()
        .await?
        .error_for_status()?;
    let bytes = teams_cli::net::read_capped_decoded(r, BACKGROUND_MAX_BYTES).await?;
    std::fs::create_dir_all(dir())?;
    let tmp = path.with_extension("part");
    std::fs::write(&tmp, &bytes)?;
    std::fs::rename(&tmp, &path)?;
    Ok(path)
}

unsafe extern "C" {
    fn ost_vfx_player_open(
        path: *const core::ffi::c_char,
        width: i32,
        height: i32,
    ) -> *mut core::ffi::c_void;
    fn ost_vfx_player_fps(player: *mut core::ffi::c_void) -> f64;
    fn ost_vfx_player_next(player: *mut core::ffi::c_void, out: *mut u8) -> bool;
    fn ost_vfx_player_close(player: *mut core::ffi::c_void);
}

/// A background being played at the camera's size.
struct Player(*mut core::ffi::c_void);

// SAFETY: the handle is FFmpeg decoder state (vfxplayer.cpp: no Qt
// objects, no thread-locals) owned by this value alone, so it may move to
// the thread that plays it. Player is not Sync, so only the thread that
// holds it calls fps/next, never two at once.
unsafe impl Send for Player {}

impl Player {
    fn open(path: &Path) -> Option<Self> {
        let c = std::ffi::CString::new(path.to_string_lossy().as_bytes()).ok()?;
        // SAFETY: a NUL-terminated path; null means it couldn't be opened.
        let p = unsafe { ost_vfx_player_open(c.as_ptr(), SEND_W as i32, SEND_H as i32) };
        (!p.is_null()).then_some(Self(p))
    }

    fn fps(&self) -> f64 {
        // SAFETY: `self.0` is the non-null handle open() returned, live
        // until Drop; fps only reads it.
        unsafe { ost_vfx_player_fps(self.0) }
    }

    fn next(&mut self) -> Option<Picture> {
        let mut data = vec![0u8; (SEND_W * SEND_H * 3 / 2) as usize];
        // SAFETY: the live handle (as in fps), opened at SEND_W x SEND_H
        // (both even), so the I420 frame it writes is SEND_W * SEND_H * 3 / 2
        // bytes: exactly `data`'s length.
        unsafe { ost_vfx_player_next(self.0, data.as_mut_ptr()) }
            .then(|| Picture::from_i420(SEND_W, SEND_H, data))
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        // SAFETY: the handle open() returned, closed only here (Drop runs
        // once) and not used after.
        unsafe { ost_vfx_player_close(self.0) }
    }
}

/// Teams' Custom Filters video app (Frames and Styles).
pub const FILTERS_APP: &str = "73d49226-b5c0-42f0-b918-acd20e8a22d8";

/// One of the app's filters: Teams shows its name without the category
/// prefix ("Frames_Crystal" is "Crystal" under Frames).
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub id: String,
    pub name: String,
    pub category: String,
    pub thumb: String,
}

/// The app's page and filters from its definition
/// (meetingExtensionDefinition: videoAppContentUrl, filters).
pub fn parse_filters(def: &serde_json::Value) -> (String, Vec<Filter>) {
    let m = &def["meetingExtensionDefinition"];
    let url = m["videoAppContentUrl"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let list = m["filters"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|f| {
                    let full = f["name"].as_str()?;
                    let (category, name) = full.split_once('_').unwrap_or(("", full));
                    Some(Filter {
                        id: f["id"].as_str()?.to_string(),
                        name: name.to_string(),
                        category: category.to_string(),
                        thumb: f["thumbnail"].as_str().unwrap_or_default().to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    (url, list)
}

// The filter app's frames: its page (qml/VideoFilterHost.qml) connects to
// a WebSocket on 127.0.0.1 with a secret path; each camera frame goes to it
// as a binary message (a 16-byte header — u32 width, u32 height, u64
// sequence, little endian — then NV12) and comes back processed the same
// way, one at a time.

/// The filters app's origin, the only one whose page may connect
/// (crate::loopback_ws): set as the page is given the address.
static FILTER_ORIGIN: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
/// The page's one connection (crate::loopback_ws).
static FILTER_BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The page's address for the frames, for a page of `origin`
/// ([`filter_socket`]).
pub fn filter_socket_for(origin: &str) -> String {
    if let Ok(mut o) = FILTER_ORIGIN.lock() {
        *o = origin.to_string();
    }
    filter_socket()
}

/// The page's address for the frames (`ws://127.0.0.1:<port>/<secret>`),
/// starting the server on first use.
pub fn filter_socket() -> String {
    static URL: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    URL.get_or_init(|| {
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let std_listener = match std::net::TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(e) => {
                tracing::warn!("filter frames: {e}");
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
                    if let Err(e) = serve_filter_page(stream, &path).await {
                        tracing::debug!("filter frames: {e:#}");
                    }
                });
            }
        });
        format!("ws://127.0.0.1:{port}/{secret}")
    })
    .clone()
}

/// A frame as the page takes it.
pub fn encode_frame(f: &ost_vfx::filter::Frame) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + f.data.len());
    out.extend_from_slice(&f.width.to_le_bytes());
    out.extend_from_slice(&f.height.to_le_bytes());
    out.extend_from_slice(&f.seq.to_le_bytes());
    out.extend_from_slice(&f.data);
    out
}

/// A processed frame from the page.
pub fn decode_frame(b: &[u8]) -> Option<ost_vfx::filter::Frame> {
    if b.len() <= 16 {
        return None;
    }
    let width = u32::from_le_bytes(b[0..4].try_into().ok()?);
    let height = u32::from_le_bytes(b[4..8].try_into().ok()?);
    let seq = u64::from_le_bytes(b[8..16].try_into().ok()?);
    let data = b[16..].to_vec();
    ost_vfx::yuv420_len(width, height)
        .is_some_and(|n| data.len() >= n)
        .then_some(ost_vfx::filter::Frame {
            width,
            height,
            seq,
            data,
        })
}

async fn serve_filter_page(stream: tokio::net::TcpStream, path: &str) -> anyhow::Result<()> {
    use futures::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;
    // Only the filters app's page that was given the secret path, one
    // connection at a time.
    let origin_ok = |o: &str| {
        FILTER_ORIGIN
            .lock()
            .is_ok_and(|e| crate::loopback_ws::origin_is(o, &e))
    };
    let (mut ws, _busy) = crate::loopback_ws::accept(stream, path, origin_ok, &FILTER_BUSY).await?;
    let mut after = 0u64;
    loop {
        let frame = tokio::task::spawn_blocking(move || {
            ost_vfx::filter::next_frame(after, Duration::from_millis(500))
        })
        .await?;
        let Some(frame) = frame else { continue };
        after = frame.seq;
        ws.send(Message::Binary(encode_frame(&frame).into()))
            .await?;
        // The app's result (or give up on this frame after a second).
        match tokio::time::timeout(Duration::from_secs(1), ws.next()).await {
            Ok(Some(Ok(Message::Binary(b)))) => {
                if let Some(f) = decode_frame(&b) {
                    ost_vfx::filter::put_processed(f);
                }
            }
            Ok(Some(Ok(Message::Close(_)))) | Ok(None) => return Ok(()),
            Ok(Some(Err(e))) => return Err(e.into()),
            _ => {}
        }
    }
}

/// Each apply's number: a background still loading or playing stops when a
/// newer choice is made.
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn flag(map: &serde_json::Map<String, serde_json::Value>, key: &str) -> bool {
    map.get(key).and_then(|v| v.as_str()) == Some("true")
}

/// "#RRGGBB" as RGB.
pub fn parse_hex(s: &str) -> Option<[u8; 3]> {
    let h = s.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    // `get`: a multi-byte character made `h[i..i + 2]` panic (TASK-0456).
    let b = |i: usize| u8::from_str_radix(h.get(i..i + 2)?, 16).ok();
    Some([b(0)?, b(2)?, b(4)?])
}

pub fn hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// The colour at (`fx`, `fy`) (0–1 across the picture) of the frame your
/// preview shows.
pub fn preview_colour_at(fx: f64, fy: f64) -> Option<[u8; 3]> {
    let f = teams_cli::calling::frames::latest("self")?;
    let (w, h) = (f.width as usize, f.height as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let x = ((fx.clamp(0.0, 1.0) * (w - 1) as f64).round() as usize).min(w - 1);
    let y = ((fy.clamp(0.0, 1.0) * (h - 1) as f64).round() as usize).min(h - 1);
    let i = (y * w + x) * 4;
    f.rgba().get(i..i + 3).map(|p| [p[0], p[1], p[2]])
}

/// What background a setting value names.
#[derive(Clone, Debug, PartialEq)]
pub enum Choice {
    None,
    Blur(Blur),
    Catalog(String),
}

pub fn choice(map: &serde_json::Map<String, serde_json::Value>) -> Choice {
    let get = |k: &str| map.get(k).and_then(|v| v.as_str()).unwrap_or_default();
    match get("videoBackground") {
        "" | "none" => Choice::None,
        "blur" => Choice::Blur(if get("videoBlur") == "portrait" {
            Blur::Portrait
        } else {
            Blur::Standard
        }),
        id => Choice::Catalog(id.to_string()),
    }
}

/// Apply the effects chosen in `map`.
pub fn apply(map: &serde_json::Map<String, serde_json::Value>) {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let mut s = Settings {
        brightness: flag(map, "adjustBrightness"),
        soft_focus: flag(map, "softFocus"),
        // Teams' Denoising is on until you turn it off.
        denoise: map.get("videoDenoising").and_then(|v| v.as_str()) != Some("false"),
        green_screen: flag(map, "greenScreen").then(|| ost_vfx::GreenScreen {
            color: map
                .get("greenScreenColor")
                .and_then(|v| v.as_str())
                .and_then(parse_hex),
        }),
        background: ost_vfx::current().background,
    };
    // What the organization enforces needs its backgrounds: load them once,
    // a while after the start (Teams reads its policies as it starts).
    static LOAD: std::sync::Once = std::sync::Once::new();
    if !LOAD.is_completed() && !cfg!(test) && !tenant_loaded() && teams_cli::auth::has_credentials()
    {
        LOAD.call_once(|| {
            crate::backend::runtime().spawn(async {
                tokio::time::sleep(std::time::Duration::from_secs(20)).await;
                // (Mandatory blur is ECS': applied once it has loaded.)
                teams_cli::api::ecs::wait_loaded(std::time::Duration::from_secs(60)).await;
                if tenant_loaded() || !start_tenant_load(notify_picker) {
                    reapply_if_enforcement_changed();
                }
            });
        });
    }
    let enforced = enforce(choice(map), &Enforcement::current());
    *APPLIED.lock().unwrap() = Some(enforced.clone());
    match enforced {
        Choice::None => s.background = Background::None,
        Choice::Blur(kind) => s.background = Background::Blur(kind),
        Choice::Catalog(id) => {
            // The current background stays until the new one is ready; a
            // required organization image has Blur meanwhile (never the
            // camera as it is), and Blur stays if it can't load.
            let required = Enforcement::current().required.as_deref() == Some(id.as_str());
            if required {
                s.background = Background::Blur(Blur::Standard);
            }
            ost_vfx::set(s.clone());
            crate::backend::runtime().spawn(async move {
                if let Err(e) = load_background(&id, generation).await {
                    tracing::warn!("background {id}: {e:#}");
                    // Not applied: the next refresh of what the
                    // organization enforces tries it again.
                    let mut applied = APPLIED.lock().unwrap();
                    if applied.as_ref() == Some(&Choice::Catalog(id.clone())) {
                        *applied = None;
                    }
                    drop(applied);
                    if required {
                        retry_required(generation);
                    }
                }
            });
            return;
        }
    }
    ost_vfx::set(s);
}

async fn load_background(id: &str, generation: u64) -> anyhow::Result<()> {
    if is_upload_id(id) {
        let path = uploads_dir().join(format!("{id}.jpeg"));
        anyhow::ensure!(path.exists(), "removed");
        return tokio::task::spawn_blocking(move || play(&path, generation)).await?;
    }
    if id.starts_with(TENANT_PREFIX) {
        let list = if tenant_loaded() {
            tenant()
        } else {
            load_tenant().await
        };
        let entry = list
            .into_iter()
            .find(|e| e.id == id)
            .ok_or_else(|| anyhow::anyhow!("not among your organization's backgrounds"))?;
        let path = download_tenant(&entry).await?;
        return tokio::task::spawn_blocking(move || play(&path, generation)).await?;
    }
    let mut list = catalog();
    if list.is_empty() {
        list = load_catalog().await;
    }
    let entry = list
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| anyhow::anyhow!("not in Teams' catalog"))?;
    let path = download(&entry).await?;
    tokio::task::spawn_blocking(move || play(&path, generation)).await?
}

fn set_background(b: Background, generation: u64) -> bool {
    if GENERATION.load(Ordering::SeqCst) != generation {
        return false;
    }
    let mut s = ost_vfx::current();
    s.background = b;
    ost_vfx::set(s);
    true
}

/// Show the background at `path`: a picture once, an animation frame by
/// frame (resting while no camera uses it) until another is chosen.
fn play(path: &Path, generation: u64) -> anyhow::Result<()> {
    let mut player = Player::open(path).ok_or_else(|| anyhow::anyhow!("can't be played"))?;
    let fps = player.fps();
    let first = player
        .next()
        .ok_or_else(|| anyhow::anyhow!("has no picture"))?;
    if fps <= 0.0 {
        set_background(Background::Picture(Arc::new(first)), generation);
        return Ok(());
    }
    let anim = Animated::new();
    anim.set_frame(first);
    if !set_background(Background::Animated(anim.clone()), generation) {
        return Ok(());
    }
    let every = std::time::Duration::from_secs_f64(1.0 / fps.clamp(1.0, 30.0));
    let mut next = std::time::Instant::now() + every;
    while GENERATION.load(Ordering::SeqCst) == generation {
        if !anim.in_use() {
            std::thread::sleep(std::time::Duration::from_millis(200));
            next = std::time::Instant::now();
            continue;
        }
        let Some(frame) = player.next() else { break };
        anim.set_frame(frame);
        let now = std::time::Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        }
        next = next.max(now) + every;
    }
    Ok(())
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// Teams' catalog as its CDN sent it gzip-encoded (animated.json?v=7,
    /// 2026-12-10: 1848 bytes for 22005, 76 backgrounds, 6 animated).
    const CATALOG_GZ: &[u8] = include_bytes!("testdata/background-catalog.json.gz");

    #[test]
    fn a_gzip_encoded_catalog_loads_fully() {
        let text = catalog_text(CATALOG_GZ.to_vec()).unwrap();
        let list = parse_catalog(&text);
        assert_eq!(list.len(), 76);
        assert_eq!(list.iter().filter(|e| e.animated).count(), 6);
        assert_eq!(list[0].id, "Microsoft_feelingDreamy2Animated");
        assert_eq!(list[75].name, "Obsidian Background Roseway 1");
        // The same as it reads unencoded; and bytes that are neither aren't
        // taken for it.
        assert_eq!(catalog_text(text.clone().into_bytes()).unwrap(), text);
        assert!(catalog_text(vec![b'{', 0x8b]).is_err());
    }

    #[test]
    fn the_catalog_reads_as_teams_lists_it() {
        let list = parse_catalog(
            r#"{"videoBackgroundImages":[
            {"name":"Animated feeling dreamy 2","id":"Microsoft_feelingDreamy2Animated","filetype":"mp4",
             "src":"/evergreen-assets/backgroundimages/animated/feelingDreamy2Animated.mp4?v=0.1",
             "thumb_src":"/evergreen-assets/backgroundimages/animated/feelingDreamy2Animated_thumb.png?v=0.1"},
            {"name":"Gold shimmer holiday","id":"Microsoft_goldShimmerHoliday","filetype":"jpg",
             "src":"/evergreen-assets/backgroundimages/goldShimmerHoliday.jpg?v=0.1",
             "thumb_src":"/evergreen-assets/backgroundimages/goldShimmerHoliday_thumb.jpg?v=0.1"},
            {"name":"broken"}]}"#,
        );
        assert_eq!(list.len(), 2);
        assert!(list[0].animated && !list[1].animated);
        assert_eq!(
            list[1].src,
            "https://statics.teams.cdn.office.net/evergreen-assets/backgroundimages/goldShimmerHoliday.jpg?v=0.1"
        );
        assert_eq!(
            local_path(&list[1]).unwrap().file_name().unwrap(),
            "goldShimmerHoliday.jpg"
        );
        // Plain http entries aren't taken; a plain http thumbnail isn't
        // shown.
        let list = parse_catalog(
            r#"{"videoBackgroundImages":[
            {"id":"a","src":"http://x.example/a.jpg","thumb_src":"/t.png"},
            {"id":"b","src":"x.example/b.jpg"},
            {"id":"c","src":"https://statics.teams.cdn.office.net/c.jpg","thumb_src":"http://x.example/t.png"}]}"#,
        );
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].id.as_str(), list[0].thumb.as_str()), ("c", ""));
        // A name that isn't a file's isn't kept.
        for src in [
            "https://statics.teams.cdn.office.net/a/..",
            "https://statics.teams.cdn.office.net/a/.",
            "https://statics.teams.cdn.office.net/a/",
            "https://statics.teams.cdn.office.net/..?v=1",
            "https://statics.teams.cdn.office.net/a/..#x",
        ] {
            let e = Entry {
                id: "x".into(),
                name: String::new(),
                animated: false,
                src: src.into(),
                thumb: String::new(),
            };
            assert!(local_path(&e).is_none(), "{src}");
        }
    }

    #[test]
    fn uploads_are_listed_by_their_uuid_oldest_first() {
        let dir = std::env::temp_dir().join(format!("ost-uploads-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (
            "7dfbac61-4292-4c1a-b3ba-abf4ce314c8b",
            "0a1b2c3d-4292-4c1a-b3ba-abf4ce314c8b",
        );
        for name in [
            format!("{a}.jpeg"),
            format!("{a}_thumb.jpeg"),
            "notes.jpeg".into(),
            "x.png".into(),
        ] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(dir.join(format!("{b}.jpeg")), b"x").unwrap();
        let list = uploads_in(&dir);
        assert_eq!(
            list.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(),
            [a, b]
        );
        assert_eq!(list[0].thumb, dir.join(format!("{a}_thumb.jpeg")));
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(!is_upload_id("../x"));
        assert_eq!(
            add_upload(Path::new("/tmp/a.gif")),
            Err(AddError::InvalidType)
        );
    }

    /// Your own background and its thumbnail are owner-only, in folders
    /// only you can enter.
    #[test]
    fn added_backgrounds_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let base = std::env::temp_dir().join(format!("ost-uploads-private-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        // A 400 x 400 24-bit BMP.
        let (w, h) = (400u32, 400u32);
        let size = w * h * 3;
        let mut bmp = b"BM".to_vec();
        for v in [54 + size, 0, 54, 40, w, h] {
            bmp.extend_from_slice(&v.to_le_bytes());
        }
        bmp.extend_from_slice(&1u16.to_le_bytes());
        bmp.extend_from_slice(&24u16.to_le_bytes());
        for v in [0, size, 2835, 2835, 0, 0] {
            bmp.extend_from_slice(&v.to_le_bytes());
        }
        bmp.resize(bmp.len() + size as usize, 0x80);
        let src = base.join("pic.bmp");
        std::fs::write(&src, &bmp).unwrap();
        let dir = base.join("ost/backgrounds/uploads");
        let id = add_upload_in(&src, &dir).unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&dir.join(format!("{id}.jpeg"))), 0o600);
        assert_eq!(mode(&dir.join(format!("{id}_thumb.jpeg"))), 0o600);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn the_filters_app_lists_frames_and_styles() {
        let def = serde_json::json!({ "meetingExtensionDefinition": {
            "videoAppContentUrl": "https://res.cdn.office.net/midgard/1.latest/custom-filters/index.html",
            "filters": [
                { "id": "a0d54440-381e-4328-baf9-bf0323b4b39c", "name": "Styles_Sweet", "thumbnail": "https://x/s.png" },
                { "id": "f1adab11-0a32-46e1-ad15-347e699bb1bd", "name": "Frames_Crystal", "thumbnail": "https://x/c.png" },
                { "name": "broken" }
            ] } });
        let (url, list) = parse_filters(&def);
        assert!(url.ends_with("/custom-filters/index.html"));
        assert_eq!(list.len(), 2);
        assert_eq!(
            (list[0].category.as_str(), list[0].name.as_str()),
            ("Styles", "Sweet")
        );
        assert_eq!(
            (list[1].category.as_str(), list[1].name.as_str()),
            ("Frames", "Crystal")
        );
    }

    #[test]
    fn filter_frames_round_trip_through_the_wire_format() {
        let f = ost_vfx::filter::Frame {
            width: 4,
            height: 2,
            seq: 7,
            data: vec![1; 12],
        };
        let back = decode_frame(&encode_frame(&f)).unwrap();
        assert_eq!(
            (back.width, back.height, back.seq, back.data),
            (4, 2, 7, vec![1; 12])
        );
        assert!(decode_frame(&[0; 16]).is_none());
        // Sizes past 8K or empty ones aren't taken from the page.
        for (width, height) in [(65536u32, 65536u32), (2, 8193), (0, 2)] {
            let f = ost_vfx::filter::Frame {
                width,
                height,
                seq: 7,
                data: vec![1; 12],
            };
            assert!(
                decode_frame(&encode_frame(&f)).is_none(),
                "{width}x{height}"
            );
        }
    }

    /// A 16 x 16 picture as a PBM (1 bit a pixel, FFmpeg's monowhite: a
    /// bitstream format) or a PGM (8-bit grey) file.
    fn netpbm(dir: &std::path::Path, name: &str, one_bit: bool) -> std::path::PathBuf {
        let path = dir.join(name);
        let mut b = if one_bit {
            b"P4\n16 16\n".to_vec()
        } else {
            b"P5\n16 16\n255\n".to_vec()
        };
        b.extend(std::iter::repeat_n(0x5a, if one_bit { 32 } else { 256 }));
        std::fs::write(&path, b).unwrap();
        path
    }

    #[test]
    fn background_player_refuses_one_bit_pictures() {
        let dir = std::env::temp_dir().join(format!("ost-vfxplayer-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // 8-bit grey plays (covering the camera's frame)...
        let grey = netpbm(&dir, "grey.pgm", false);
        let mut p = Player::open(&grey).expect("a PGM opens");
        let pic = p.next().expect("an 8-bit picture is played");
        assert_eq!((pic.width, pic.height), (SEND_W, SEND_H));
        assert_eq!(pic.data.len(), (SEND_W * SEND_H * 3 / 2) as usize);
        drop(p);
        // ...a 1-bit one (eight pixels a byte) isn't: its crop would read
        // past the picture.
        let mono = netpbm(&dir, "mono.pbm", true);
        if let Some(mut p) = Player::open(&mono) {
            assert!(p.next().is_none(), "a 1-bit picture isn't played");
        }
        // No size to play into.
        let c = std::ffi::CString::new(grey.to_string_lossy().as_bytes()).unwrap();
        // SAFETY: a NUL-terminated path; a null result is checked.
        assert!(unsafe { ost_vfx_player_open(c.as_ptr(), 0, 0) }.is_null());
        // SAFETY: a null path is refused, not read; a null result is checked.
        assert!(unsafe { ost_vfx_player_open(std::ptr::null(), 640, 360) }.is_null());
        let _ = std::fs::remove_dir_all(&dir);
    }

    unsafe extern "C" {
        fn ost_vfx_player_plays_format(name: *const core::ffi::c_char) -> bool;
    }

    /// Packed formats with no whole number of bytes a pixel (UYYVYY411:
    /// four pixels in six bytes) aren't cropped (the crop would read past
    /// the row); planar 4:1:1 and packed 4:2:2 are.
    #[test]
    fn background_player_refuses_formats_it_cant_crop() {
        let plays = |name: &str| {
            let c = std::ffi::CString::new(name).unwrap();
            // SAFETY: a NUL-terminated name, only read.
            unsafe { ost_vfx_player_plays_format(c.as_ptr()) }
        };
        for ok in [
            "yuv420p", "yuvj420p", "nv12", "yuyv422", "uyvy422", "yuv411p", "yuv410p", "rgb24",
            "gray", "pal8",
        ] {
            assert!(plays(ok), "{ok}");
        }
        for refused in ["uyyvyy411", "monob", "monow", "vaapi", "no-such-format"] {
            assert!(!plays(refused), "{refused}");
        }
        // SAFETY: a null name is refused, not read.
        assert!(!unsafe { ost_vfx_player_plays_format(std::ptr::null()) });
    }

    /// A planar 4:1:1 video whose centred crop doesn't start on a whole
    /// chroma sample by itself: the crop is moved onto one, and every
    /// frame plays.
    #[test]
    fn background_player_crops_on_whole_chroma_samples() {
        let dir = std::env::temp_dir().join(format!("ost-vfxplayer-411-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bg.y4m");
        let (w, h) = (28usize, 10usize);
        let mut b = format!("YUV4MPEG2 W{w} H{h} F30:1 Ip A1:1 C411\n").into_bytes();
        for n in 0..3u8 {
            b.extend_from_slice(b"FRAME\n");
            b.extend(std::iter::repeat_n(0x40 + n, w * h));
            b.extend(std::iter::repeat_n(0x80, 2 * (w / 4) * h));
        }
        std::fs::write(&path, b).unwrap();
        let mut p = Player::open(&path).expect("a 4:1:1 Y4M opens");
        for _ in 0..3 {
            let pic = p.next().expect("a 4:1:1 frame is played");
            assert_eq!(pic.data.len(), (SEND_W * SEND_H * 3 / 2) as usize);
        }
        drop(p);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn colours_read_and_write_as_teams_hex() {
        assert_eq!(parse_hex("#00B294"), Some([0, 0xB2, 0x94]));
        assert_eq!(parse_hex("00B294"), None);
        assert_eq!(parse_hex("#aééb"), None);
        assert_eq!(parse_hex("#ééé"), None);
        assert_eq!(hex([0, 0xB2, 0x94]), "#00B294");
    }

    #[test]
    fn settings_name_the_background() {
        let m = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), serde_json::Value::String(v.to_string())))
                .collect::<serde_json::Map<_, _>>()
        };
        assert_eq!(choice(&m(&[])), Choice::None);
        assert_eq!(
            choice(&m(&[("videoBackground", "blur")])),
            Choice::Blur(Blur::Standard)
        );
        assert_eq!(
            choice(&m(&[
                ("videoBackground", "blur"),
                ("videoBlur", "portrait")
            ])),
            Choice::Blur(Blur::Portrait)
        );
        assert_eq!(
            choice(&m(&[("videoBackground", "Microsoft_x")])),
            Choice::Catalog("Microsoft_x".into())
        );
    }

    #[test]
    fn the_organization_enforces_as_teams_does() {
        let cat = |id: &str| Choice::Catalog(id.into());
        let blur = Choice::Blur(Blur::Standard);
        // A required image, whatever was chosen.
        let req = Enforcement {
            required: Some("tenant:b".into()),
            ..Default::default()
        };
        assert_eq!(enforce(Choice::None, &req), cat("tenant:b"));
        assert_eq!(enforce(cat("Microsoft_x"), &req), cat("tenant:b"));
        // Mandatory blur turns None into Blur, nothing else.
        let mb = Enforcement {
            mandatory_blur: true,
            ..Default::default()
        };
        assert_eq!(enforce(Choice::None, &mb), blur);
        assert_eq!(enforce(cat("Microsoft_x"), &mb), cat("Microsoft_x"));
        // An organization image it no longer offers: Blur; before they
        // load, the choice stands.
        let offered = Enforcement {
            offered: Some(vec!["tenant:a".into()]),
            ..Default::default()
        };
        assert_eq!(enforce(cat("tenant:gone"), &offered), blur);
        assert_eq!(enforce(cat("tenant:a"), &offered), cat("tenant:a"));
        assert_eq!(
            enforce(cat("tenant:gone"), &Enforcement::default()),
            cat("tenant:gone")
        );
        assert_eq!(enforce(Choice::None, &Enforcement::default()), Choice::None);
    }
}

#[cfg(test)]
#[path = "video_effects_ws_tests.rs"]
mod ws_tests;

#[cfg(test)]
#[path = "video_effects_more_tests.rs"]
mod more_tests;
