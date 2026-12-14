//! The call's playout buffer: what the speaker plays of the audio that
//! comes in over the network (issue #284).
//!
//! Frames arrive every 20 ms on average but at uneven times (the network,
//! Wi-Fi, the media processor), and the speaker takes audio in its own
//! period, on its own clock. Played the moment they arrived, with nothing
//! kept back, every late frame left the speaker short: it played silence
//! in the middle of a word (a crackle or a stall), then the late frames
//! came in a burst and stayed queued as extra delay, until a cap dropped
//! 20 ms pieces of speech to catch up (it sounded sped up).
//!
//! [`Playout`] keeps a small, adaptive cushion instead, as WebRTC's NetEq
//! and Teams do:
//! - It starts (and restarts after running dry) only once it holds one
//!   frame, one device period, a margin and the jitter allowance, and fades
//!   in and out instead of cutting, so a gap never clicks.
//! - Running dry and being refilled soon after (a late frame, not a pause
//!   in speech) widens the allowance (20 ms at least) by more than how
//!   late it was; it shrinks again slowly once nothing has been late for a
//!   while.
//! - Once a second it compares the lowest level it reached with the
//!   cushion it wants: extra audio is played out at most 1 % faster
//!   (skipped outright where it is silent), and too little is stretched
//!   1 % slower, so delay can't build up and a sender's clock a little
//!   faster or slower than the speaker's is followed without gaps.
//!
//! It holds no clock of its own: [`Playout::push`] and [`Playout::pull`]
//! are the time line, so tests can replay any arrival pattern.

use std::collections::VecDeque;

/// One network frame (ms).
const FRAME_MS: usize = 20;
/// Kept under the lowest level, besides the allowance (ms).
const MARGIN_MS: usize = 5;
/// The most the jitter allowance grows to (ms): Wi-Fi stalls of 150-180 ms
/// every minute or two were measured (issue #284). With a frame, a device
/// period and the margin the cushion stays under about 250 ms, and only
/// while frames come that late.
const MAX_ALLOWANCE_MS: usize = 200;
/// The least jitter allowance (ms): frames a few ms late are common even
/// on a good network.
const MIN_ALLOWANCE_MS: usize = 20;
/// Added to the allowance over how late a frame was (ms).
const HEADROOM_MS: usize = 10;
/// How fast the allowance shrinks while nothing is late (µs per second:
/// from the most to none in four minutes, as late frames on a poor
/// network come every minute or two).
const ALLOWANCE_DECAY_US: usize = 500;
/// Windows in a row the allowance must go unused before it shrinks.
const UNUSED_WINDOWS: u32 = 10;
/// Running dry for longer than this is a pause (the speaker stopped, the
/// sender's DTX), not a late frame (ms).
const PAUSE_MS: usize = 300;
/// What is waiting is played even below the start level once nothing more
/// has come for this long (the end of a sentence) (ms).
const FLUSH_MS: usize = 60;
/// How often the level is checked (ms).
const WINDOW_MS: usize = 1000;
/// Differences from the wanted level smaller than this are left alone (ms).
const DEADBAND_MS: usize = 3;
/// Above this much queued, the oldest audio goes at once (a stalled
/// device) (ms).
const HARD_CAP_MS: usize = 500;
/// Fades in and out over this long (ms).
const FADE_MS: usize = 2;
/// Silence skipped in pieces of this length (tenths of a ms).
const SKIP_TENTHS_MS: usize = 25;
/// Louder than this isn't skipped as silence (about -42 dBFS).
const SILENT_PEAK: u16 = 256;
/// How much faster or slower audio plays while the level is corrected.
const SPEED: f64 = 0.01;

