//! RTP headers that are short, padded or carry extensions in forms the
//! other tests don't send (RFC 3550 §5.3.1, RFC 8285), and the H.264
//! research summary of aggregation packets and padding.

use super::*;

/// A header with `csrcs` CSRCs and, when `ext` is given, the extension
/// `(profile, body)`; then `payload`.
fn packet(csrcs: u8, ext: Option<(u16, &[u8])>, padding: bool, payload: &[u8]) -> Vec<u8> {
    let mut p = encode(96, 1, 2, 3, &[]);
    p[0] |= csrcs & 0x0F;
    if padding {
        p[0] |= 0x20;
    }
    p.extend(std::iter::repeat_n(0u8, 4 * usize::from(csrcs)));
    if let Some((profile, body)) = ext {
        p[0] |= 0x10;
        assert!(body.len().is_multiple_of(4), "whole words");
        p.extend(profile.to_be_bytes());
        p.extend(((body.len() / 4) as u16).to_be_bytes());
        p.extend(body);
    }
    p.extend(payload);
    p
}

#[test]
fn a_header_too_short_for_what_it_says_has_no_length() {
    assert_eq!(full_header_len(&[0x80; 11]), None);
    // Two CSRCs said, one there.
    let mut p = packet(2, None, false, &[]);
    p.truncate(RTP_HEADER_SIZE + 4);
    assert_eq!(full_header_len(&p), None);
    // An extension said, its header cut.
    let mut p = packet(0, Some((0xBEDE, &[0x10, 1, 0, 0])), false, &[]);
    p.truncate(RTP_HEADER_SIZE + 2);
    assert_eq!(full_header_len(&p), None);
    // Its words cut.
    let mut p = packet(0, Some((0xBEDE, &[0x10, 1, 0, 0])), false, &[]);
    p.truncate(RTP_HEADER_SIZE + 6);
    assert_eq!(full_header_len(&p), None);
    // Whole: header, CSRC, extension header and one word.
    let p = packet(1, Some((0xBEDE, &[0x10, 1, 0, 0])), false, &[7]);
    assert_eq!(full_header_len(&p), Some(RTP_HEADER_SIZE + 4 + 4 + 4));
}

#[test]
fn one_byte_elements_end_at_id_15() {
    // id 1 (one byte), then the reserved id 15: nothing after it counts.
    let p = packet(0, Some((0xBEDE, &[0x10, 0xAA, 0xF0, 0x20])), false, &[]);
    assert_eq!(
        extension_elements(&p),
        Some((0xBEDE, vec![(1, vec![0xAA])]))
    );
}

#[test]
fn two_byte_elements_are_read_with_their_padding() {
    // RFC 8285 two-byte form (0x100x): padding, id 3 with 2 bytes, id 4
    // with none.
    let body = [0, 3, 2, 0xAB, 0xCD, 4, 0, 0];
    let p = packet(0, Some((0x1000, &body)), false, &[]);
    assert_eq!(
        extension_elements(&p),
        Some((0x1000, vec![(3, vec![0xAB, 0xCD]), (4, vec![])]))
    );
    // An element's length byte cut off: unreadable.
    let p = packet(0, Some((0x1000, &[0, 0, 0, 9])), false, &[]);
    assert_eq!(extension_elements(&p), None);
    // Data running past the extension: unreadable.
    let p = packet(0, Some((0x1000, &[5, 9, 1, 2])), false, &[]);
    assert_eq!(extension_elements(&p), None);
}

#[test]
fn another_profiles_extension_is_one_opaque_element() {
    let p = packet(0, Some((0xABCD, &[1, 2, 3, 4])), false, &[]);
    assert_eq!(
        extension_elements(&p),
        Some((0xABCD, vec![(0, vec![1, 2, 3, 4])]))
    );
    // No extension bit, or too short: none.
    assert_eq!(extension_elements(&packet(0, None, false, &[1])), None);
    assert_eq!(extension_elements(&[0x90; 8]), None);
    // The extension header cut short.
    let mut p = packet(0, Some((0xBEDE, &[0x10, 1, 0, 0])), false, &[]);
    p.truncate(RTP_HEADER_SIZE + 3);
    assert_eq!(extension_elements(&p), None);
}

#[test]
fn h264_metadata_reads_aggregation_packets_and_drops_padding() {
    // STAP-A: an SPS (7) and an IDR slice (5), whose bytes aren't shown.
    let stap_a = [24, 0, 2, 0x67, 0x42, 0, 2, 0x65, 0x88];
    assert_eq!(
        h264_metadata(&packet(0, None, false, &stap_a)),
        " stap nal 7[6742] nal 5"
    );
    // STAP-B (a decoding order number first); a size past the end stops.
    let stap_b = [25, 0, 9, 0, 1, 0x06, 0, 40, 0x68];
    assert_eq!(
        h264_metadata(&packet(0, None, false, &stap_b)),
        " stap nal 6[06]"
    );
    // Padding (the last byte counts it) comes off before reading: a PPS.
    let padded = [0x68, 0xCE, 0, 0, 3];
    assert_eq!(
        h264_metadata(&packet(0, None, true, &padded)),
        " nal 8[68ce]"
    );
    // An FU-A piece that isn't the start.
    assert_eq!(h264_metadata(&packet(0, None, false, &[28, 0x05])), " fu 5");
    // No payload, or a header cut short: nothing about NAL units.
    assert_eq!(h264_metadata(&packet(0, None, false, &[])), "");
    assert_eq!(h264_metadata(&[0x80; 4]), "");
}
