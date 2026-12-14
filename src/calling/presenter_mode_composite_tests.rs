//! A presenter's mode on a receiver's stage in the less common layouts: a
//! flipped side-by-side or reporter, a tall side-by-side presenter, a
//! standout at the left or on a portrait stage.

use super::*;

fn within(a: &Area) -> bool {
    [a.x, a.y, a.width, a.height]
        .iter()
        .all(|v| v.is_finite() && (-0.001..=1.001).contains(v))
}

#[test]
fn a_flipped_side_by_side_puts_the_content_right() {
    let mut p = Published::initial(Mode::SideBySide, None);
    let normal = composite(&p, (1600.0, 900.0), Some(16.0 / 9.0), Some(16.0 / 9.0));
    assert!(normal.content.x < normal.presenter.x);
    p.x = 1.0;
    if p.width <= 0.0 {
        p.width = 0.4;
    }
    let flipped = composite(&p, (1600.0, 900.0), Some(16.0 / 9.0), None);
    assert!(flipped.content.x > flipped.presenter.x, "{flipped:?}");
    assert!(within(&flipped.content) && within(&flipped.presenter));
    // A tall published presenter is held to Teams' widest presenter shape.
    let mut tall = Published::initial(Mode::SideBySide, None);
    tall.height = 0.99;
    let t = composite(&tall, (1600.0, 900.0), Some(4.0 / 3.0), None);
    assert!(t.presenter.height > 0.0 && within(&t.presenter), "{t:?}");
}

#[test]
fn a_flipped_reporter_puts_the_content_right() {
    let mut p = Published::initial(Mode::NewsAnchor, None);
    let normal = composite(&p, (1600.0, 900.0), Some(16.0 / 9.0), None);
    p.x = 1.0;
    if p.width <= 0.0 {
        p.width = 0.5;
    }
    let flipped = composite(&p, (1600.0, 900.0), Some(16.0 / 9.0), None);
    assert!(flipped.content.x > normal.content.x, "{flipped:?}");
    assert!(within(&flipped.content));
}

#[test]
fn a_standout_at_the_left_or_on_a_portrait_stage() {
    let mut p = Published::initial(Mode::Weatherperson, None);
    // Teams' default box when the layout carries none.
    p.width = 0.0;
    let wide = composite(&p, (1600.0, 900.0), Some(16.0 / 9.0), Some(0.0));
    let tall = composite(&p, (600.0, 1200.0), Some(16.0 / 9.0), Some(4.0 / 3.0));
    assert!(within(&wide.presenter) && within(&tall.presenter));
    assert!(wide.presenter.x > 0.5, "bottom right: {wide:?}");
    // Published at the left edge.
    let mut left = Published::initial(Mode::Weatherperson, None);
    left.x = 0.0;
    left.width = 0.3;
    left.height = 0.3;
    let l = composite(&left, (1600.0, 900.0), Some(16.0 / 9.0), Some(16.0 / 9.0));
    assert!(l.presenter.x < 0.5, "{l:?}");
    assert!(l.presenter.y > 0.5, "at the bottom");
}