/// What the buffer did since the last [`Playout::take_stats`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Ran dry and was refilled within [`PAUSE_MS`]: a late frame, heard
    /// as a gap.
    pub underruns: u32,
    /// Ran dry for longer: a pause in what was said.
    pub pauses: u32,
    /// Samples of silence played while a late frame was awaited.
    pub starved: u64,
    /// Samples removed by playing faster.
    pub compressed: u64,
    /// Samples added by playing slower.
    pub stretched: u64,
    /// Silent samples skipped.
    pub skipped: u64,
    /// Samples dropped at the hard cap.
    pub dropped: u64,
    /// The lowest level after a pull in the last full window (samples).
    pub low: usize,
    /// The jitter allowance now (samples).
    pub allowance: usize,
}

/// See the module documentation.
pub struct Playout {
    q: VecDeque<[i16; 2]>,
    /// Samples per ms at the device's rate.
    per_ms: usize,
    playing: bool,
    /// Frames the device took in its last callback.
    period: usize,
    allowance: usize,
    /// Windows in a row the allowance went unused.
    unused: u32,
    /// Output samples since the buffer ran dry while playing.
    starving: Option<usize>,
    /// Output samples since the last push.
    since_push: usize,
    win_len: usize,
    win_low: usize,
    /// Samples still to remove (> 0) or add (< 0) by changing speed.
    budget: f64,
    /// Where between `q[0]` and `q[1]` the next output is read.
    pos: f64,
    fade_in: usize,
    /// The last sample played (faded out from when the buffer runs dry).
    last: [i16; 2],
    /// Samples of that fade still to play.
    fade_out: usize,
    stats: Stats,
}

impl Playout {
    /// A buffer for a device running at `rate` Hz.
    pub fn new(rate: u32) -> Self {
        let per_ms = (rate as usize / 1000).max(1);
        Self {
            q: VecDeque::with_capacity(per_ms * HARD_CAP_MS),
            per_ms,
            playing: false,
            period: per_ms * FRAME_MS,
            allowance: per_ms * MIN_ALLOWANCE_MS,
            unused: 0,
            starving: None,
            since_push: 0,
            win_len: 0,
            win_low: usize::MAX,
            budget: 0.0,
            pos: 0.0,
            fade_in: 0,
            last: [0, 0],
            fade_out: 0,
            stats: Stats::default(),
        }
    }

    /// Start over for a device at `rate` Hz (a new speaker).
    pub fn reset(&mut self, rate: u32) {
        let stats = self.stats;
        *self = Self::new(rate);
        self.stats = stats;
    }

    /// Samples waiting.
    pub fn len(&self) -> usize {
        self.q.len()
    }

    pub fn is_empty(&self) -> bool {
        self.q.is_empty()
    }

    /// The level (samples) playing starts at: a frame, a device period,
    /// the margin and the allowance.
    pub fn start_level(&self) -> usize {
        self.per_ms * (FRAME_MS + MARGIN_MS) + self.period + self.allowance
    }

    /// The counters since the last call (the level and allowance as now).
    pub fn take_stats(&mut self) -> Stats {
        let mut s = std::mem::take(&mut self.stats);
        s.allowance = self.allowance;
        s
    }

    /// Audio that arrived, at the device's rate.
    pub fn push(&mut self, samples: &[[i16; 2]]) {
        if samples.is_empty() {
            return;
        }
        if let Some(dry) = self.starving.take() {
            if dry < self.per_ms * PAUSE_MS {
                // A late frame: keep more in hand from now on (over how
                // late it was, as the next may be later still).
                self.stats.underruns += 1;
                self.stats.starved += dry as u64;
                self.allowance = (self.allowance + dry * 3 / 2 + self.per_ms * HEADROOM_MS)
                    .min(self.per_ms * MAX_ALLOWANCE_MS);
            } else {
                self.stats.pauses += 1;
            }
        }
        self.since_push = 0;
        self.q.extend(samples.iter().copied());
        let cap = self.per_ms * HARD_CAP_MS;
        if self.q.len() > cap {
            // The device stopped taking audio: keep the newest, at the
            // start level, and fade into it.
            let keep = self.start_level().min(cap);
            let drop = self.q.len() - keep;
            self.q.drain(..drop);
            self.stats.dropped += drop as u64;
            self.fade_in = self.per_ms * FADE_MS;
            self.pos = 0.0;
        }
    }

