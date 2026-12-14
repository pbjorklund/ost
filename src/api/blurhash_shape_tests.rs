use super::*;

/// No height, too few bytes, or components outside 1..=9: no hash.
/// One component in each direction: just the average colour.
#[test]
fn only_whole_pictures_with_one_to_nine_components_are_hashed() {
    let px = [10u8, 20, 30, 255].repeat(4);
    assert_eq!(encode(&px, 2, 0, 1, 1), None);
    assert_eq!(encode(&px[..12], 2, 2, 1, 1), None);
    assert_eq!(encode(&px, 2, 2, 0, 1), None);
    assert_eq!(encode(&px, 2, 2, 1, 10), None);
    let h = encode(&px, 2, 2, 1, 1).unwrap();
    // The size digit, the (zero) maximum AC digit, then the DC.
    assert_eq!(h.len(), 6);
    assert_eq!(&h[..2], "00");
}
