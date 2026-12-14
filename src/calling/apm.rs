//! WebRTC's audio processing on the call's audio (as Teams' media stack
//! does its own): acoustic echo cancellation, noise suppression and
//! automatic gain control on the microphone, with what is played as the
//! echo canceller's reference. 48 kHz mono, 10 ms frames, through the
//! distribution's webrtc-audio-processing-1 (src/calling/native/apm.cpp).

use std::sync::{Arc, Mutex};

#[repr(C)]
struct RawApm {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn ost_apm_new(sample_rate: i32) -> *mut RawApm;
    fn ost_apm_set(a: *mut RawApm, echo: bool, noise: bool, noise_level: i32, gain: bool);
    fn ost_apm_render(a: *mut RawApm, frame: *mut i16, len: usize) -> i32;
    fn ost_apm_capture(a: *mut RawApm, frame: *mut i16, len: usize, delay_ms: i32) -> i32;
    fn ost_apm_free(a: *mut RawApm);
}

/// Samples in one 10 ms frame at 48 kHz.
pub const CHUNK: usize = 480;

/// The rate the C++ side is configured with (ost_apm_new); its frames are
/// RATE / 100 mono samples, which every buffer handed over must hold.
const RATE: i32 = 48_000;
const _: () = assert!(CHUNK == RATE as usize / 100);

/// Noise suppression strength (Teams' Auto / High / Low; Off disables it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseLevel {
    Off,
    Low,
    High,
}

/// One audio processor for a call.
pub struct Processor {
    raw: *mut RawApm,
}

// SAFETY: the module is plain heap state with no tie to the thread that
// made it (no thread-locals, no event loop), so it may move between
// threads; every call takes `&mut self`, so only one thread uses it at a
// time (calls share it through the Mutex in [`Shared`]). Not Sync.
unsafe impl Send for Processor {}

impl Processor {
    pub fn new() -> Option<Self> {
        // SAFETY: takes an integer; returns an owned module or null (on
        // failure, and on out of memory: apm.cpp lets no exception out).
        let raw = unsafe { ost_apm_new(RATE) };
        (!raw.is_null()).then_some(Processor { raw })
    }

    pub fn configure(&mut self, echo: bool, noise: NoiseLevel, gain: bool) {
        let (on, level) = match noise {
            NoiseLevel::Off => (false, 2),
            NoiseLevel::Low => (true, 1),
            NoiseLevel::High => (true, 2),
        };
        // SAFETY: `raw` is non-null (checked in new) and live until Drop;
        // `&mut self` keeps every other call out meanwhile.
        unsafe { ost_apm_set(self.raw, echo, on, level, gain) }
    }

    /// What is about to be played (any length; whole 10 ms chunks are
    /// fed, the rest is dropped from the reference).
    pub fn render(&mut self, frame: &mut [i16]) {
        for chunk in frame.as_chunks_mut::<CHUNK>().0 {
            // SAFETY: `raw` as in configure; `chunk` is CHUNK = RATE / 100
            // live samples, the frame size apm.cpp reads and writes in place
            // (it refuses any other `len`).
            unsafe { ost_apm_render(self.raw, chunk.as_mut_ptr(), chunk.len()) };
        }
    }

    /// The microphone's samples, processed in place, given roughly how
    /// long played audio takes to come back into the microphone.
    pub fn capture(&mut self, frame: &mut [i16], delay_ms: i32) {
        for chunk in frame.as_chunks_mut::<CHUNK>().0 {
            // SAFETY: as in render.
            unsafe { ost_apm_capture(self.raw, chunk.as_mut_ptr(), chunk.len(), delay_ms) };
        }
    }
}

impl Drop for Processor {
    fn drop(&mut self) {
        // SAFETY: `raw` is the module new() returned, freed only here (Drop
        // runs once) and not used after.
        unsafe { ost_apm_free(self.raw) }
    }
}

/// The processor the running call's audio goes through.
pub type Shared = Arc<Mutex<Processor>>;

/// The user's choices (Teams' noise suppression setting).
static NOISE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(2);

