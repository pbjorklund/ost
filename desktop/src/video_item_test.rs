//! `--video-item-test=<dir>` and `--video-item-bench=<tiles>` (test
//! harness builds): synthetic frames for qml/VideoItemTest.qml's
//! VideoFrame items, and after the run, the checks of what it grabbed (or
//! the bench's numbers).
//!
//! The test feeds two streams: "vt-a" (200 x 100 RGBA, red | blue; then
//! 100 x 50 YUV colour bars; then cleared) and "vt-mask" (200 x 100 RGBA,
//! its left half transparent, its right half blue; then the same as YUV
//! with an alpha plane). The YUV frames are as decoded and camera frames
//! are kept; the GPU converts them on the RHI path, and their colours are
//! checked closely against the CPU's conversion. Each next step starts
//! once the QML has grabbed the last one, so nothing depends on timing.
//!
//! With --video-item-test-rtl the same checks run in the right-to-left
//! layout (Arabic, Hebrew, Persian): the tiles' places are mirrored with
//! the rest of the window, and each picture still reads as it does left
//! to right (as Teams shows video in those languages).
//!
//! The bench feeds `<tiles>` streams of moving test frames at 30 fps (as
//! YUV, or RGBA with --video-item-bench-format=rgba) and prints
//! VIDEOBENCH lines: the process's and each busy thread's CPU, how
//! many frames were drawn, and how long a frame took from being published
//! to being drawn (uploaded; the next vsync shows it).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use teams_cli::calling::frames;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const GREEN: [u8; 3] = [0, 255, 0];
const BAR: [u8; 3] = [0x1f, 0x1f, 0x1f];

pub enum Run {
    Test(PathBuf),
    Bench,
}

/// Start feeding frames if `args` ask for a run; which QML to load is
/// then qml/VideoItemTest.qml.
pub fn start(args: &[String]) -> Option<Run> {
    let value = |k: &str| {
        args.iter()
            .find_map(|a| a.strip_prefix(&format!("--{k}=")).map(str::to_string))
    };
    if let Some(dir) = value("video-item-test") {
        if args.iter().any(|a| a == "--video-item-test-rtl") {
            unsafe extern "C" {
                fn ost_rtl_layout_for_test();
            }
            RTL.store(true, Ordering::Relaxed);
            // SAFETY: plain Qt calls, on the GUI thread, after the
            // application exists and before the QML engine.
            unsafe { ost_rtl_layout_for_test() };
        }
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).ok()?;
        for e in std::fs::read_dir(&dir).ok()?.flatten() {
            if e.path().extension().is_some_and(|x| x == "png") {
                let _ = std::fs::remove_file(e.path());
            }
        }
        let watch = dir.clone();
        std::thread::spawn(move || feed_test(&watch));
        return Some(Run::Test(dir));
    }
    let tiles: usize = value("video-item-bench")?.parse().ok()?;
    let secs: u64 = value("video-item-bench-secs")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let (w, h) = value("video-item-bench-size")
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280u32, 720u32));
    // YUV planes, as decoded and camera frames are kept (the default), or
    // RGBA, as they were before.
    let rgba = value("video-item-bench-format").as_deref() == Some("rgba");
    println!("VIDEOBENCH format {}", if rgba { "rgba" } else { "yuv" });
    BENCH.store(true, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("ost-bench-feed".into())
        .spawn(move || feed_bench(tiles, w, h, secs, rgba))
        .ok()?;
    Some(Run::Bench)
}

/// A `w` x `h` frame, its left half `left` (alpha `left_alpha`), its right
/// half `right`.
fn halves(w: u32, h: u32, left: [u8; 3], left_alpha: u8, right: [u8; 3]) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..h {
        for x in 0..w {
            if x < w / 2 {
                v.extend_from_slice(&[left[0], left[1], left[2], left_alpha]);
            } else {
                v.extend_from_slice(&[right[0], right[1], right[2], 255]);
            }
        }
    }
    v
}

fn wait_for(dir: &Path, step: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if grabbed(dir, step).is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn grabbed(dir: &Path, step: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{step}-")) && n.ends_with(".png"))
        })
}

