//! Reassembling a camera's RTP payloads: a timestamp change mid-picture,
//! STAP-A with a bad length, FU-A pieces without their start, an access
//! unit that's only SVC layers, and waiting for an IDR after a loss.

use super::*;

fn pkt(seq: u16, ts: u32, marker: bool, payload: &[u8]) -> VideoPacket {
    VideoPacket {
        payload: payload.to_vec(),
        marker,
        seq,
        timestamp: ts,
    }
}

#[test]
fn a_new_timestamp_mid_picture_is_a_loss_until_the_next_idr() {
    let mut d = Depacketizer::default();
    // Part of picture 1 (no marker), then picture 2 starts: lost.
    assert_eq!(d.push(&pkt(1, 100, false, &[0x41, 1])), Output::Pending);
    assert_eq!(d.push(&pkt(2, 200, false, &[0x41, 2])), Output::Lost);
    // A non-IDR picture after a loss isn't shown.
    assert_eq!(d.push(&pkt(3, 200, true, &[0x41, 3])), Output::Lost);
    // An IDR picture is.
    match d.push(&pkt(4, 300, true, &[0x65, 4])) {
        Output::AccessUnit(au, idr) => {
            assert!(idr);
            assert_eq!(au, vec![0, 0, 0, 1, 0x65, 4]);
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn stap_a_fu_a_and_svc_layers() {
    let mut d = Depacketizer::default();
    // STAP-A: an IDR, then a size past the end (the rest is dropped).
    let stap = [24u8, 0, 2, 0x65, 9, 0, 9, 0x41];
    match d.push(&pkt(10, 1, true, &stap)) {
        Output::AccessUnit(au, idr) => {
            assert!(idr);
            assert_eq!(au, vec![0, 0, 0, 1, 0x65, 9]);
        }
        other => panic!("{other:?}"),
    }
    // A zero size ends the list.
    assert_eq!(
        d.push(&pkt(11, 2, true, &[24, 0, 0, 0, 2, 0x41, 1])),
        Output::Pending
    );
    // FU-A pieces without their start are dropped; an end without a start
    // completes nothing.
    assert_eq!(d.push(&pkt(12, 3, false, &[28, 0x05, 7])), Output::Pending);
    assert_eq!(d.push(&pkt(13, 3, true, &[28, 0x45, 8])), Output::Pending);
    // A one-byte FU-A is nothing; an unknown NAL type is skipped.
    assert_eq!(d.push(&pkt(14, 4, true, &[28])), Output::Pending);
    assert_eq!(d.push(&pkt(15, 5, true, &[0x1f, 1])), Output::Pending);
    // Only SVC prefix (14) and extension (20) NALs: nothing to decode.
    assert_eq!(d.push(&pkt(16, 6, true, &[0x0e, 1])), Output::Pending);
    assert_eq!(d.push(&pkt(17, 7, true, &[0x14, 1])), Output::Pending);
    // An empty payload.
    assert_eq!(d.push(&pkt(18, 8, true, &[])), Output::Pending);
    // A gap in sequence numbers: lost, then a non-IDR stays lost.
    assert_eq!(d.push(&pkt(20, 9, false, &[0x41, 1])), Output::Lost);
}
