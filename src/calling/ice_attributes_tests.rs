//! STUN attributes in the shapes the other tests don't send: USERNAME
//! after another attribute or cut short, and XOR-MAPPED-ADDRESS values
//! that are short, of an unknown family, or IPv6 with a short transaction.

use super::*;

/// A STUN Binding request carrying `attrs` (type, value), each padded to
/// four bytes; `claimed` overrides the header's length.
fn request(attrs: &[(u16, &[u8])], claimed: Option<u16>) -> Vec<u8> {
    let mut body = Vec::new();
    for (t, v) in attrs {
        body.extend(t.to_be_bytes());
        body.extend((v.len() as u16).to_be_bytes());
        body.extend(*v);
        while !body.len().is_multiple_of(4) {
            body.push(0);
        }
    }
    let mut m = Vec::new();
    m.extend(BINDING_REQUEST.to_be_bytes());
    m.extend(claimed.unwrap_or(body.len() as u16).to_be_bytes());
    m.extend(MAGIC_COOKIE.to_be_bytes());
    m.extend([7u8; 12]);
    m.extend(body);
    m
}

#[test]
fn the_username_is_found_after_other_attributes() {
    let m = request(
        &[
            (ATTR_PRIORITY, &[0, 0, 1, 2]),
            (0x8022, b"abc"),
            (ATTR_USERNAME, b"ours:theirs"),
        ],
        None,
    );
    assert_eq!(username(&m).as_deref(), Some("ours:theirs"));
    // Not there at all.
    assert_eq!(
        username(&request(&[(ATTR_PRIORITY, &[0, 0, 1, 2])], None)),
        None
    );
    // Not a STUN message.
    assert_eq!(username(&[0xFF; 24]), None);
}

#[test]
fn a_username_past_the_messages_end_isnt_read() {
    // The header claims less than the attribute needs.
    let m = request(&[(ATTR_USERNAME, b"ours:theirs")], Some(8));
    assert_eq!(username(&m), None);
}

#[test]
fn xor_mapped_addresses_that_cant_be_read() {
    let tid = [9u8; 12];
    assert_eq!(decode_xor_mapped_address(&[0, 1, 0], &tid), None, "short");
    assert_eq!(
        decode_xor_mapped_address(&[0, 3, 0, 0, 1, 2, 3, 4], &tid),
        None,
        "unknown family"
    );
    assert_eq!(
        decode_xor_mapped_address(&[0, 1, 0, 0, 1, 2], &tid),
        None,
        "IPv4 cut short"
    );
    // IPv6 with a transaction id too short to mix in: the cookie alone.
    let mut v = vec![0u8, 2, 0x21, 0x13];
    v.extend(MAGIC_COOKIE.to_be_bytes());
    v.extend([0u8; 12]);
    let a = decode_xor_mapped_address(&v, &[1, 2]).unwrap();
    assert_eq!(a.port(), 0x2113 ^ 0x2112);
    assert_eq!(
        a.ip(),
        std::net::IpAddr::V6(std::net::Ipv6Addr::UNSPECIFIED)
    );
}
