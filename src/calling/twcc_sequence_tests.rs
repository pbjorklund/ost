//! The transport-wide sequence number in every header extension form.

use super::*;

/// An RTP packet with `csrcs` contributing sources and this extension
/// block (`profile`, then `ext` padded to whole words).
fn rtp(csrcs: u8, profile: u16, ext: &[u8]) -> Vec<u8> {
    let mut p = vec![0x90 | csrcs, 107, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1];
    p.extend(std::iter::repeat_n(0u8, 4 * usize::from(csrcs)));
    let mut ext = ext.to_vec();
    while !ext.len().is_multiple_of(4) {
        ext.push(0);
    }
    p.extend_from_slice(&profile.to_be_bytes());
    p.extend_from_slice(&((ext.len() / 4) as u16).to_be_bytes());
    p.extend_from_slice(&ext);
    p.push(0xaa);
    p
}

#[test]
fn one_byte_extensions_skip_padding_and_others_and_stop_at_15() {
    let id = extension_id();
    let other = if id == 1 { 2 } else { 1 };
    // Padding, another extension (2 bytes), then ours, after 2 CSRCs.
    let p = rtp(
        2,
        0xBEDE,
        &[0, (other << 4) | 1, 9, 9, (id << 4) | 1, 0x12, 0x34],
    );
    assert_eq!(sequence_number(&p), Some(0x1234));
    // Ours with the wrong length isn't it; 15 ends the list.
    assert_eq!(
        sequence_number(&rtp(0, 0xBEDE, &[(id << 4) | 2, 1, 2, 3])),
        None
    );
    assert_eq!(
        sequence_number(&rtp(0, 0xBEDE, &[0xF0, (id << 4) | 1, 1, 2])),
        None
    );
}

#[test]
fn two_byte_extensions_and_unknown_profiles() {
    let id = extension_id();
    let other = if id == 1 { 2 } else { 1 };
    let p = rtp(0, 0x1000, &[0, other, 1, 7, id, 2, 0xab, 0xcd]);
    assert_eq!(sequence_number(&p), Some(0xabcd));
    assert_eq!(
        sequence_number(&rtp(0, 0x1000, &[id, 3, 1, 2, 3])),
        None,
        "wrong length"
    );
    assert_eq!(
        sequence_number(&rtp(0, 0x4242, &[id, 2, 1, 2])),
        None,
        "not an RTP extension profile"
    );
    // Truncated: the extension says more words than there are.
    let mut cut = rtp(0, 0xBEDE, &[(id << 4) | 1, 1, 2]);
    cut[15] = 9;
    assert_eq!(sequence_number(&cut), None);
    assert_eq!(sequence_number(&[]), None);
    assert_eq!(sequence_number(&[0x90, 1, 2]), None);
}