    /// Fill `out` with what plays next (silence while there is nothing).
    pub fn pull(&mut self, out: &mut [[i16; 2]]) {
        let n = out.len();
        if n == 0 {
            return;
        }
        self.period = n;
        self.since_push = self.since_push.saturating_add(n);
        if !self.playing {
            let ready = self.q.len() >= self.start_level()
                || (!self.q.is_empty() && self.since_push >= self.per_ms * FLUSH_MS);
            if !ready {
                self.silence(out);
                if let Some(dry) = self.starving.as_mut() {
                    *dry = dry.saturating_add(n);
                }
                return;
            }
            self.playing = true;
            self.fade_in = self.per_ms * FADE_MS;
            self.fade_out = 0;
            self.pos = 0.0;
            self.win_len = 0;
            self.win_low = usize::MAX;
        }
        // Silence to skip while there is too much in hand.
        let skip = self.per_ms * SKIP_TENTHS_MS / 10;
        while self.budget >= skip as f64
            && self.q.len() >= n + skip + self.keep()
            && self
                .q
                .range(..skip)
                .all(|s| s[0].unsigned_abs() < SILENT_PEAK && s[1].unsigned_abs() < SILENT_PEAK)
        {
            self.q.drain(..skip);
            self.budget -= skip as f64;
            self.stats.skipped += skip as u64;
        }
        let fade = (self.per_ms * FADE_MS).max(1);
        let mut written = 0;
        while written < n {
            // At normal speed on a whole sample: copied as it is.
            if self.fade_in == 0 && self.pos == 0.0 && self.budget.abs() < 1.0 {
                let k = (n - written).min(self.q.len());
                if k == 0 {
                    self.run_dry(&mut out[written..]);
                    return;
                }
                for (o, s) in out[written..written + k].iter_mut().zip(self.q.drain(..k)) {
                    *o = s;
                }
                written += k;
                self.last = out[written - 1];
                continue;
            }
            // Blending needs the sample after this one too.
            if self.q.len() < if self.pos == 0.0 { 1 } else { 2 } {
                self.run_dry(&mut out[written..]);
                return;
            }
            let a = self.q[0];
            let s = if self.pos == 0.0 {
                a
            } else {
                let b = self.q[1];
                let f = self.pos;
                let mix =
                    |x: i16, y: i16| (f64::from(x) + (f64::from(y) - f64::from(x)) * f) as i16;
                [mix(a[0], b[0]), mix(a[1], b[1])]
            };
            let o = if self.fade_in > 0 {
                self.fade_in -= 1;
                let g = (fade - self.fade_in) as f64 / fade as f64;
                [(f64::from(s[0]) * g) as i16, (f64::from(s[1]) * g) as i16]
            } else {
                s
            };
            out[written] = o;
            self.last = o;
            written += 1;
            // Faster or slower while the level is corrected; once it is,
            // on to the next whole sample (less than one sample faster).
            let landing = self.budget.abs() < 1.0;
            let slower = self.budget < 0.0;
            if !landing {
                self.budget += if slower { SPEED } else { -SPEED };
            }
            let step = if self.pos == 0.0 && landing {
                1.0
            } else if slower {
                self.stats.stretched += 1;
                1.0 - SPEED
            } else {
                self.stats.compressed += 1;
                1.0 + SPEED
            };
            self.pos += step;
            while self.pos >= 1.0 && !self.q.is_empty() {
                self.q.pop_front();
                self.pos -= 1.0;
            }
            if landing && self.pos < SPEED {
                self.pos = 0.0;
            }
        }
        self.end_of_pull();
    }

    /// Silence, after the rest of a fade-out.
    fn silence(&mut self, out: &mut [[i16; 2]]) {
        let fade = (self.per_ms * FADE_MS).max(1);
        for o in out.iter_mut() {
            if self.fade_out > 0 {
                self.fade_out -= 1;
                let g = self.fade_out as f64 / fade as f64;
                *o = [
                    (f64::from(self.last[0]) * g) as i16,
                    (f64::from(self.last[1]) * g) as i16,
                ];
            } else {
                *o = [0, 0];
            }
        }
    }

