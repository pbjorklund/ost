//! A packed 4:2:0 picture's planes for sizes the other tests don't use:
//! empty, a chroma plane too short, a stride narrower than a row, and a
//! size the buffer doesn't hold.

use super::*;

#[test]
fn an_empty_picture_copies_nothing_and_has_no_planes() {
    let mut b = YuvBuilder::new(0, 0, false);
    assert!(b.copy_planes(&[], &[], &[], (0, 0, 0)));
    assert!(b.finish().planes(0, 0).is_none());
}

#[test]
fn short_or_narrow_planes_are_refused_and_whole_ones_read_back() {
    // 4 x 2: chroma 2 x 1.
    let (y, u, v) = ([1u8; 8], [2u8; 2], [3u8; 2]);
    let mut b = YuvBuilder::new(4, 2, false);
    assert!(!b.copy_planes(&y, &u[..1], &v, (4, 2, 2)), "U short");
    assert!(!b.copy_planes(&y, &u, &v[..1], (4, 2, 2)), "V short");
    assert!(
        !b.copy_planes(&y, &u, &v, (3, 2, 2)),
        "a stride narrower than a row"
    );
    assert!(b.copy_planes(&y, &u, &v, (4, 2, 2)));
    let yuv = b.finish();
    let p = yuv.planes(4, 2).unwrap();
    assert_eq!(&p.y[..4], &[1, 1, 1, 1]);
    assert_eq!((p.u[0], p.v[0]), (2, 3));
    assert!(p.alpha.is_none());
    // A size the buffer doesn't hold: no planes.
    assert!(yuv.planes(4, 0).is_none());
    assert!(yuv.planes(40, 2).is_none(), "wider than its stride");
    assert!(yuv.planes(4, 50).is_none(), "taller than its buffer");
}