/// 100% colour bars (white, yellow, cyan, green, magenta, red, blue,
/// black) as BT.601 limited-range Y, U, V.
const BARS: [[u8; 3]; 8] = [
    [235, 128, 128],
    [210, 16, 146],
    [170, 166, 16],
    [145, 54, 34],
    [106, 202, 222],
    [81, 90, 240],
    [41, 240, 110],
    [16, 128, 128],
];
const BAR_NAMES: [&str; 8] = [
    "yuv, fitted: white bar",
    "yuv, fitted: yellow bar",
    "yuv, fitted: cyan bar",
    "yuv, fitted: green bar",
    "yuv, fitted: magenta bar",
    "yuv, fitted: red bar",
    "yuv, fitted: blue bar",
    "yuv, fitted: black bar",
];
/// Blue as Y, U, V (the CPU makes it 0, 0, 255).
const BLUE_YUV: [u8; 3] = BARS[6];

/// A `w` x `h` 4:2:0 picture, each pixel's Y, U, V from `at(x, y)` (the
/// chroma from each 2 x 2 block's top left), with an alpha plane from
/// `alpha` if given.
fn yuv_picture(
    w: u32,
    h: u32,
    at: impl Fn(u32, u32) -> [u8; 3],
    alpha: Option<&dyn Fn(u32, u32) -> u8>,
) -> frames::Yuv {
    let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
    let y: Vec<u8> = (0..w * h).map(|i| at(i % w, i / w)[0]).collect();
    let u: Vec<u8> = (0..cw * ch)
        .map(|i| at(i % cw * 2, i / cw * 2)[1])
        .collect();
    let v: Vec<u8> = (0..cw * ch)
        .map(|i| at(i % cw * 2, i / cw * 2)[2])
        .collect();
    let mut b = frames::YuvBuilder::new(w, h, alpha.is_some());
    b.copy_planes(&y, &u, &v, (w as usize, cw as usize, cw as usize));
    if let Some(alpha) = alpha {
        let (_, a, stride) = b.luma_alpha_mut();
        for yy in 0..h {
            for x in 0..w {
                a[yy as usize * stride + x as usize] = alpha(x, yy);
            }
        }
    }
    b.finish()
}

/// The bar a column of the 100 x 50 bars picture is in.
fn bar_at(x: u32) -> usize {
    (x * 8 / 100) as usize
}

/// What the CPU makes of a Y, U, V colour (as RGBA readers get it).
fn rgb_of(yuv: [u8; 3]) -> [u8; 3] {
    ost_vfx::yuv_to_rgb(yuv[0] as f32, yuv[1] as f32, yuv[2] as f32)
}

fn feed_test(dir: &Path) {
    frames::publish("vt-mask", 200, 100, halves(200, 100, RED, 0, BLUE));
    frames::publish("vt-a", 200, 100, halves(200, 100, RED, 255, BLUE));
    if !wait_for(dir, "1") {
        return;
    }
    // The same items, now fed YUV (as decoded and camera frames are).
    frames::publish_yuv(
        "vt-mask",
        200,
        100,
        yuv_picture(
            200,
            100,
            |x, _| if x < 100 { BARS[7] } else { BLUE_YUV },
            Some(&|x: u32, _: u32| -> u8 { if x < 100 { 0 } else { 255 } }),
        ),
    );
    frames::publish_yuv(
        "vt-a",
        100,
        50,
        yuv_picture(100, 50, |x, _| BARS[bar_at(x)], None),
    );
    if !wait_for(dir, "2") {
        return;
    }
    frames::clear("vt-a");
}

/// The test window's size.
const WINDOW: (f64, f64) = (330.0, 220.0);

/// The run is --video-item-test-rtl's.
static RTL: AtomicBool = AtomicBool::new(false);

/// Where a check's window x is in the right-to-left layout: the 100 px
/// tiles (columns at 0, 110 and 220) move to the mirrored columns, with
/// what they show unmirrored; anything between them is simply mirrored.
fn rtl_x(x: u32) -> u32 {
    let column = (x / 110).min(2) * 110;
    if x - column < 100 {
        (WINDOW.0 as u32 - column - 100) + (x - column)
    } else {
        WINDOW.0 as u32 - 1 - x
    }
}

