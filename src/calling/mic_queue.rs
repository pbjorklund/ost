//! The microphone's 20 ms frames on their way into a call, kept fresh.
//!
//! Capture starts while the call is still connecting (ICE, DTLS), and the
//! sender takes one frame per 20 ms tick. Without care, what the mic heard
//! during setup (up to the capture channel's second) would wait in front of
//! everything said afterwards for the whole call. [`MicQueue`] drops that
//! on the first frame it hands out, and from then on keeps only the newest
//! few frames, dropping the oldest, so a stalled sender or a device clock a
//! little faster than ours can't build up delay either.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;

/// The most frames that may wait to be sent (60 ms), unless the
/// microphone hands over more at a time ([`note_device_burst`]).
pub const MAX_QUEUED: usize = 3;

/// The most 20 ms frames the microphone has delivered in one callback
/// (its period); the queue keeps at least that many plus one, so a device
/// with long periods isn't cut on every one.
static DEVICE_BURST: AtomicUsize = AtomicUsize::new(1);

/// The most a device period may widen the queue (200 ms): one odd large
/// callback (a stall in the audio server) mustn't lift the limit.
pub const MAX_DEVICE_BURST: usize = 10;

/// The capture callback's frames per call (device period), as seen.
pub fn note_device_burst(frames: usize) {
    DEVICE_BURST.fetch_max(frames.min(MAX_DEVICE_BURST), Ordering::Relaxed);
}

/// How many frames may wait.
fn cap() -> usize {
    MAX_QUEUED.max(DEVICE_BURST.load(Ordering::Relaxed).saturating_add(1))
}

/// What the queue saw since the last [`MicQueue::take_report`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    /// The most frames waiting at once (before one was taken).
    pub peak: usize,
    /// Frames dropped as too old.
    pub dropped: usize,
}

pub struct MicQueue {
    rx: Receiver<Vec<i16>>,
    waiting: VecDeque<Vec<i16>>,
    /// The frames queued while the call connected (dropped at the first
    /// take), once known.
    stale_at_start: Option<usize>,
    report: Report,
}

impl MicQueue {
    pub fn new(rx: Receiver<Vec<i16>>) -> Self {
        Self {
            rx,
            waiting: VecDeque::new(),
            stale_at_start: None,
            report: Report::default(),
        }
    }

    /// Drop everything the microphone queued so far: the call starts
    /// sending now. Returns how many frames that was.
    pub fn drain(&mut self) -> usize {
        let mut n = self.waiting.len();
        self.waiting.clear();
        while self.rx.try_recv().is_ok() {
            n += 1;
        }
        n
    }

    /// The next frame to send, if the microphone has one: the oldest of the
    /// newest [`cap`] waiting. The first call drops what built up before it.
    pub fn pop(&mut self) -> Option<Vec<i16>> {
        self.pop_behind(0)
    }

    /// The same when the sender is `behind` ticks late: it is about to
    /// catch up (tokio's interval fires the missed ticks at once), so that
    /// many more frames may wait without being dropped.
    pub fn pop_behind(&mut self, behind: usize) -> Option<Vec<i16>> {
        if self.stale_at_start.is_none() {
            let n = self.drain();
            self.stale_at_start = Some(n);
            tracing::info!(
                frames = n,
                ms = n * 20,
                "microphone backlog at send start (dropped)"
            );
        }
        while let Ok(f) = self.rx.try_recv() {
            self.waiting.push_back(f);
        }
        self.report.peak = self.report.peak.max(self.waiting.len());
        let cap = cap().saturating_add(behind);
        while self.waiting.len() > cap {
            self.waiting.pop_front();
            self.report.dropped += 1;
        }
        self.waiting.pop_front()
    }

    /// Frames waiting now (after the last take).
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// The frames that were dropped as the call started sending.
    pub fn stale_at_start(&self) -> Option<usize> {
        self.stale_at_start
    }

