//! The send side's estimate from transport-wide feedback.

use super::*;

/// A transport-wide feedback packet for `count` packets from `base`, with
/// its packet status `chunks` and receive `deltas` (1-byte, 250 µs each).
fn feedback(base: u16, count: u16, chunks: &[u16], deltas: &[u8]) -> Vec<u8> {
    let mut p = vec![0x8f, 205, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2];
    p.extend_from_slice(&base.to_be_bytes());
    p.extend_from_slice(&count.to_be_bytes());
    p.extend_from_slice(&[0, 0, 1, 7]);
    for c in chunks {
        p.extend_from_slice(&c.to_be_bytes());
    }
    p.extend_from_slice(deltas);
    while !p.len().is_multiple_of(4) {
        p.push(0);
    }
    let words = (p.len() / 4 - 1) as u16;
    p[2..4].copy_from_slice(&words.to_be_bytes());
    p
}

fn rtp() -> Vec<u8> {
    vec![0x80, 111, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0xAA, 0xBB]
}

/// Run-length and 1-bit chunks are read as Teams' receiver sends them.
#[test]
fn run_length_and_one_bit_chunks_are_read() {
    // Four received in a row (run-length, symbol 1).
    let fb = feedback_packets(&feedback(1, 4, &[(1 << 13) | 4], &[4, 4, 4, 4]));
    assert_eq!(
        fb,
        vec![vec![(1, 65_000), (2, 66_000), (3, 67_000), (4, 68_000)]]
    );
    // Received, lost, received (1-bit vector).
    let fb = feedback_packets(&feedback(10, 3, &[0x8000 | (1 << 13) | (1 << 11)], &[8, 8]));
    assert_eq!(fb, vec![vec![(10, 66_000), (12, 68_000)]]);
    // A run longer than the count stops at the count; a short packet, or
    // deltas missing, is nothing.
    assert_eq!(
        feedback_packets(&feedback(1, 2, &[(1 << 13) | 9], &[4, 4]))[0].len(),
        2
    );
    assert!(parse_feedback(&[0u8; 12]).is_none());
    assert!(feedback_packets(&feedback(1, 3, &[(1 << 13) | 3], &[])).is_empty());
}

/// Packets stamped and fed back give an estimate; feedback naming
/// nothing we sent gives none.
#[test]
fn feedback_on_what_was_sent_updates_the_estimate() {
    let mut s = SendSide::default();
    let t0 = Instant::now();
    for i in 0..4u64 {
        let mut p = rtp();
        s.stamp(&mut p, t0 + Duration::from_millis(i * 10));
        assert!(p.len() > rtp().len(), "the extension added");
    }
    let est = s
        .on_rtcp(
            &feedback(1, 4, &[(1 << 13) | 4], &[40, 40, 40, 40]),
            t0 + Duration::from_millis(50),
        )
        .expect("an estimate");
    assert!(est > 0.0);
    assert_eq!(
        s.on_rtcp(&feedback(5000, 2, &[(1 << 13) | 2], &[4, 4]), t0),
        None,
        "not ours"
    );
    // Old packets are forgotten as new ones go.
    let mut p = rtp();
    s.stamp(&mut p, t0 + HISTORY + Duration::from_secs(1));
    assert_eq!(s.history.len(), 1);
}
