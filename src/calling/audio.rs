//! Audio capture and playback using cpal.
//!
//! Opens the chosen (else default) input/output devices at 8000 Hz mono
//! i16 (PCMU native rate).
//! If the device doesn't support 8000 Hz, captures/plays at the device's native
//! rate and resamples with simple linear interpolation.
//!
//! Gated behind `#[cfg(feature = "audio")]` — when the feature is off, the
//! public types are not compiled and media.rs falls back to silence mode.

use std::sync::mpsc;
use std::thread;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, SampleFormat, StreamConfig};

/// Devices chosen in the app's settings (by name); `None` = the system's
/// default. Calls opened afterwards use them.
static PREFERRED: std::sync::RwLock<(Option<String>, Option<String>)> =
    std::sync::RwLock::new((None, None));

/// A device's human-readable name (what the settings store and show).
fn device_name(d: &cpal::Device) -> Option<String> {
    use cpal::traits::DeviceTrait;
    d.description().ok().map(|x| x.name().to_string())
}

/// Bumped whenever the chosen devices change: running calls move their
/// capture and playback to the new devices (Teams' in-call device picker).
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// The call's speaker volume, 0-100 (Teams' in-call volume slider, which
/// starts at 50): 50 plays the call as it comes, below is quieter, above
/// louder (up to twice, held within range).
static SPEAKER_VOLUME: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(50);
/// The microphone's current level, 0-100 (peak of the last frame), for
/// Teams' in-call mic meter.
static MIC_LEVEL: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// Use these devices (by the names `list_devices` reports) for calls;
/// `None` (or a name no longer present) means the system default. Calls
/// in progress switch to them.
pub fn set_preferred_devices(input: Option<String>, output: Option<String>) {
    let changed = {
        let mut p = PREFERRED.write().unwrap();
        let changed = p.0 != input || p.1 != output;
        *p = (input, output);
        changed
    };
    if changed {
        GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The devices chosen for calls: (microphone, speaker); `None` = default.
pub fn preferred_devices() -> (Option<String>, Option<String>) {
    PREFERRED.read().unwrap().clone()
}

/// A sample at the speaker volume (0-100; 50 leaves it as it is).
fn playout_scale(sample: i32, volume: i32) -> i16 {
    (sample * volume / 50).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

/// Set the call's playback volume (0-100).
pub fn set_speaker_volume(volume: u32) {
    SPEAKER_VOLUME.store(volume.min(100), std::sync::atomic::Ordering::Relaxed);
}

pub fn speaker_volume() -> u32 {
    SPEAKER_VOLUME.load(std::sync::atomic::Ordering::Relaxed)
}

/// The microphone's level (0-100) while a call captures it.
/// The loudest sample played lately, 0–100 (call audio reaching the
/// speaker).
static SPEAKER_PEAK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The loudest microphone sample sent (after processing) lately, 0–100.
static MIC_OUT_PEAK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The loudest processed microphone sample since the last call, 0–100.
pub fn take_mic_out_peak() -> u32 {
    MIC_OUT_PEAK.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// The loudest sample played since the last call, 0–100.
pub fn take_speaker_peak() -> u32 {
    SPEAKER_PEAK.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// Whether the microphone gave any sound (a sample other than zero)
/// since the last call: a device that captures only digital silence
/// while unmuted "didn't work" in Teams' test call report.
static MIC_SIGNAL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn take_mic_signal() -> bool {
    MIC_SIGNAL.swap(false, std::sync::atomic::Ordering::Relaxed)
}

pub fn mic_level() -> u32 {
    MIC_LEVEL.load(std::sync::atomic::Ordering::Relaxed)
}

/// The processed microphone's peaks over its last five frames (100 ms),
/// each 0..=32768, and where the next one goes.
static MIC_RECENT: [std::sync::atomic::AtomicU32; 5] =
    [const { std::sync::atomic::AtomicU32::new(0) }; 5];
static MIC_RECENT_AT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The microphone's level now, 0.0–1.0: the processed signal's peak over
/// the last 100 ms, as WebRTC reports a local source's `audioLevel`
/// (Teams samples it each second to tell you're speaking while muted).
pub fn mic_recent_level() -> f32 {
    let peak = MIC_RECENT
        .iter()
        .map(|p| p.load(std::sync::atomic::Ordering::Relaxed))
        .max()
        .unwrap_or(0);
    peak as f32 / 32768.0
}

fn note_mic_frame(peak: u32) {
    let at = MIC_RECENT_AT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % MIC_RECENT.len();
    MIC_RECENT[at].store(peak, std::sync::atomic::Ordering::Relaxed);
}

/// Wait while the stream should run: returns `true` to rebuild it on newly
/// chosen devices, `false` when the owner dropped it.
/// How long a call waits for its microphone or speaker to open. A
/// Bluetooth headset switching to its call profile, or a PipeWire device
/// linking, can take most of a second.
const OPEN_WAIT: std::time::Duration = std::time::Duration::from_secs(3);

/// Whether a device thread's first open succeeded, waiting for it no
/// longer than [`OPEN_WAIT`] (and no longer than the open takes: it used
/// to be a fixed 100 ms, which a slow open missed, starting the call
/// without that device).
fn opened_in_time(ready: &mpsc::Receiver<bool>) -> bool {
    ready.recv_timeout(OPEN_WAIT).unwrap_or(false)
}

fn park_until_switch(keep_rx: &mpsc::Receiver<()>, generation: u64) -> bool {
    loop {
        match keep_rx.recv_timeout(std::time::Duration::from_millis(100)) {
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if GENERATION.load(std::sync::atomic::Ordering::SeqCst) != generation {
                    return true;
                }
            }
            _ => return false,
        }
    }
}

/// The audio endpoints a person picks from, as Teams lists them: real
/// microphones (sources) or speakers (sinks), by name. With PipeWire, cpal
/// also reports its "follow the default" placeholders, other applications'
/// streams (factory `client-node`) and sinks again as inputs (their
/// monitors); none of those are devices.
fn endpoints(host: &cpal::Host, input: bool) -> Vec<Device> {
    let all = all_endpoints(host, input);
    if !input || !mics_restricted() {
        return all;
    }
    all.into_iter().filter(mic_permitted).collect()
}

/// The organization's policy names the microphones that may be used
/// (`allowedMicrophones`).
fn mics_restricted() -> bool {
    crate::policy::current().allowed_microphones.is_some()
}

/// Whether the organization's policy allows this microphone (by name).
fn mic_permitted(d: &Device) -> bool {
    device_name(d).is_some_and(|n| crate::policy::current().microphone_allowed(&n))
}

/// [`endpoints`] before the organization's policy picks among them.
fn all_endpoints(host: &cpal::Host, input: bool) -> Vec<Device> {
    use cpal::DeviceDirection;
    let devices: Vec<Device> = if input {
        host.input_devices()
            .map(|it| it.collect())
            .unwrap_or_default()
    } else {
        host.output_devices()
            .map(|it| it.collect())
            .unwrap_or_default()
    };
    if host.id() != cpal::HostId::PipeWire {
        return devices;
    }
    devices
        .into_iter()
        .filter(|d| {
            let Ok(desc) = d.description() else {
                return false;
            };
            let real = desc.driver().is_some_and(|f| f != "client-node");
            let right_way = if input {
                desc.direction() == DeviceDirection::Input
            } else {
                matches!(
                    desc.direction(),
                    DeviceDirection::Output | DeviceDirection::Duplex
                )
            };
            real && right_way
        })
        .collect()
}

/// The names of the audio devices: (microphones, speakers).
pub fn list_devices() -> (Vec<String>, Vec<String>) {
    let host = cpal::default_host();
    let names = |input| {
        endpoints(&host, input)
            .iter()
            .filter_map(device_name)
            .collect::<Vec<_>>()
    };
    (names(true), names(false))
}

/// The system's default devices' names: (microphone, speaker).
pub fn default_devices() -> (Option<String>, Option<String>) {
    let host = cpal::default_host();
    // PipeWire's defaults are placeholders in cpal; ask PipeWire which
    // endpoints they are.
    #[cfg(target_os = "linux")]
    if host.id() == cpal::HostId::PipeWire {
        return super::pw_defaults::default_endpoints();
    }
    (
        host.default_input_device().and_then(|d| device_name(&d)),
        host.default_output_device().and_then(|d| device_name(&d)),
    )
}

/// The preferred device of a kind if it is present, else the default.
fn pick_device(host: &cpal::Host, input: bool) -> Option<Device> {
    let wanted = {
        let p = PREFERRED.read().unwrap();
        if input { p.0.clone() } else { p.1.clone() }
    };
    if let Some(name) = wanted {
        if let Some(found) = find_named(host, input, &name) {
            return Some(found);
        }
        tracing::info!("Chosen audio device is gone; using the default");
    }
    if input && mics_restricted() {
        // The system's default when the policy allows it, else the first
        // microphone it allows.
        return default_devices()
            .0
            .and_then(|n| find_named(host, true, &n))
            .or_else(|| endpoints(host, true).into_iter().next());
    }
    if input {
        host.default_input_device()
    } else {
        host.default_output_device()
    }
}

/// The device of a kind with this name as `list_devices` reports it, else
/// one the list leaves out whose node name it is; never another. A name
/// given outside the settings (OST_MIC_DEVICE / OST_SPEAKER_DEVICE) may be
/// a virtual endpoint the list leaves out, such as PulseAudio's
/// remap-source (an Audio/Source node with no factory), named by its node
/// name (its description is shared with the loopback stream feeding it).
fn find_named(host: &cpal::Host, input: bool, name: &str) -> Option<Device> {
    let found = endpoints(host, input)
        .into_iter()
        .find(|d| device_name(d).as_deref() == Some(name));
    if found.is_some() {
        return found;
    }
    if input && mics_restricted() {
        return None;
    }
    let named = if input {
        host.input_devices()
    } else {
        host.output_devices()
    }
    .ok()
    .and_then(|mut it| {
        use cpal::traits::DeviceTrait;
        it.find(|d| d.id().is_ok_and(|id| id.id() == name))
    });
    if named.is_some() {
        tracing::info!("Using an unlisted audio device chosen by name");
    }
    named
}

/// The microphones a person picks from, as `list_devices` lists them:
/// (unique device id, name). Names can repeat (two of the same headset);
/// the id tells them apart.
pub fn list_input_endpoints() -> Vec<(String, String)> {
    let host = cpal::default_host();
    endpoints(&host, true)
        .iter()
        .filter_map(|d| Some((d.id().ok()?.id().to_string(), device_name(d)?)))
        .collect()
}

/// The microphone a recording may open: one device by its unique id (as
/// `list_input_endpoints` gives it), one by name (the settings' and
/// OST_MIC_DEVICE's way), or the system's default when nothing names one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicChoice {
    Device(String),
    Named(String),
    SystemDefault,
}

/// A microphone opened for a recording (a video clip): only the device
/// asked for, never a stand-in. Its mono 16-bit samples, at the rate it was
/// opened at, go to the sink given to `open` on the audio thread. Dropping
/// it closes the device.
pub struct ChosenMicCapture {
    _keep_alive: mpsc::Sender<()>,
    id: String,
}

impl ChosenMicCapture {
    /// Open `choice` (nothing else: a missing device gives `None`) at
    /// `rate` Hz mono.
    pub fn open(
        choice: &MicChoice,
        rate: u32,
        sink: impl FnMut(&[i16]) + Send + 'static,
    ) -> Option<Self> {
        let (keep_tx, keep_rx) = mpsc::channel::<()>();
        let (opened_tx, opened_rx) = mpsc::channel::<Option<String>>();
        let choice = choice.clone();
        thread::spawn(move || {
            let Some((stream, id)) = open_chosen_input(&choice, rate, sink) else {
                let _ = opened_tx.send(None);
                return;
            };
            let _ = opened_tx.send(Some(id));
            // Until the owner drops it.
            let _ = keep_rx.recv();
            drop(stream);
        });
        // (A device that takes longer is given up: dropping `keep_tx`
        // closes it as soon as it opens.)
        let id = opened_rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .ok()
            .flatten()?;
        Some(Self {
            _keep_alive: keep_tx,
            id,
        })
    }

    /// The opened device's unique id (as `list_input_endpoints` gives it).
    pub fn id(&self) -> &str {
        &self.id
    }
}

fn open_chosen_input(
    choice: &MicChoice,
    rate: u32,
    mut sink: impl FnMut(&[i16]) + Send + 'static,
) -> Option<(cpal::Stream, String)> {
    let host = cpal::default_host();
    let device = match choice {
        MicChoice::Device(id) => host
            .input_devices()
            .ok()
            .and_then(|mut it| it.find(|d| d.id().is_ok_and(|d| d.id() == id.as_str()))),
        MicChoice::Named(name) => find_named(&host, true, name),
        // Under the organization's microphone list, the default as the
        // endpoint it is (PipeWire's default is a placeholder), so its own
        // name is checked; never another one.
        MicChoice::SystemDefault if mics_restricted() => default_devices()
            .0
            .and_then(|n| find_named(&host, true, &n)),
        MicChoice::SystemDefault => host.default_input_device(),
    };
    let device = device.filter(|d| !mics_restricted() || mic_permitted(d));
    let Some(device) = device else {
        tracing::info!(?choice, "Recording microphone not found; not opened");
        return None;
    };
    let id = device.id().map(|d| d.id().to_string()).unwrap_or_default();
    let (config, format, device_rate) = pick_capture_config(&device, rate)?;
    let channels = usize::from(config.channels.max(1));
    // Mono 16-bit at `rate`, whatever the device gives.
    // (Resampled as one stream, so callbacks join without losing time.)
    let mut resampler = (device_rate != rate).then(|| StreamResampler::new(device_rate, rate));
    let deliver = move |mono: Vec<i16>| match resampler.as_mut() {
        Some(r) => sink(&r.process(&mono)),
        None => sink(&mono),
    };
    let built = match format {
        SampleFormat::I16 => build_mono_capture::<i16>(&device, config, channels, deliver),
        SampleFormat::F32 => build_mono_capture::<f32>(&device, config, channels, deliver),
        SampleFormat::I32 => build_mono_capture::<i32>(&device, config, channels, deliver),
        SampleFormat::U16 => build_mono_capture::<u16>(&device, config, channels, deliver),
        SampleFormat::F64 => build_mono_capture::<f64>(&device, config, channels, deliver),
        SampleFormat::I8 => build_mono_capture::<i8>(&device, config, channels, deliver),
        SampleFormat::U8 => build_mono_capture::<u8>(&device, config, channels, deliver),
        other => {
            tracing::warn!(
                ?other,
                "Recording microphone's sample format isn't supported"
            );
            return None;
        }
    };
    let stream = built
        .map_err(|e| tracing::warn!("Recording microphone didn't open: {}", e))
        .ok()?;
    stream
        .play()
        .map_err(|e| tracing::warn!("Recording microphone didn't start: {}", e))
        .ok()?;
    tracing::info!(device_rate, rate, "Recording microphone open");
    Some((stream, id))
}

/// A capture configuration the device supports, in the sample format it
/// offers (16-bit preferred, then float, then any): (config, format, rate),
/// at `rate` where it can.
fn pick_capture_config(device: &Device, rate: u32) -> Option<(StreamConfig, SampleFormat, u32)> {
    let configs: Vec<cpal::SupportedStreamConfigRange> =
        device.supported_input_configs().ok()?.collect();
    let rank = |f: SampleFormat| match f {
        SampleFormat::I16 => 0,
        SampleFormat::F32 => 1,
        SampleFormat::I32 => 2,
        _ => 3,
    };
    let cfg = configs
        .iter()
        .min_by_key(|c| (rank(c.sample_format()), c.channels() != 1))?;
    let at = if cfg.min_sample_rate() <= rate && cfg.max_sample_rate() >= rate {
        rate
    } else if cfg.min_sample_rate() <= 48_000 && cfg.max_sample_rate() >= 48_000 {
        48_000
    } else {
        cfg.max_sample_rate()
    };
    let sc: StreamConfig = (*cfg).with_sample_rate(at).into();
    Some((sc, cfg.sample_format(), at))
}

/// An input stream of samples of type `T` mixed down to mono 16-bit and
/// handed to `deliver`.
fn build_mono_capture<T>(
    device: &Device,
    config: StreamConfig,
    channels: usize,
    mut deliver: impl FnMut(Vec<i16>) + Send + 'static,
) -> Result<cpal::Stream, cpal::Error>
where
    T: cpal::SizedSample + Send + 'static,
    i16: cpal::FromSample<T>,
{
    device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mono = data
                .chunks_exact(channels)
                .map(|f| {
                    let sum: i32 = f.iter().map(|&x| i32::from(x.to_sample::<i16>())).sum();
                    (sum / channels as i32) as i16
                })
                .collect();
            deliver(mono);
        },
        move |err| tracing::warn!("Recording microphone error: {}", err),
        None,
    )
}

/// About how long played audio takes to come back into the microphone
/// (the playback queue and device buffers); the echo canceller refines it.
const APM_DELAY_MS: i32 = 60;

/// How often a call's playout buffer reports what it did.
const PLAYOUT_REPORT: std::time::Duration = std::time::Duration::from_secs(10);

/// The call's sample rate when none is given (PCMU's 8 kHz).
const TARGET_RATE: u32 = 8000;

// ---------------------------------------------------------------------------
// Resampling helpers (public for testing)
// ---------------------------------------------------------------------------

/// Linear-interpolation resampling of a stream that arrives in blocks: the
/// position between samples and the last sample carry over from one block
/// to the next, so the output keeps the input's duration exactly (no
/// rounding per block) and joins without a step.
pub struct StreamResampler {
    /// Input samples per output sample.
    step: f64,
    /// The next output's position in the coming block (-1 is the previous
    /// block's last sample).
    t: f64,
    prev: Option<i16>,
}

impl StreamResampler {
    pub fn new(src_rate: u32, dst_rate: u32) -> Self {
        Self {
            step: f64::from(src_rate.max(1)) / f64::from(dst_rate.max(1)),
            t: 0.0,
            prev: None,
        }
    }

    pub fn process(&mut self, input: &[i16]) -> Vec<i16> {
        let Some(&last) = input.last() else {
            return Vec::new();
        };
        let prev = self.prev.unwrap_or(input[0]);
        let at = |i: isize| if i < 0 { prev } else { input[i as usize] };
        let n = input.len() as f64;
        let mut out = Vec::with_capacity((n / self.step) as usize + 2);
        while self.t < n - 1.0 {
            let i = self.t.floor();
            let frac = self.t - i;
            let s0 = f64::from(at(i as isize));
            let s1 = f64::from(at(i as isize + 1));
            out.push((s0 + frac * (s1 - s0)).round() as i16);
            self.t += self.step;
        }
        self.t -= n;
        self.prev = Some(last);
        out
    }
}

/// Downsample from `src_rate` to `dst_rate` using simple linear interpolation.
///
/// Both rates must be > 0. Returns a new buffer at the target rate.
pub fn resample(samples: &[i16], src_rate: u32, dst_rate: u32) -> Vec<i16> {
    if src_rate == dst_rate || samples.is_empty() {
        return samples.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((samples.len() as f64) / ratio).round() as usize;
    if out_len == 0 {
        return vec![];
    }
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos as usize;
        let frac = pos - idx as f64;
        let s0 = samples[idx.min(samples.len() - 1)] as f64;
        let s1 = samples[(idx + 1).min(samples.len() - 1)] as f64;
        let val = s0 + frac * (s1 - s0);
        out.push(val.round() as i16);
    }
    out
}

/// How far ahead of the speaker paced audio is queued: under the 200 ms
/// the playback keeps (it drops anything older).
pub(crate) const PACER_LEAD: std::time::Duration = std::time::Duration::from_millis(80);

/// Paces 20 ms frames to real time: [`Pacer::frame`] waits until another
/// frame may be queued without getting more than [`PACER_LEAD`] ahead.
/// For anything that writes a sound to [`AudioPlayback`] faster than it
/// plays (a test sound, a chime), which would otherwise lose all but its
/// last 200 ms.
pub(crate) struct Pacer {
    start: std::time::Instant,
    sent: u32,
}

impl Pacer {
    pub(crate) fn new() -> Self {
        Pacer {
            start: std::time::Instant::now(),
            sent: 0,
        }
    }

    /// When the audio queued so far will have played.
    pub(crate) fn queued_until(&self) -> std::time::Instant {
        self.start + std::time::Duration::from_millis(20) * self.sent
    }

    /// Wait until one more frame may be queued.
    pub(crate) fn frame(&mut self) {
        let ahead = self
            .queued_until()
            .saturating_duration_since(std::time::Instant::now());
        if ahead > PACER_LEAD {
            thread::sleep(ahead - PACER_LEAD);
        }
        self.sent += 1;
    }
}

// ---------------------------------------------------------------------------
// AudioCapture
// ---------------------------------------------------------------------------

/// Captures audio from the default input device and delivers 160-sample
/// (20ms at 8kHz) frames via a channel.
///
/// The cpal Stream is kept alive on a dedicated OS thread so that
/// `AudioCapture` is Send + Sync (required for MediaSession which lives
/// across await points in tokio::spawn).
pub struct AudioCapture {
    _keep_alive: std::sync::mpsc::Sender<()>,
}

impl AudioCapture {
    /// Try to open the default input device. Returns `None` (with a warning log)
    /// if no device is available or the stream cannot be built.
    ///
    /// The returned `Receiver` yields `Vec<i16>` frames of approximately 160
    /// samples (20ms at 8000 Hz).
    pub fn start() -> Option<(Self, mpsc::Receiver<Vec<i16>>)> {
        Self::start_at(TARGET_RATE)
    }

    /// The same at `rate` Hz: 20 ms mono frames (`rate / 50` samples).
    pub fn start_at(rate: u32) -> Option<(Self, mpsc::Receiver<Vec<i16>>)> {
        let (frame_tx, frame_rx) = mpsc::sync_channel::<Vec<i16>>(50);
        // Channel to keep the stream-owning thread alive; dropping sender kills it.
        let (keep_tx, keep_rx) = mpsc::channel::<()>();

        // The first open's outcome.
        let (ready_tx, ready_rx) = mpsc::sync_channel::<bool>(1);

        thread::spawn(move || {
            let mut ready = Some(ready_tx);
            loop {
                let generation = GENERATION.load(std::sync::atomic::Ordering::SeqCst);
                let Some(stream) = open_capture(frame_tx.clone(), rate) else {
                    if let Some(r) = ready.take() {
                        let _ = r.send(false);
                    }
                    // Keep the call's channel; try again when devices change.
                    if !park_until_switch(&keep_rx, generation) {
                        return;
                    }
                    continue;
                };
                if let Some(r) = ready.take() {
                    let _ = r.send(true);
                }
                let again = park_until_switch(&keep_rx, generation);
                drop(stream);
                MIC_LEVEL.store(0, std::sync::atomic::Ordering::Relaxed);
                for p in &MIC_RECENT {
                    p.store(0, std::sync::atomic::Ordering::Relaxed);
                }
                if !again {
                    return;
                }
            }
        });

        if opened_in_time(&ready_rx) {
            Some((
                AudioCapture {
                    _keep_alive: keep_tx,
                },
                frame_rx,
            ))
        } else {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// AudioPlayback
// ---------------------------------------------------------------------------

/// Plays audio to the default output device. Accepts 160-sample (20ms at 8kHz)
/// frames via a channel.
///
/// Like AudioCapture, the cpal Stream lives on a dedicated OS thread.
pub struct AudioPlayback {
    _keep_alive: std::sync::mpsc::Sender<()>,
}

impl AudioPlayback {
    /// Try to open the default output device. Returns `None` (with a warning log)
    /// if no device is available or the stream cannot be built.
    ///
    /// Send `Vec<i16>` frames of 160 samples (20ms at 8000 Hz) into the
    /// returned `SyncSender`.
    pub fn start() -> Option<(Self, mpsc::SyncSender<Vec<i16>>)> {
        Self::start_at(TARGET_RATE)
    }

    /// The same for mono frames at `rate` Hz.
    pub fn start_at(call_rate: u32) -> Option<(Self, mpsc::SyncSender<Vec<i16>>)> {
        Self::start_with(call_rate, None)
    }

    /// Play on the output device named `device` (Teams' Secondary Ringer),
    /// at the usual frame rate; `None` if it isn't there.
    pub fn start_on(device: &str) -> Option<(Self, mpsc::SyncSender<Vec<i16>>)> {
        Self::start_with(TARGET_RATE, Some(device.to_string()))
    }

    /// Stereo frames (left, right) at `rate` Hz: a call's audio placed in
    /// the stereo field (spatial audio). A mono speaker gets their mix.
    pub fn start_stereo_at(call_rate: u32) -> Option<(Self, mpsc::SyncSender<Vec<[i16; 2]>>)> {
        Self::start_frames(call_rate, None)
    }

    fn start_with(
        call_rate: u32,
        device: Option<String>,
    ) -> Option<(Self, mpsc::SyncSender<Vec<i16>>)> {
        let (playback, stereo_tx) = Self::start_frames(call_rate, device)?;
        let (frame_tx, frame_rx) = mpsc::sync_channel::<Vec<i16>>(50);
        // Mono frames play the same on every channel.
        thread::spawn(move || {
            while let Ok(frame) = frame_rx.recv() {
                if stereo_tx
                    .send(frame.iter().map(|&s| [s, s]).collect())
                    .is_err()
                {
                    return;
                }
            }
        });
        Some((playback, frame_tx))
    }

    fn start_frames(
        call_rate: u32,
        device: Option<String>,
    ) -> Option<(Self, mpsc::SyncSender<Vec<[i16; 2]>>)> {
        let (frame_tx, frame_rx) = mpsc::sync_channel::<Vec<[i16; 2]>>(50);
        let (keep_tx, keep_rx) = mpsc::channel::<()>();

        // The first open's outcome.
        let (ready_tx, ready_rx) = mpsc::sync_channel::<bool>(1);

        // The call writes frames here; a feeder resamples them into the
        // playout buffer the current output stream drains (at that
        // device's rate; super::playout).
        let ring = std::sync::Arc::new(std::sync::Mutex::new(super::playout::Playout::new(
            call_rate,
        )));
        let device_rate = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(call_rate));
        {
            let ring = ring.clone();
            let device_rate = device_rate.clone();
            thread::spawn(move || {
                let mut reported = std::time::Instant::now();
                while let Ok(frame) = frame_rx.recv() {
                    let mid: Vec<i16> = frame
                        .iter()
                        .map(|f| ((i32::from(f[0]) + i32::from(f[1])) / 2) as i16)
                        .collect();
                    // What we play is the echo canceller's reference.
                    if call_rate == 48_000
                        && let Some(p) = super::apm::current()
                    {
                        let mut reference = mid.clone();
                        p.lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .render(&mut reference);
                    }
                    let peak = frame
                        .iter()
                        .flatten()
                        .map(|s| s.unsigned_abs() as u32)
                        .max()
                        .unwrap_or(0)
                        * 100
                        / 32768;
                    SPEAKER_PEAK.fetch_max(peak, std::sync::atomic::Ordering::Relaxed);
                    let rate = device_rate.load(std::sync::atomic::Ordering::Relaxed);
                    let samples: Vec<[i16; 2]> = if rate != call_rate {
                        let ch = |c: usize| {
                            resample(
                                &frame.iter().map(|f| f[c]).collect::<Vec<_>>(),
                                call_rate,
                                rate,
                            )
                        };
                        let (l, r) = (ch(0), ch(1));
                        l.into_iter().zip(r).map(|(l, r)| [l, r]).collect()
                    } else {
                        frame
                    };
                    let stats = {
                        let mut r = ring.lock().unwrap_or_else(|e| e.into_inner());
                        r.push(&samples);
                        (reported.elapsed() >= PLAYOUT_REPORT).then(|| r.take_stats())
                    };
                    if let Some(s) = stats {
                        reported = std::time::Instant::now();
                        let ms = |n: u64| n * 1000 / u64::from(rate.max(1));
                        tracing::info!(
                            underruns = s.underruns,
                            pauses = s.pauses,
                            starved_ms = ms(s.starved),
                            compressed_ms = ms(s.compressed) / 100,
                            stretched_ms = ms(s.stretched) / 100,
                            skipped_ms = ms(s.skipped),
                            dropped_ms = ms(s.dropped),
                            low_ms = ms(s.low as u64),
                            allowance_ms = ms(s.allowance as u64),
                            "call playout"
                        );
                    }
                }
            });
        }

        thread::spawn(move || {
            let mut ready = Some(ready_tx);
            loop {
                let generation = GENERATION.load(std::sync::atomic::Ordering::SeqCst);
                let Some(stream) = open_playback(
                    ring.clone(),
                    device_rate.clone(),
                    call_rate,
                    device.as_deref(),
                ) else {
                    if let Some(r) = ready.take() {
                        let _ = r.send(false);
                    }
                    if !park_until_switch(&keep_rx, generation) {
                        return;
                    }
                    continue;
                };
                if let Some(r) = ready.take() {
                    let _ = r.send(true);
                }
                let again = park_until_switch(&keep_rx, generation);
                drop(stream);
                if !again {
                    return;
                }
            }
        });

        if opened_in_time(&ready_rx) {
            Some((
                AudioPlayback {
                    _keep_alive: keep_tx,
                },
                frame_tx,
            ))
        } else {
            None
        }
    }
}

/// Open the chosen (else default) microphone, sending 20 ms frames at
/// 8 kHz to `frame_tx` and keeping MIC_LEVEL current.
fn open_capture(frame_tx: mpsc::SyncSender<Vec<i16>>, target: u32) -> Option<cpal::Stream> {
    let host = cpal::default_host();
    let Some(device) = pick_device(&host, true) else {
        tracing::warn!("No audio input device found — mic capture disabled");
        return None;
    };
    let dev_name = device_name(&device).unwrap_or_else(|| "unknown".into());
    tracing::info!("Audio input device: {}", dev_name);
    let Some((config, device_rate)) = pick_config(&device, true, target) else {
        tracing::warn!("Cannot find suitable input config for {}", dev_name);
        super::device_health::mic_failed("no usable configuration");
        return None;
    };
    let frame_device_samples = (device_rate as usize * 20) / 1000;
    let need_resample = device_rate != target;
    let channels = usize::from(config.channels.max(1));
    let mut dump = crate::dev_env("OST_DUMP_MIC").and_then(|p| std::fs::File::create(p).ok());
    tracing::info!(channels = config.channels, rate = device_rate, buffer = ?config.buffer_size, "audio capture config");
    let mut logged = 0u32;
    let mut acc = Vec::<i16>::with_capacity(frame_device_samples * 2);
    let stream = match device.build_input_stream(
        config,
        move |data: &[i16], _: &cpal::InputCallbackInfo| {
            // OST_DUMP_MIC=<file>: the device's raw samples (diagnostics).
            if let Some(f) = dump.as_mut() {
                use std::io::Write;
                let bytes: Vec<u8> = data.iter().flat_map(|s| s.to_le_bytes()).collect();
                let _ = f.write_all(&bytes);
            }
            if channels == 1 {
                acc.extend_from_slice(data);
            } else {
                // Mix the device's channels down to mono.
                acc.extend(data.chunks_exact(channels).map(|f| {
                    (f.iter().map(|&x| i32::from(x)).sum::<i32>() / channels as i32) as i16
                }));
            }
            let mut burst = 0usize;
            while acc.len() >= frame_device_samples {
                burst += 1;
                let chunk: Vec<i16> = acc.drain(..frame_device_samples).collect();
                let peak = chunk
                    .iter()
                    .map(|s| s.unsigned_abs() as u32)
                    .max()
                    .unwrap_or(0);
                MIC_LEVEL.store(peak * 100 / 32768, std::sync::atomic::Ordering::Relaxed);
                if peak > 0 {
                    MIC_SIGNAL.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                if logged < 3 {
                    logged += 1;
                    let rms = (chunk.iter().map(|&s| (s as f64).powi(2)).sum::<f64>()
                        / chunk.len() as f64)
                        .sqrt();
                    tracing::debug!(peak, rms, first = ?&chunk[..8.min(chunk.len())], "mic frame");
                }
                let mut frame = if need_resample {
                    resample(&chunk, device_rate, target)
                } else {
                    chunk
                };
                // The call's echo cancellation, noise suppression and gain.
                if target == 48_000
                    && let Some(p) = super::apm::current()
                {
                    p.lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .capture(&mut frame, APM_DELAY_MS);
                    // Voice isolation: only your voice goes on.
                    super::voice_isolation::process(&mut frame);
                }
                // OST_DUMP_MIC=<file>: the processed microphone, as sent
                // (raw 16-bit mono at the call's rate; for tests).
                if let Some(path) = crate::dev_env("OST_DUMP_MIC") {
                    use std::io::Write;
                    if let Ok(mut f) = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(path)
                    {
                        let bytes: Vec<u8> = frame.iter().flat_map(|s| s.to_le_bytes()).collect();
                        let _ = f.write_all(&bytes);
                    }
                }
                // An avatar's lip sync: the Avatars app's viseme model on
                // the processed microphone, as Teams runs it.
                #[cfg(feature = "video")]
                ost_vfx::avatar::feed(&frame, target);
                let out_peak = frame
                    .iter()
                    .map(|s| s.unsigned_abs() as u32)
                    .max()
                    .unwrap_or(0);
                note_mic_frame(out_peak);
                MIC_OUT_PEAK
                    .fetch_max(out_peak * 100 / 32768, std::sync::atomic::Ordering::Relaxed);
                let _ = frame_tx.try_send(frame);
            }
            // The device's period in frames, from the first callback: the
            // call's queue keeps that many (super::mic_queue).
            if burst > 0 {
                super::mic_queue::note_device_burst(burst);
            }
        },
        move |err| {
            tracing::warn!("Audio input stream error: {}", err);
        },
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("Failed to build audio input stream: {}", e);
            super::device_health::mic_failed(&e.to_string());
            return None;
        }
    };
    if let Err(e) = stream.play() {
        tracing::warn!("Failed to start audio input stream: {}", e);
        super::device_health::mic_failed(&e.to_string());
        return None;
    }
    super::device_health::note_mic(super::device_health::Open::Ok);
    tracing::info!(
        "Audio capture started (device {}Hz, target {}Hz)",
        device_rate,
        target
    );
    Some(stream)
}

/// Open the chosen (else default) speaker, or the output named `only`,
/// draining `ring` (filled at the rate stored in `device_rate`) with the
/// call's volume applied.
fn open_playback(
    ring: std::sync::Arc<std::sync::Mutex<super::playout::Playout>>,
    device_rate: std::sync::Arc<std::sync::atomic::AtomicU32>,
    target: u32,
    only: Option<&str>,
) -> Option<cpal::Stream> {
    let host = cpal::default_host();
    let device = match only {
        Some(name) => endpoints(&host, false)
            .into_iter()
            .find(|d| device_name(d).as_deref() == Some(name)),
        None => pick_device(&host, false),
    };
    let Some(device) = device else {
        tracing::warn!("No audio output device found — speaker playback disabled");
        return None;
    };
    let dev_name = device_name(&device).unwrap_or_else(|| "unknown".into());
    tracing::info!("Audio output device: {}", dev_name);
    let Some((config, rate)) = pick_config(&device, false, target) else {
        tracing::warn!("Cannot find suitable output config for {}", dev_name);
        super::device_health::note_speaker(super::device_health::Open::Failed);
        return None;
    };
    device_rate.store(rate, std::sync::atomic::Ordering::Relaxed);
    ring.lock().unwrap_or_else(|e| e.into_inner()).reset(rate);
    let channels = config.channels;
    // What the playout buffer gives each callback (kept, so the audio
    // thread doesn't allocate once it has the device's period).
    let mut next: Vec<[i16; 2]> = Vec::new();
    let stream = match device.build_output_stream(
        config,
        move |data: &mut [i16], _: &cpal::OutputCallbackInfo| {
            let volume = SPEAKER_VOLUME.load(std::sync::atomic::Ordering::Relaxed) as i32;
            let frames = data.len() / usize::from(channels.max(1));
            next.resize(frames, [0, 0]);
            ring.lock()
                .unwrap_or_else(|e| e.into_inner())
                .pull(&mut next);
            // Left and right on the first two channels, their mix on a mono
            // speaker's one and on the rest.
            for (frame, &[l, rr]) in data.chunks_mut(usize::from(channels.max(1))).zip(&next) {
                let scale = |v: i32| playout_scale(v, volume);
                let mid = scale((i32::from(l) + i32::from(rr)) / 2);
                match frame {
                    [only] => *only = mid,
                    [a, b, rest @ ..] => {
                        *a = scale(i32::from(l));
                        *b = scale(i32::from(rr));
                        rest.iter_mut().for_each(|x| *x = mid);
                    }
                    [] => {}
                }
            }
        },
        move |err| {
            tracing::warn!("Audio output stream error: {}", err);
        },
        None,
    ) {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("Failed to build audio output stream: {}", e);
            super::device_health::note_speaker(super::device_health::Open::from_error(
                &e.to_string(),
            ));
            return None;
        }
    };
    if let Err(e) = stream.play() {
        tracing::warn!("Failed to start audio output stream: {}", e);
        super::device_health::note_speaker(super::device_health::Open::from_error(&e.to_string()));
        return None;
    }
    super::device_health::note_speaker(super::device_health::Open::Ok);
    tracing::info!(
        "Audio playback started (device {}Hz {}ch, target {}Hz mono)",
        rate,
        channels,
        target
    );
    Some(stream)
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Pick a mono i16 stream config, preferring 8000 Hz but falling back to
/// the device's default rate.
fn pick_config(device: &Device, input: bool, target: u32) -> Option<(StreamConfig, u32)> {
    // Collect into Vec since input/output iterators are different types.
    let configs: Vec<cpal::SupportedStreamConfigRange> = if input {
        device.supported_input_configs().ok()?.collect()
    } else {
        device.supported_output_configs().ok()?.collect()
    };
    tracing::debug!(input, configs = ?configs.iter().map(|c| (c.sample_format(), c.channels(), c.min_sample_rate(), c.max_sample_rate())).collect::<Vec<_>>(), "device configs");

    // A speaker plays in stereo where it can (spatial audio places voices
    // left and right; mono audio goes out the same on both).
    if !input {
        for cfg in &configs {
            if cfg.sample_format() == SampleFormat::I16
                && cfg.channels() == 2
                && cfg.min_sample_rate() <= target
                && cfg.max_sample_rate() >= target
            {
                let sc = (*cfg).with_sample_rate(target);
                return Some((sc.into(), target));
            }
        }
    }
    for cfg in &configs {
        if cfg.sample_format() == SampleFormat::I16
            && cfg.channels() == 1
            && cfg.min_sample_rate() <= target
            && cfg.max_sample_rate() >= target
        {
            let sc = (*cfg).with_sample_rate(target);
            return Some((sc.into(), target));
        }
    }

    // Second pass: any i16 config, use its default/max rate, we'll resample.
    for cfg in &configs {
        if cfg.sample_format() == SampleFormat::I16 {
            // Prefer 48000, then 44100, then max.
            let rate = if cfg.min_sample_rate() <= 48000 && cfg.max_sample_rate() >= 48000 {
                48000
            } else if cfg.min_sample_rate() <= 44100 && cfg.max_sample_rate() >= 44100 {
                44100
            } else {
                cfg.max_sample_rate()
            };
            // The device's own channel count: PipeWire hands back garbage
            // when asked for mono on a stereo-only source. Callers mix
            // down (capture) or copy out (playback) per frame.
            let sc: StreamConfig = (*cfg).with_sample_rate(rate).into();
            return Some((sc, rate));
        }
    }

    // Third pass: any format, we'll force mono i16 and hope for the best.
    if let Some(cfg) = configs.first() {
        let rate = cfg.max_sample_rate().clamp(8000, 48000);
        let sc = StreamConfig {
            channels: 1,
            sample_rate: rate,
            buffer_size: cpal::BufferSize::Default,
        };
        return Some((sc, rate));
    }

    None
}

// ---------------------------------------------------------------------------
// mic_test — capture 3 seconds, then play back
// ---------------------------------------------------------------------------

/// Capture 3 seconds of microphone audio, then play it back through the speaker.
///
/// Prints a VU meter bar every 100ms during capture so you can see the level.
pub fn mic_test() -> anyhow::Result<()> {
    use anyhow::bail;

    println!("=== Microphone Test ===");
    println!("Recording for 3 seconds — speak now!\n");

    let (capture, mic_rx) = match AudioCapture::start() {
        Some(c) => c,
        None => bail!("No audio input device found"),
    };

    // Capture 3 seconds of 160-sample frames (50 frames/sec * 3 = 150 frames)
    let mut frames: Vec<Vec<i16>> = Vec::with_capacity(150);
    let start = std::time::Instant::now();
    let mut last_vu = start;

    while start.elapsed() < std::time::Duration::from_secs(3) {
        match mic_rx.recv_timeout(std::time::Duration::from_millis(25)) {
            Ok(frame) => {
                // VU meter: compute RMS level
                if last_vu.elapsed() >= std::time::Duration::from_millis(100) {
                    let rms = rms_level(&frame);
                    let db = if rms > 0.0 { 20.0 * rms.log10() } else { -60.0 };
                    let bar_len = ((db + 60.0) / 60.0 * 30.0).clamp(0.0, 30.0) as usize;
                    let bar: String = "█".repeat(bar_len) + &"░".repeat(30 - bar_len);
                    print!("\r  [{bar}] {db:5.1} dBFS ");
                    use std::io::Write;
                    let _ = std::io::stdout().flush();
                    last_vu = std::time::Instant::now();
                }
                frames.push(frame);
            }
            Err(_) => continue,
        }
    }
    drop(capture);
    println!(
        "\n\nCaptured {} frames ({:.1}s)",
        frames.len(),
        frames.len() as f64 * 0.02
    );

    // Play back
    println!("Playing back...\n");
    let (playback, speaker_tx) = match AudioPlayback::start() {
        Some(p) => p,
        None => bail!("No audio output device found"),
    };

    for frame in &frames {
        let _ = speaker_tx.send(frame.clone());
        thread::sleep(std::time::Duration::from_millis(20));
    }
    // Drain: let playback finish
    thread::sleep(std::time::Duration::from_millis(200));
    drop(playback);

    println!("Done.");
    Ok(())
}

/// Compute RMS level of a frame, normalized to 0.0–1.0 range.
fn rms_level(samples: &[i16]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f64 = samples.iter().map(|&s| (s as f64) * (s as f64)).sum();
    (sum_sq / samples.len() as f64).sqrt() / 32768.0
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_slow_device_open_is_waited_for() {
        use std::time::{Duration, Instant};
        // An open that takes 400 ms (a headset switching profile) still
        // counts; the old fixed 100 ms wait gave up on it.
        let (tx, rx) = mpsc::sync_channel::<bool>(1);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(400));
            let _ = tx.send(true);
        });
        assert!(opened_in_time(&rx));
        // A quick answer isn't held to any fixed wait.
        let (tx, rx) = mpsc::sync_channel::<bool>(1);
        tx.send(true).unwrap();
        let t = Instant::now();
        assert!(opened_in_time(&rx));
        assert!(t.elapsed() < Duration::from_millis(50));
        // A failed open, or a thread gone without saying: no device.
        let (tx, rx) = mpsc::sync_channel::<bool>(1);
        tx.send(false).unwrap();
        assert!(!opened_in_time(&rx));
        let (tx, rx) = mpsc::sync_channel::<bool>(1);
        drop(tx);
        assert!(!opened_in_time(&rx));
    }

    #[test]
    fn paces_frames_to_real_time() {
        use std::time::Duration;
        // 25 frames (500 ms) take at least 500 ms less the lead.
        let t = std::time::Instant::now();
        let mut p = Pacer::new();
        for _ in 0..25 {
            p.frame();
        }
        assert!(t.elapsed() >= Duration::from_millis(500) - PACER_LEAD - Duration::from_millis(20));
        assert!(p.queued_until() >= t + Duration::from_millis(500));
    }

    #[test]
    fn stream_resampler_keeps_duration_across_blocks() {
        // 10 s at 44.1 kHz in 512-sample callbacks comes out as 10 s at
        // 48 kHz (per-block rounding would lose ~5 ms a second).
        let mut r = StreamResampler::new(44_100, 48_000);
        let block = [0i16; 512];
        let mut produced = 0usize;
        let mut fed = 0usize;
        while fed < 441_000 {
            produced += r.process(&block).len();
            fed += block.len();
        }
        let want = fed as f64 * 48_000.0 / 44_100.0;
        assert!(
            (produced as f64 - want).abs() <= 2.0,
            "{produced} vs {want}"
        );
    }

    #[test]
    fn stream_resampler_joins_blocks_smoothly() {
        // A ramp split into odd-sized blocks resamples to a ramp: no step
        // where blocks meet.
        let ramp: Vec<i16> = (0..3000).map(|i| (i * 10) as i16).collect();
        let mut r = StreamResampler::new(32_000, 48_000);
        let mut out = Vec::new();
        for chunk in ramp.chunks(97) {
            out.extend(r.process(chunk));
        }
        for w in out.windows(2) {
            let d = i32::from(w[1]) - i32::from(w[0]);
            assert!((6..=7).contains(&d), "step {d}");
        }
        // Same rate: unchanged.
        let mut same = StreamResampler::new(48_000, 48_000);
        let mut out = Vec::new();
        for chunk in ramp.chunks(97) {
            out.extend(same.process(chunk));
        }
        assert_eq!(out.len(), ramp.len() - 1);
    }

    #[test]
    fn rms_level_is_normalised_to_full_scale() {
        assert_eq!(rms_level(&[]), 0.0);
        assert_eq!(rms_level(&[0; 160]), 0.0);
        // Full scale is 1.0; a half-scale square wave is 0.5.
        assert!((rms_level(&[i16::MIN; 160]) - 1.0).abs() < 1e-9);
        let half: Vec<i16> = (0..160)
            .map(|i| if i % 2 == 0 { 16384 } else { -16384 })
            .collect();
        assert!((rms_level(&half) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn chosen_devices_volume_and_levels_are_kept() {
        use std::sync::atomic::Ordering::SeqCst;
        // Choosing other devices moves running calls (a new generation);
        // choosing the same ones again doesn't.
        let before = preferred_devices();
        let generation = GENERATION.load(SeqCst);
        set_preferred_devices(Some("Test mic".into()), Some("Test speaker".into()));
        assert_eq!(
            preferred_devices(),
            (Some("Test mic".into()), Some("Test speaker".into()))
        );
        let moved = GENERATION.load(SeqCst);
        assert!(moved > generation);
        set_preferred_devices(Some("Test mic".into()), Some("Test speaker".into()));
        assert_eq!(GENERATION.load(SeqCst), moved);
        set_preferred_devices(before.0.clone(), before.1.clone());
        assert_eq!(preferred_devices(), before);

        // The in-call volume slider: 0-100, more is 100; 50 plays the call
        // as it is, 100 twice as loud, held within range.
        assert_eq!(playout_scale(1000, 50), 1000);
        assert_eq!(playout_scale(1000, 25), 500);
        assert_eq!(playout_scale(20000, 100), i16::MAX);
        assert_eq!(playout_scale(-20000, 100), i16::MIN);
        assert_eq!(playout_scale(1000, 0), 0);
        let volume = speaker_volume();
        set_speaker_volume(250);
        assert_eq!(speaker_volume(), 100);
        set_speaker_volume(30);
        assert_eq!(speaker_volume(), 30);
        set_speaker_volume(volume);
        // (The level meters are left alone: the capture tests above may
        // write them at any moment on a machine with a microphone.)
    }

    #[test]
    fn a_parked_stream_ends_with_its_owner_and_rebuilds_on_a_new_device() {
        // The owner dropped the stream: stop.
        let (tx, rx) = mpsc::channel::<()>();
        drop(tx);
        assert!(!park_until_switch(
            &rx,
            GENERATION.load(std::sync::atomic::Ordering::SeqCst)
        ));
        // The owner sent its stop: stop too.
        let (tx, rx) = mpsc::channel::<()>();
        tx.send(()).unwrap();
        assert!(!park_until_switch(
            &rx,
            GENERATION.load(std::sync::atomic::Ordering::SeqCst)
        ));
        // Devices were chosen since the stream opened (its generation is
        // behind): rebuild it, without touching the preferences.
        let (_tx, rx) = mpsc::channel::<()>();
        let stale = GENERATION
            .load(std::sync::atomic::Ordering::SeqCst)
            .wrapping_sub(1);
        assert!(park_until_switch(&rx, stale));
    }

    #[test]
    fn test_resample_identity() {
        let input: Vec<i16> = (0..160).collect();
        let out = resample(&input, 8000, 8000);
        assert_eq!(out, input);
    }

    #[test]
    fn test_resample_upsample_6x() {
        // 8000 -> 48000 = 6x
        let input: Vec<i16> = vec![0, 1000, 2000, 0];
        let out = resample(&input, 8000, 48000);
        assert_eq!(out.len(), 24);
        // First sample should be 0, last should be near 0
        assert_eq!(out[0], 0);
        // Midpoint-ish samples should interpolate
        assert!(out[3] > 0 && out[3] < 1000);
    }

    #[test]
    fn test_resample_downsample_6x() {
        // 48000 -> 8000 = 1/6
        let input: Vec<i16> = (0..48).map(|i| (i * 100) as i16).collect();
        let out = resample(&input, 48000, 8000);
        assert_eq!(out.len(), 8);
        assert_eq!(out[0], 0);
    }

    #[test]
    fn test_resample_empty() {
        let out = resample(&[], 48000, 8000);
        assert!(out.is_empty());
    }

    #[test]
    fn test_audio_capture_graceful_on_headless() {
        // On CI/headless, this should return None without panicking.
        // On a machine with audio, it returns Some.
        let result = AudioCapture::start();
        // Either outcome is fine — just don't panic.
        if result.is_none() {
            tracing::info!("No audio input device (expected on headless)");
        }
    }

    #[test]
    fn test_audio_playback_graceful_on_headless() {
        let result = AudioPlayback::start();
        if result.is_none() {
            tracing::info!("No audio output device (expected on headless)");
        }
    }
}