    /// The buffer ran out partway: the last sample fades out, then
    /// silence until it is refilled.
    fn run_dry(&mut self, out: &mut [[i16; 2]]) {
        self.fade_out = (self.per_ms * FADE_MS).max(1);
        self.silence(out);
        self.q.clear();
        self.pos = 0.0;
        self.playing = false;
        self.budget = 0.0;
        self.starving = Some(out.len());
    }

    /// The cushion wanted under the lowest level.
    fn keep(&self) -> usize {
        self.per_ms * MARGIN_MS + self.allowance
    }

    /// Track the lowest level; once a window is full, set how much to
    /// correct and let the allowance shrink.
    fn end_of_pull(&mut self) {
        self.win_low = self.win_low.min(self.q.len());
        self.win_len += self.period;
        if self.win_len < self.per_ms * WINDOW_MS {
            return;
        }
        // More than the cushion at its lowest: play the extra out. Under
        // the margin (not just a late frame using the allowance, which
        // comes back with the frames): build it up.
        let low = self.win_low as f64;
        let over = low - (self.keep() + self.per_ms * DEADBAND_MS) as f64;
        let under = low - (self.per_ms * MARGIN_MS) as f64;
        self.budget = if over > 0.0 {
            over
        } else if under < 0.0 {
            under
        } else {
            0.0
        };
        self.stats.low = self.win_low;
        // The allowance shrinks once it has gone unused (the level never
        // dipped into half of it) for a while.
        if self.win_low > self.per_ms * MARGIN_MS + self.allowance / 2 {
            self.unused = self.unused.saturating_add(1);
        } else {
            self.unused = 0;
        }
        if self.unused >= UNUSED_WINDOWS {
            self.allowance = self
                .allowance
                .saturating_sub(self.per_ms * ALLOWANCE_DECAY_US * WINDOW_MS / 1_000_000)
                .max(self.per_ms * MIN_ALLOWANCE_MS);
        }
        self.win_len = 0;
        self.win_low = usize::MAX;
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;
    const PER_MS: usize = 48;

    /// A 1 kHz-ish tone, continuing from sample `at`.
    fn tone(at: u64, n: usize) -> Vec<[i16; 2]> {
        (0..n)
            .map(|i| {
                let t = (at + i as u64) as f64 / f64::from(RATE);
                let v = (8000.0 * (2.0 * std::f64::consts::PI * 1031.25 * t).sin()) as i16;
                [v, v]
            })
            .collect()
    }

    /// Replay `seconds` of a sender making 20 ms frames on a clock `skew`
    /// faster than the device's, delivered after `delay(frame index)` ms,
    /// to a device taking `period` samples at a time. Returns the
    /// buffer's stats summed over the run, the played audio and the
    /// highest level seen (ms).
    fn replay(
        seconds: usize,
        skew: f64,
        period: usize,
        delay: impl Fn(usize) -> f64,
    ) -> (Stats, Vec<[i16; 2]>, f64) {
        let mut p = Playout::new(RATE);
        let frame = PER_MS * FRAME_MS;
        let frames = seconds * 1000 / FRAME_MS;
        // When each frame arrives, in device samples.
        let mut arrivals: Vec<(f64, usize)> = (0..frames)
            .map(|i| {
                let sent = (i as f64 * FRAME_MS as f64) / (1.0 + skew);
                ((sent + delay(i)) * PER_MS as f64, i)
            })
            .collect();
        arrivals.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut next = 0;
        let mut played = Vec::new();
        let mut buf = vec![[0i16; 2]; period];
        let mut total = Stats::default();
        let mut high = 0usize;
        let end = (seconds * 1000 + 500) * PER_MS;
        let mut t = 0usize;
        while t < end {
            while next < arrivals.len() && arrivals[next].0 <= t as f64 {
                let i = arrivals[next].1;
                p.push(&tone((i * frame) as u64, frame));
                high = high.max(p.len());
                next += 1;
            }
            p.pull(&mut buf);
            played.extend_from_slice(&buf);
            t += period;
            let s = p.take_stats();
            total.underruns += s.underruns;
            total.pauses += s.pauses;
            total.starved += s.starved;
            total.compressed += s.compressed;
            total.stretched += s.stretched;
            total.skipped += s.skipped;
            total.dropped += s.dropped;
            total.allowance = s.allowance;
        }
        (total, played, high as f64 / PER_MS as f64)
    }

    /// Runs of exact silence of at least 1 ms between the first and last
    /// sound: gaps the listener hears.
    fn gaps(played: &[[i16; 2]]) -> usize {
        let first = played.iter().position(|s| s[0] != 0).unwrap_or(0);
        let last = played.iter().rposition(|s| s[0] != 0).unwrap_or(0);
        let mut gaps = 0;
        let mut run = 0;
        for s in &played[first..last] {
            if s[0] == 0 {
                run += 1;
            } else {
                if run >= PER_MS {
                    gaps += 1;
                }
                run = 0;
            }
        }
        gaps
    }

    /// The biggest jump between neighbouring samples: the test tone itself
    /// moves at most about 1080 per sample, so more is a click.
    fn max_step(played: &[[i16; 2]]) -> i32 {
        played
            .windows(2)
            .map(|w| (i32::from(w[0][0]) - i32::from(w[1][0])).abs())
            .max()
            .unwrap_or(0)
    }

    #[test]
    fn steady_frames_play_without_a_gap() {
        // 20 ms frames, a 1024-sample device period (PipeWire's default).
        let (s, played, high) = replay(30, 0.0, 1024, |_| 0.0);
        assert_eq!(s.underruns, 0);
        assert_eq!(gaps(&played), 0);
        assert!(max_step(&played) < 1200, "{}", max_step(&played));
        assert_eq!(s.dropped, 0);
        // A frame, a period, the margin and the least allowance: under
        // 70 ms in hand, a frame more just after one comes.
        assert!(high < 100.0, "{high}");
    }

    #[test]
    fn a_late_frame_costs_one_gap_then_is_covered() {
        // Every 3 s a frame comes 60 ms late, and the two behind it with
        // it.
        let (s, played, high) = replay(30, 0.0, 1024, |i| match i % 150 {
            0 if i > 0 => 60.0,
            1 if i > 1 => 40.0,
            2 if i > 2 => 20.0,
            _ => 0.0,
        });
        // The first late frame is heard; the allowance covers the rest.
        assert!(s.underruns <= 2, "{s:?}");
        assert!(gaps(&played) <= 2);
        assert!(high < 200.0, "{high}");
    }

    #[test]
    fn bursts_after_stalls_dont_build_up_delay() {
        // Wi-Fi style: every 2 s, 100 ms of frames held back and released
        // at once.
        let (s, _, high) = replay(60, 0.0, 1024, |i| {
            let k = i % 100;
            if k < 5 { (5 - k) as f64 * 20.0 } else { 0.0 }
        });
        assert_eq!(s.dropped, 0, "{s:?}");
        // Of 30 stalls, only the first few are heard: then the allowance
        // covers them.
        assert!(s.underruns <= 4, "{s:?}");
        // The cushion (about the stall) plus the burst on top, and no
        // more: delay doesn't build up stall after stall.
        assert!(high < 250.0, "{high}");
    }

    #[test]
    fn a_fast_or_slow_sender_clock_is_followed_smoothly() {
        // 0.1 % off (ten times a typical sound card's error) both ways.
        for skew in [0.001, -0.001] {
            let (s, played, high) = replay(120, skew, 1024, |_| 0.0);
            assert_eq!(s.underruns, 0, "{skew} {s:?}");
            assert_eq!(s.dropped, 0, "{skew} {s:?}");
            assert_eq!(gaps(&played), 0, "{skew}");
            // Played faster or slower, never cut.
            assert!(max_step(&played) < 1200, "{skew} {}", max_step(&played));
            assert!(high < 100.0, "{skew} {high}");
            // Corrected at 1 %: a tenth of the time at most, plus start-up.
            let corrected = (s.compressed + s.stretched) as f64 / played.len() as f64;
            assert!(corrected < 0.15, "{skew} {corrected}");
        }
    }

    #[test]
    fn pauses_dont_widen_the_allowance() {
        // Talk 2 s, pause 1 s (nothing sent), repeatedly.
        let mut p = Playout::new(RATE);
        let mut buf = vec![[0i16; 2]; 960];
        for spurt in 0..10u64 {
            for f in 0..100u64 {
                p.push(&tone((spurt * 100 + f) * 960, 960));
                p.pull(&mut buf);
            }
            for _ in 0..50 {
                p.pull(&mut buf);
            }
        }
        let s = p.take_stats();
        assert_eq!(s.underruns, 0, "{s:?}");
        assert_eq!(s.pauses, 9, "{s:?}");
        assert_eq!(s.allowance, PER_MS * MIN_ALLOWANCE_MS);
    }

    #[test]
    fn the_end_of_a_sentence_plays_out() {
        // Less than the start level, then nothing: it still plays.
        let mut p = Playout::new(RATE);
        p.push(&tone(0, 960));
        let mut buf = vec![[0i16; 2]; 480];
        let mut heard = 0;
        for _ in 0..20 {
            p.pull(&mut buf);
            heard += buf.iter().filter(|s| s[0] != 0).count();
        }
        assert!(heard > 900, "{heard}");
        assert!(p.is_empty());
    }

    #[test]
    fn running_dry_fades_instead_of_cutting() {
        let mut p = Playout::new(RATE);
        p.push(&vec![[10_000, 10_000]; 4800]);
        let mut buf = vec![[0i16; 2]; 1024];
        let mut out = Vec::new();
        for _ in 0..8 {
            p.pull(&mut buf);
            out.extend_from_slice(&buf);
        }
        // No step bigger than a fade's worth between neighbours.
        let max_step = out
            .windows(2)
            .map(|w| (i32::from(w[0][0]) - i32::from(w[1][0])).abs())
            .max()
            .unwrap();
        assert!(
            max_step <= 10_000 / (PER_MS as i32 * FADE_MS as i32) + 1,
            "{max_step}"
        );
    }

    #[test]
    fn extra_delay_goes_first_where_it_is_silent() {
        let mut p = Playout::new(RATE);
        let mut buf = vec![[0i16; 2]; 960];
        let mut t = 0u64;
        let mut feed = |p: &mut Playout, quiet: bool| {
            if quiet {
                p.push(&vec![[40, -40]; 960]);
            } else {
                p.push(&tone(t, 960));
            }
            t += 960;
        };
        // Start, then 150 ms arrive at once: extra delay.
        for _ in 0..3 {
            feed(&mut p, false);
        }
        p.pull(&mut buf);
        for _ in 0..8 {
            feed(&mut p, false);
        }
        // Talk 1.5 s (the level is measured), pause 0.5 s (quiet noise),
        // talk again.
        for i in 0..150 {
            feed(&mut p, (75..100).contains(&i));
            p.pull(&mut buf);
        }
        let s = p.take_stats();
        assert!(s.skipped >= 48 * 100, "{s:?}");
        assert_eq!(s.underruns, 0, "{s:?}");
        assert!(p.len() < 48 * 70, "{}", p.len());
    }

    #[test]
    fn a_stalled_device_keeps_only_the_newest() {
        let mut p = Playout::new(RATE);
        for i in 0..50 {
            p.push(&tone(i * 960, 960));
        }
        assert!(p.len() <= 48 * HARD_CAP_MS);
        assert!(p.take_stats().dropped > 0);
    }
}