    /// What happened since the last report, and start a new one.
    pub fn take_report(&mut self) -> Report {
        std::mem::take(&mut self.report)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::sync::mpsc::sync_channel;

    /// Tests that read or widen the (process-wide) device period.
    static CAP: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn frame(n: i16) -> Vec<i16> {
        vec![n; 960]
    }

    /// What the mic queued while the call connected is dropped at the
    /// first take: the first frame sent is one captured after that.
    #[test]
    fn the_backlog_from_setup_is_dropped_when_sending_starts() {
        let (tx, rx) = sync_channel(50);
        // 1 s of setup fills the capture channel.
        for i in 0..50 {
            tx.try_send(frame(i)).unwrap();
        }
        assert!(tx.try_send(frame(99)).is_err(), "the channel is full");
        let mut q = MicQueue::new(rx);
        assert_eq!(q.pop(), None, "nothing fresh yet");
        assert_eq!(q.stale_at_start(), Some(50));
        tx.try_send(frame(100)).unwrap();
        assert_eq!(q.pop(), Some(frame(100)));
        assert_eq!(q.pop(), None);
    }

    /// Frames that pile up (a stalled sender) are cut to the newest few,
    /// the oldest dropped first, and the order of what's kept holds.
    #[test]
    fn at_most_a_few_frames_wait_the_oldest_dropped_first() {
        let _cap = CAP.lock().unwrap_or_else(|e| e.into_inner());
        let (tx, rx) = sync_channel(50);
        let mut q = MicQueue::new(rx);
        assert_eq!(q.pop(), None);
        for i in 0..20 {
            tx.try_send(frame(i)).unwrap();
        }
        let c = cap();
        assert!((MAX_QUEUED..=MAX_DEVICE_BURST + 1).contains(&c));
        // The oldest of the newest `cap` frames goes first.
        let first = 20 - c as i16;
        assert_eq!(q.pop(), Some(frame(first)));
        assert_eq!(q.waiting(), c - 1);
        for i in first + 1..20 {
            assert_eq!(q.pop(), Some(frame(i)));
        }
        assert_eq!(q.pop(), None);
        let r = q.take_report();
        assert_eq!(r.peak, 20);
        assert_eq!(r.dropped, 20 - c);
        assert_eq!(q.take_report(), Report::default());
    }

    /// In the steady state (one frame in per frame out) nothing is dropped
    /// and nothing waits.
    #[test]
    fn steady_state_drops_nothing() {
        let (tx, rx) = sync_channel(50);
        let mut q = MicQueue::new(rx);
        q.pop();
        for i in 0..200 {
            tx.try_send(frame(i)).unwrap();
            assert_eq!(q.pop(), Some(frame(i)));
            assert_eq!(q.waiting(), 0);
        }
        assert_eq!(q.take_report().dropped, 0);
    }

    /// A late tick (a busy machine) is followed by the missed ones at once:
    /// what they will send isn't dropped.
    #[test]
    fn a_late_sender_catching_up_loses_nothing() {
        let (tx, rx) = sync_channel(50);
        let mut q = MicQueue::new(rx);
        q.pop();
        // 100 ms late: six frames wait, five ticks are due at once.
        for i in 0..6 {
            tx.try_send(frame(i)).unwrap();
        }
        assert_eq!(q.pop_behind(5), Some(frame(0)));
        for (i, behind) in (1..6).zip([4, 3, 2, 1, 0]) {
            assert_eq!(q.pop_behind(behind), Some(frame(i)));
        }
        assert_eq!(q.take_report().dropped, 0);
    }

    /// A device with 100 ms periods (five frames per callback) keeps all
    /// of them from its first callback; an odd huge callback widens the
    /// queue by no more than [`MAX_DEVICE_BURST`].
    #[test]
    fn a_long_device_period_widens_the_queue_up_to_a_limit() {
        let _cap = CAP.lock().unwrap_or_else(|e| e.into_inner());
        note_device_burst(5);
        let (tx, rx) = sync_channel(50);
        let mut q = MicQueue::new(rx);
        q.pop();
        for round in 0..3 {
            for i in 0..5 {
                tx.try_send(frame(round * 5 + i)).unwrap();
            }
            for i in 0..5 {
                assert_eq!(q.pop(), Some(frame(round * 5 + i)));
            }
        }
        assert_eq!(q.take_report().dropped, 0);
        note_device_burst(1000);
        assert_eq!(cap(), MAX_DEVICE_BURST + 1);
    }

    /// A device that hands over two frames per callback (40 ms periods)
    /// keeps all of them.
    #[test]
    fn a_device_period_of_a_few_frames_is_kept_whole() {
        let (tx, rx) = sync_channel(50);
        let mut q = MicQueue::new(rx);
        q.pop();
        let mut n = 0;
        for _ in 0..50 {
            tx.try_send(frame(n)).unwrap();
            tx.try_send(frame(n + 1)).unwrap();
            assert_eq!(q.pop(), Some(frame(n)));
            assert_eq!(q.pop(), Some(frame(n + 1)));
            n += 2;
        }
        assert_eq!(q.take_report().dropped, 0);
    }
}