/// A pixel check: at (x, y) of the test window, `want` (each channel
/// within 40).
struct Want(&'static str, u32, u32, [u8; 3]);

/// How far the YUV frames' colours may be from the CPU's conversion (the
/// GPU rounds where the CPU truncates).
const COLOUR_TOLERANCE: i32 = 6;

/// The YUV frames' checks (each within COLOUR_TOLERANCE), where bilinear
/// sampling only meets samples of one colour: every bar's middle in the
/// fitted tile (1:1), two bars in the filled one (scaled 2x), and both
/// halves of the frame with an alpha plane.
fn colour_wants(step: &str) -> Vec<Want> {
    let mut v = Vec::new();
    if step == "2" {
        for (k, name) in BAR_NAMES.iter().enumerate() {
            // The fitted tile (x 110) shows the 100 x 50 bars 1:1 from y 25.
            let x = (25 * k as u32 + 12) / 2;
            v.push(Want(name, 110 + x, 50, rgb_of(BARS[bar_at(x)])));
        }
        // The filled tile shows its middle half, twice the size: window x
        // is frame x * 2 - 50.
        v.push(Want(
            "yuv, new frame without a timer: cyan",
            12,
            50,
            rgb_of(BARS[2]),
        ));
        v.push(Want(
            "yuv, new frame without a timer: red",
            87,
            50,
            rgb_of(BARS[5]),
        ));
    }
    if step != "1" {
        v.push(Want("yuv with alpha: clear half", 245, 160, GREEN));
        v.push(Want(
            "yuv with alpha: opaque half",
            295,
            160,
            rgb_of(BLUE_YUV),
        ));
    }
    v
}

/// What each grab must show; the rounded corner only with a GPU (RHI)
/// renderer (the software one draws square corners).
fn wants(step: &str, rhi: bool) -> Vec<Want> {
    match step {
        "1" => vec![
            Want("fill: cropped left", 25, 50, RED),
            Want("fill: cropped right", 75, 50, BLUE),
            Want("between tiles", 105, 50, GREEN),
            Want("fit: bar above", 135, 10, BAR),
            Want("fit: left", 135, 50, RED),
            Want("fit: right", 185, 50, BLUE),
            Want("fit: bar below", 185, 90, BAR),
            Want("mirrored: left", 245, 50, BLUE),
            Want("mirrored: right", 295, 50, RED),
            Want("rounded: inside", 25, 160, RED),
            Want("rounded: corner", 1, 111, if rhi { GREEN } else { RED }),
            Want("fit without bars: above", 135, 120, GREEN),
            Want("fit without bars: picture", 135, 160, RED),
            Want("alpha: transparent half", 245, 160, GREEN),
            Want("alpha: opaque half", 295, 160, BLUE),
        ],
        // (The YUV frames: colour_wants.)
        "2" => vec![Want("fit: bar above the new frame", 135, 10, BAR)],
        _ => vec![
            Want("cleared: nothing drawn", 25, 50, GREEN),
            Want("cleared: nothing drawn (fit)", 135, 50, GREEN),
            Want("other stream still drawn", 295, 160, BLUE),
        ],
    }
}

/// Check the grabs; the process's exit status (0: all passed).
fn check(dir: &Path) -> i32 {
    let mut failed = 0;
    for step in ["1", "2", "3"] {
        let Some(path) = grabbed(dir, step) else {
            println!("VIDEOTEST FAIL step {step}: no grab");
            return 1;
        };
        let rhi = path.to_string_lossy().ends_with("-rhi.png");
        let Some((w, h, px)) = decode(&path) else {
            println!("VIDEOTEST FAIL step {step}: unreadable grab");
            return 1;
        };
        let (sx, sy) = (w as f64 / WINDOW.0, h as f64 / WINDOW.1);
        let checks = wants(step, rhi).into_iter().map(|w| (w, 40)).chain(
            colour_wants(step)
                .into_iter()
                .map(|w| (w, COLOUR_TOLERANCE)),
        );
        for (Want(what, x, y, want), tolerance) in checks {
            let x = if RTL.load(Ordering::Relaxed) {
                rtl_x(x)
            } else {
                x
            };
            let (px_x, px_y) = (
                ((x as f64 + 0.5) * sx) as usize,
                ((y as f64 + 0.5) * sy) as usize,
            );
            let i = (px_y * w as usize + px_x) * 4;
            let got = [px[i], px[i + 1], px[i + 2]];
            let ok = got
                .iter()
                .zip(want)
                .all(|(g, w)| (*g as i32 - w as i32).abs() <= tolerance);
            println!(
                "VIDEOTEST {} step {step} ({}{}) {what} at {x},{y}: got {got:?}, want {want:?}",
                if ok { "ok" } else { "FAIL" },
                if rhi { "rhi" } else { "software" },
                if RTL.load(Ordering::Relaxed) {
                    ", right to left"
                } else {
                    ""
                },
            );
            if !ok {
                failed += 1;
            }
        }
    }
    println!("VIDEOTEST {}", if failed == 0 { "PASS" } else { "FAIL" });
    i32::from(failed != 0)
}

/// An RGBA picture from a PNG (8-bit RGB or RGBA).
fn decode(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let px = match info.color_type {
        png::ColorType::Rgba => buf[..(w * h * 4) as usize].to_vec(),
        png::ColorType::Rgb => buf[..(w * h * 3) as usize]
            .chunks(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        _ => return None,
    };
    Some((w, h, px))
}

// OST_VIDEO_STAMP=1: glass-to-draw latency in a real call. The cameras
// show the wall clock (10 ms units, mod 65536) as 16 black/white blocks
// across the middle 60% of their top half, least significant bit on the
// left (an ffmpeg geq pattern fed into a v4l2loopback camera); each drawn
// frame's blocks are read back and compared with the clock now: camera,
// encoding, network, decoding and drawing (all but the last vsync).
// VIDEOSTAMP lines every 150 frames of a stream.

#[derive(Default)]
struct Stamps {
    ms: HashMap<String, Vec<f64>>,
}

fn stamp(key: &str, f: &frames::Frame) {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("OST_VIDEO_STAMP").is_some()) {
        return;
    }
    let (w, h) = (f.width, f.height);
    // Read from the luma itself when the frame is YUV (no conversion).
    let sent = match f.yuv().and_then(|y| y.planes(w, h)) {
        Some(p) => read_stamp(
            |x, y| {
                let v = *p.y.get(y * p.stride + x)? as u32;
                Some(v.saturating_sub(16) * 255 / 219)
            },
            w,
            h,
        ),
        None => {
            let rgba = f.rgba();
            read_stamp(|x, y| rgba_luma(&rgba, w, x, y), w, h)
        }
    };
    let Some(sent) = sent else {
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_millis() / 10) as u64 % 65536)
        .unwrap_or(0);
    let ms = ((now + 65536 - sent) % 65536) as f64 * 10.0;
    // Not a stamped picture (or one far behind): skipped.
    if ms > 5000.0 {
        return;
    }
    static S: OnceLock<Mutex<Stamps>> = OnceLock::new();
    let mut s = S
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let v = s.ms.entry(key.to_string()).or_default();
    v.push(ms);
    if v.len() >= 150 {
        let mut sorted = v.clone();
        sorted.sort_by(f64::total_cmp);
        let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
        eprintln!(
            "VIDEOSTAMP {key} {w}x{h} n {} mean {mean:.0} p50 {:.0} p95 {:.0} ms",
            sorted.len(),
            sorted[sorted.len() / 2],
            sorted[sorted.len() * 95 / 100]
        );
        v.clear();
    }
}