pub fn noise_level() -> NoiseLevel {
    match NOISE.load(std::sync::atomic::Ordering::Relaxed) {
        0 => NoiseLevel::Off,
        1 => NoiseLevel::Low,
        _ => NoiseLevel::High,
    }
}

pub fn set_noise_level(level: NoiseLevel) {
    NOISE.store(
        match level {
            NoiseLevel::Off => 0,
            NoiseLevel::Low => 1,
            NoiseLevel::High => 2,
        },
        std::sync::atomic::Ordering::Relaxed,
    );
    reconfigure();
}

/// Teams' High fidelity music mode: gain control off, echo cancellation
/// only if chosen ("Enable echo cancellation"), and the encoder at music
/// quality (see `audio_codec`).
static MUSIC: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static MUSIC_ECHO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn music_mode() -> bool {
    MUSIC.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn set_music_mode(on: bool, echo_cancellation: bool) {
    MUSIC.store(on, std::sync::atomic::Ordering::Relaxed);
    MUSIC_ECHO.store(echo_cancellation, std::sync::atomic::Ordering::Relaxed);
    reconfigure();
}

static AUTO_GAIN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Teams' "Automatically adjust mic sensitivity" (automatic gain control,
/// on unless turned off).
pub fn set_auto_gain(on: bool) {
    AUTO_GAIN.store(on, std::sync::atomic::Ordering::Relaxed);
    reconfigure();
}

pub fn auto_gain() -> bool {
    AUTO_GAIN.load(std::sync::atomic::Ordering::Relaxed)
}

/// Teams' Teletypewriter (TTY) mode (Settings ▸ Accessibility): the
/// desktop media stack's `enableTtySupport`, which sets the audio channel's
/// TTY mode (RtmMediaManager → RTMPLTFM `EnableTty`, the audio engine's
/// `AudioEngineSetSettingTTyMode`). A TTY device's Baudot tones (45.45 baud
/// FSK at 1400/1800 Hz) are not speech: echo cancellation, noise
/// suppression and gain control would cut, attenuate or pump them, so in
/// TTY mode the microphone goes out unprocessed, and the encoder keeps
/// tones whole (see `audio_codec`). Like Teams ("Changes will be applied
/// for your next call") a call takes the setting as it starts.
static TTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_tty_mode(on: bool) {
    TTY.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn tty_mode() -> bool {
    TTY.load(std::sync::atomic::Ordering::Relaxed)
}

/// The TTY mode the running call started with.
static CALL_TTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the running call (or the next, between calls) is in TTY mode.
pub fn call_tty_mode() -> bool {
    CALL_TTY.load(std::sync::atomic::Ordering::Relaxed)
}

/// The processing the settings call for: (echo, noise, gain).
fn wanted() -> (bool, NoiseLevel, bool) {
    if call_tty_mode() {
        // A TTY device's tones pass through untouched.
        (false, NoiseLevel::Off, false)
    } else if music_mode() {
        // Noise suppression stays the user's switch (Teams turns it off
        // when music mode starts, and lets you turn it back on).
        (
            MUSIC_ECHO.load(std::sync::atomic::Ordering::Relaxed),
            noise_level(),
            false,
        )
    } else {
        (true, noise_level(), auto_gain())
    }
}

fn reconfigure() {
    if let Some(p) = current() {
        let (echo, noise, gain) = wanted();
        p.lock()
            .unwrap_or_else(|e| e.into_inner())
            .configure(echo, noise, gain);
    }
}

fn slot() -> &'static Mutex<Option<Shared>> {
    static S: Mutex<Option<Shared>> = Mutex::new(None);
    &S
}

/// The running call's processor.
pub fn current() -> Option<Shared> {
    slot().lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Start processing for a call (dropping the returned handle's last copy
/// and calling [`stop`] ends it).
pub fn start() -> Option<Shared> {
    // The call takes TTY mode as it is now (Teams applies a change to the
    // next call).
    CALL_TTY.store(tty_mode(), std::sync::atomic::Ordering::Relaxed);
    if call_tty_mode() {
        tracing::info!("TTY mode: the microphone goes out unprocessed");
        stop();
        return None;
    }
    // OST_APM=off: no processing (diagnostics).
    if std::env::var("OST_APM").is_ok_and(|v| v == "off") {
        return None;
    }
    let mut p = Processor::new()?;
    let (echo, noise, gain) = wanted();
    p.configure(echo, noise, gain);
    let shared = Arc::new(Mutex::new(p));
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = Some(shared.clone());
    Some(shared)
}

pub fn stop() {
    *slot().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// apm.cpp reads and writes exactly one configured frame, and refuses
    /// a buffer of any other length instead of running past it.
    #[test]
    fn a_frame_of_another_length_is_refused() {
        let p = Processor::new().expect("apm");
        let mut frame = vec![0i16; CHUNK + 1];
        for len in [0, CHUNK - 1, CHUNK + 1] {
            // SAFETY: `p.raw` is live; `frame` holds CHUNK + 1 samples, at
            // least `len`.
            let (r, c) = unsafe {
                (
                    ost_apm_render(p.raw, frame.as_mut_ptr(), len),
                    ost_apm_capture(p.raw, frame.as_mut_ptr(), len, 0),
                )
            };
            assert_eq!((r, c), (-1, -1), "{len}");
        }
        // SAFETY: as above, one whole frame.
        let r = unsafe { ost_apm_render(p.raw, frame.as_mut_ptr(), CHUNK) };
        assert_eq!(r, 0);
        // SAFETY: a null module is refused, not dereferenced.
        let r = unsafe { ost_apm_render(std::ptr::null_mut(), frame.as_mut_ptr(), CHUNK) };
        assert_eq!(r, -1);
    }

    /// A tone played and picked up again is cancelled from the microphone
    /// once the echo canceller has converged.
    #[test]
    fn cancels_a_played_echo() {
        let mut p = Processor::new().expect("apm");
        p.configure(true, NoiseLevel::Off, false);
        let tone = |i: usize| {
            ((i as f32 * 2.0 * std::f32::consts::PI * 700.0 / 48000.0).sin() * 6000.0) as i16
        };
        let mut before = 0.0;
        let mut after = 0.0;
        for n in 0..600 {
            let mut far: Vec<i16> = (0..CHUNK).map(|i| tone(n * CHUNK + i)).collect();
            p.render(&mut far);
            // The microphone hears it 20 ms later at half level.
            let mut near: Vec<i16> = (0..CHUNK)
                .map(|i| tone((n * CHUNK + i).saturating_sub(960)) / 2)
                .collect();
            let rms = |f: &[i16]| {
                (f.iter().map(|&s| (s as f64).powi(2)).sum::<f64>() / f.len() as f64).sqrt()
            };
            let input = rms(&near);
            p.capture(&mut near, 20);
            if n == 10 {
                before = input;
            }
            if n >= 550 {
                after += rms(&near) / 50.0;
            }
        }
        assert!(after < before / 4.0, "echo {after} of {before}");
    }

    /// The noise suppression and gain settings shape what a call's
    /// processor does, also while it runs. (Settings are process-wide:
    /// they go back to their defaults at the end; music and TTY mode are
    /// left alone, as the Opus tests depend on them.)
    #[test]
    fn noise_and_gain_settings_shape_the_processing() {
        set_noise_level(NoiseLevel::Low);
        assert_eq!(noise_level(), NoiseLevel::Low);
        assert_eq!(wanted().1, NoiseLevel::Low);
        set_auto_gain(false);
        assert!(!auto_gain());
        set_auto_gain(true);
        assert!(auto_gain());
        // A call's processor follows a change made while it runs.
        assert!(start().is_some());
        set_noise_level(NoiseLevel::Off);
        assert_eq!(noise_level(), NoiseLevel::Off);
        stop();
        set_noise_level(NoiseLevel::High);
        assert_eq!(noise_level(), NoiseLevel::High);
    }
}
