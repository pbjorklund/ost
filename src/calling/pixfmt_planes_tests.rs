//! Converting planar, semi-planar and RGB pictures: YV12's plane order,
//! NV21's chroma order, and every way the planes can be too short.

use super::*;

fn plane(data: &[u8], stride: usize) -> Plane<'_> {
    Plane { data, stride }
}

#[test]
fn yv12_and_nv21_swap_their_chroma() {
    // A 2x2 picture: Y 1,2,3,4; one chroma sample each.
    let y = [1u8, 2, 3, 4];
    let i420 = to_i420(
        PixelFormat::I420,
        2,
        2,
        &[plane(&y, 2), plane(&[10], 1), plane(&[20], 1)],
    )
    .unwrap();
    assert_eq!(i420.data, vec![1, 2, 3, 4, 10, 20]);
    let yv12 = to_i420(
        PixelFormat::Yv12,
        2,
        2,
        &[plane(&y, 2), plane(&[20], 1), plane(&[10], 1)],
    )
    .unwrap();
    assert_eq!(yv12.data, i420.data, "V then U, read back as U then V");
    let nv12 = to_i420(
        PixelFormat::Nv12,
        2,
        2,
        &[plane(&y, 2), plane(&[10, 20], 2)],
    )
    .unwrap();
    let nv21 = to_i420(
        PixelFormat::Nv21,
        2,
        2,
        &[plane(&y, 2), plane(&[20, 10], 2)],
    )
    .unwrap();
    assert_eq!(nv12.data, i420.data);
    assert_eq!(nv21.data, i420.data);
    // Odd sides lose their last row and column; nothing left is nothing.
    let odd = to_i420(
        PixelFormat::I420,
        3,
        3,
        &[
            plane(&[1, 2, 0, 3, 4, 0, 0, 0, 0], 3),
            plane(&[10, 0], 2),
            plane(&[20, 0], 2),
        ],
    )
    .unwrap();
    assert_eq!(odd.data, vec![1, 2, 3, 4, 10, 20]);
    assert!(
        to_i420(
            PixelFormat::I420,
            1,
            1,
            &[plane(&y, 2), plane(&[1], 1), plane(&[1], 1)]
        )
        .is_none()
    );
}

#[test]
fn planes_too_short_or_missing_are_refused() {
    let y = [1u8, 2, 3, 4];
    // A stride shorter than a row, data shorter than the rows, a missing
    // plane: each refused.
    assert!(
        to_i420(
            PixelFormat::I420,
            2,
            2,
            &[plane(&y, 1), plane(&[1], 1), plane(&[2], 1)]
        )
        .is_none()
    );
    assert!(
        to_i420(
            PixelFormat::I420,
            2,
            2,
            &[plane(&y[..3], 2), plane(&[1], 1), plane(&[2], 1)]
        )
        .is_none()
    );
    assert!(
        to_i420(
            PixelFormat::I420,
            2,
            2,
            &[plane(&y, 2), plane(&[], 1), plane(&[2], 1)]
        )
        .is_none()
    );
    assert!(
        to_i420(
            PixelFormat::I420,
            2,
            2,
            &[plane(&y, 2), plane(&[1], 1), plane(&[], 1)]
        )
        .is_none()
    );
    assert!(to_i420(PixelFormat::I420, 2, 2, &[plane(&y, 2), plane(&[1], 1)]).is_none());
    assert!(to_i420(PixelFormat::Nv12, 2, 2, &[plane(&y, 2), plane(&[1], 2)]).is_none());
    assert!(
        to_i420(
            PixelFormat::Nv12,
            2,
            2,
            &[plane(&y[..2], 2), plane(&[1, 2], 2)]
        )
        .is_none()
    );
    assert!(to_i420(PixelFormat::Nv21, 2, 2, &[plane(&y, 2)]).is_none());
    let rgb = PixelFormat::Rgb24 { r: 0, g: 1, b: 2 };
    assert!(to_i420(rgb, 2, 2, &[plane(&[0; 11], 6)]).is_none());
    assert!(to_i420(rgb, 2, 2, &[]).is_none());
    let rgba = PixelFormat::Rgb32 { r: 0, g: 1, b: 2 };
    assert!(
        to_i420(rgba, 2, 2, &[plane(&[0; 16], 4)]).is_none(),
        "a stride shorter than a row"
    );
    assert!(to_i420(rgba, 2, 2, &[plane(&[0; 16], 8)]).is_some());
}