/// The luma (0-255) at (x, y) of a `w` wide RGBA picture.
fn rgba_luma(rgba: &[u8], w: u32, x: usize, y: usize) -> Option<u32> {
    let i = (y * w as usize + x) * 4;
    let p = rgba.get(i..i + 3)?;
    Some((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000)
}

/// The 16-bit stamp in a frame (`luma` at a point), if its blocks read
/// clearly.
fn read_stamp(luma: impl Fn(usize, usize) -> Option<u32>, w: u32, h: u32) -> Option<u64> {
    let (w, h) = (w as usize, h as usize);
    let y = h / 4;
    let mut v = 0u64;
    for bit in 0..16 {
        let x = (w as f64 * (0.2 + 0.6 * (bit as f64 + 0.5) / 16.0)) as usize;
        match luma(x, y)? {
            0..=70 => {}
            185.. => v |= 1 << bit,
            _ => return None,
        }
    }
    Some(v)
}

// The bench.

static BENCH: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Stats {
    /// When each (stream, frame) was published.
    sent: HashMap<(String, u64), Instant>,
    /// Published to drawn, per drawn frame.
    latency: Vec<Duration>,
    drawn: u64,
    published: u64,
    /// Per-thread CPU ticks at the start and end of the measured window.
    cpu_start: Option<(Instant, HashMap<String, u64>)>,
    cpu_end: Option<(Instant, HashMap<String, u64>)>,
}

fn stats() -> &'static Mutex<Stats> {
    static S: OnceLock<Mutex<Stats>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// VideoFrame drew (uploaded) frame `f` of `key`.
pub fn drawn(key: &str, f: &frames::Frame) {
    stamp(key, f);
    if !BENCH.load(Ordering::Relaxed) {
        return;
    }
    let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = s.sent.remove(&(key.to_string(), f.seq)) {
        s.latency.push(at.elapsed());
        s.drawn += 1;
    }
}

/// CPU ticks so far per thread name (threads of one name summed).
fn thread_ticks() -> HashMap<String, u64> {
    let mut out: HashMap<String, u64> = HashMap::new();
    for e in std::fs::read_dir("/proc/self/task")
        .into_iter()
        .flatten()
        .flatten()
    {
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else {
            continue;
        };
        let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
            continue;
        };
        let name = stat[open + 1..close].to_string();
        let fields: Vec<&str> = stat[close + 2..].split(' ').collect();
        // utime and stime: the stat file's 14th and 15th fields.
        let ticks = fields
            .get(11)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            + fields
                .get(12)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
        *out.entry(name).or_default() += ticks;
    }
    out
}

fn feed_bench(tiles: usize, w: u32, h: u32, secs: u64, rgba: bool) {
    // The clock starts with the window's (its QML quits `secs` on), so
    // making the pictures comes out of the warm-up.
    let start = Instant::now();
    // A few frames of a moving bar over a gradient, reused in turn.
    let colour = |k: u32, x: u32, y: u32| -> [u8; 3] {
        if (x * 6 / w.max(1)) == k {
            [255, 255, 255]
        } else {
            [(x * 255 / w.max(1)) as u8, (y * 255 / h.max(1)) as u8, 128]
        }
    };
    let pictures: Vec<Vec<u8>> = (0..6)
        .map(|k| {
            if rgba {
                let mut v = Vec::with_capacity((w * h * 4) as usize);
                for y in 0..h {
                    for x in 0..w {
                        let [r, g, b] = colour(k, x, y);
                        v.extend_from_slice(&[r, g, b, 255]);
                    }
                }
                v
            } else {
                // The same picture as 4:2:0 (BT.601 limited), packed as
                // calling::frames keeps decoded ones.
                let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
                let yuv = |x: u32, y: u32| {
                    let [r, g, b] = colour(k, x, y).map(f32::from);
                    [
                        0.257 * r + 0.504 * g + 0.098 * b + 16.0,
                        -0.148 * r - 0.291 * g + 0.439 * b + 128.0,
                        0.439 * r - 0.368 * g - 0.071 * b + 128.0,
                    ]
                    .map(|c| c.round() as u8)
                };
                let mut b = frames::YuvBuilder::new(w, h, false);
                let luma: Vec<u8> = (0..w * h).map(|i| yuv(i % w, i / w)[0]).collect();
                let (mut u, mut v) = (Vec::new(), Vec::new());
                for i in 0..cw * ch {
                    let c = yuv(i % cw * 2, i / cw * 2);
                    u.push(c[1]);
                    v.push(c[2]);
                }
                b.copy_planes(&luma, &u, &v, (w as usize, cw as usize, cw as usize));
                b.finish().data.to_vec()
            }
        })
        .collect();
    let stride = frames::Yuv::stride_for(w as usize);
    let keys: Vec<String> = (0..tiles).map(|i| format!("vb-{i}")).collect();
    let warmup = Duration::from_secs(3);
    let end = Duration::from_secs(secs.saturating_sub(1).max(4));
    let period = Duration::from_micros(33_333);
    // (From the next frame due once the pictures are made: no burst.)
    let mut n = (start.elapsed().as_micros() / period.as_micros()) as u64 + 1;
    loop {
        let due = start + period * n as u32;
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let now = start.elapsed();
        if now >= end {
            let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
            s.cpu_end = Some((Instant::now(), thread_ticks()));
            return;
        }
        let measuring = now >= warmup;
        if measuring && stats().lock().is_ok_and(|s| s.cpu_start.is_none()) {
            let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
            s.cpu_start = Some((Instant::now(), thread_ticks()));
        }
        for key in &keys {
            let picture = pictures[(n as usize) % pictures.len()].clone();
            if rgba {
                frames::publish(key, w, h, picture);
            } else {
                let yuv = frames::Yuv {
                    stride,
                    alpha: false,
                    data: std::sync::Arc::new(picture),
                };
                frames::publish_yuv(key, w, h, yuv);
            }
            if measuring && let Some(f) = frames::latest(key) {
                let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
                s.sent.insert((key.clone(), f.seq), Instant::now());
                s.published += 1;
            }
        }
        n += 1;
    }
}

fn report_bench() -> i32 {
    let s = stats().lock().unwrap_or_else(|e| e.into_inner());
    let (Some((t0, c0)), Some((t1, c1))) = (&s.cpu_start, &s.cpu_end) else {
        println!("VIDEOBENCH FAIL: the run ended before it was measured");
        return 1;
    };
    let secs = t1.duration_since(*t0).as_secs_f64();
    // Linux's USER_HZ (clock ticks a second) is 100.
    let pct = |ticks: u64| ticks as f64 / 100.0 / secs * 100.0;
    let mut threads: Vec<(String, u64)> = c1
        .iter()
        .map(|(k, v)| (k.clone(), v.saturating_sub(*c0.get(k).unwrap_or(&0))))
        .collect();
    threads.sort_by_key(|(_, t)| std::cmp::Reverse(*t));
    let total: u64 = threads.iter().map(|(_, t)| t).sum();
    let feed: u64 = threads
        .iter()
        .filter(|(n, _)| n.starts_with("ost-bench-feed"))
        .map(|(_, t)| t)
        .sum();
    println!(
        "VIDEOBENCH cpu total {:.1}% without the feed {:.1}% over {secs:.1}s",
        pct(total),
        pct(total - feed)
    );
    for (name, t) in threads.iter().take(8).filter(|(_, t)| *t > 0) {
        println!("VIDEOBENCH thread {name:?} {:.1}%", pct(*t));
    }
    let mut lat: Vec<f64> = s.latency.iter().map(|d| d.as_secs_f64() * 1000.0).collect();
    lat.sort_by(f64::total_cmp);
    let at = |q: f64| {
        lat.get(((lat.len() as f64 - 1.0) * q).round() as usize)
            .copied()
    };
    println!(
        "VIDEOBENCH frames published {} drawn {} ({:.1}/s)",
        s.published,
        s.drawn,
        s.drawn as f64 / secs
    );
    if let (Some(p50), Some(p95), Some(max)) = (at(0.5), at(0.95), lat.last().copied()) {
        let mean = lat.iter().sum::<f64>() / lat.len() as f64;
        println!(
            "VIDEOBENCH publish-to-draw ms mean {mean:.1} p50 {p50:.1} p95 {p95:.1} max {max:.1}"
        );
    }
    0
}

/// After the run: the test's checks or the bench's report; the exit
/// status.
pub fn finish(run: Run) -> i32 {
    match run {
        Run::Test(dir) => check(&dir),
        Run::Bench => report_bench(),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn rtl_checks_move_with_their_tiles() {
        // A tile's left edge stays its left edge, in the mirrored column.
        assert_eq!(rtl_x(0), 230);
        assert_eq!(rtl_x(25), 255);
        assert_eq!(rtl_x(135), 145);
        assert_eq!(rtl_x(245), 35);
        assert_eq!(rtl_x(295), 85);
        // Between tiles: mirrored.
        assert_eq!(rtl_x(105), 224);
    }

    #[test]
    fn halves_are_split_down_the_middle() {
        let v = halves(4, 1, RED, 0, BLUE);
        assert_eq!(&v[..4], &[255, 0, 0, 0]);
        assert_eq!(&v[4..8], &[255, 0, 0, 0]);
        assert_eq!(&v[8..12], &[0, 0, 255, 255]);
        assert_eq!(v.len(), 16);
    }

    #[test]
    fn stamps_read_back() {
        let (w, h) = (640u32, 360u32);
        let value = 0b1010_0000_1100_0101u64;
        let mut px = vec![128u8; (w * h * 4) as usize];
        for y in 0..h as usize / 2 {
            for x in (w as usize / 5)..(w as usize * 4 / 5) {
                let bit = ((x - w as usize / 5) * 16) / (w as usize * 3 / 5);
                let on = value >> bit & 1 == 1;
                let i = (y * w as usize + x) * 4;
                px[i..i + 3].fill(if on { 255 } else { 0 });
            }
        }
        assert_eq!(
            read_stamp(|x, y| rgba_luma(&px, w, x, y), w, h),
            Some(value)
        );
        // Grey (no pattern): no stamp.
        let grey = vec![128; (w * h * 4) as usize];
        assert_eq!(read_stamp(|x, y| rgba_luma(&grey, w, x, y), w, h), None);
    }

    #[test]
    fn rounded_corner_is_checked_only_with_a_gpu() {
        let corner = |rhi| {
            wants("1", rhi)
                .into_iter()
                .find(|w| w.0 == "rounded: corner")
                .map(|w| w.3)
        };
        assert_eq!(corner(true), Some(GREEN));
        assert_eq!(corner(false), Some(RED));
    }
}
