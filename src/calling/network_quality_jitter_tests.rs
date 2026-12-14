use super::*;

fn out(jitter: Option<f64>, loss: Option<f64>) -> Sample {
    Sample {
        packets_sent: 500,
        remote_jitter: jitter,
        remote_loss: loss,
        ..Default::default()
    }
}

/// The peer's jitter reports rate our sending once three have come,
/// averaged; no loss, or none reported, is Good.
#[test]
fn sending_follows_the_last_three_jitter_reports() {
    let mut r = Rater::default();
    // Two high reports: not yet three, Good.
    assert_eq!(r.sample(out(Some(0.5), None), 0), Strength::Good);
    assert_eq!(r.sample(out(Some(0.5), Some(0.0)), 1000), Strength::Good);
    // The third: their mean is past the high threshold, Bad.
    assert_eq!(r.sample(out(Some(0.5), None), 2000), Strength::Bad);
    // Low again (the oldest drop out); Bad holds for its 5 s, then Good.
    for (i, t) in [3000, 4000, 5000].into_iter().enumerate() {
        assert_eq!(r.sample(out(Some(0.01), None), t), Strength::Bad, "{i}");
    }
    assert_eq!(r.sample(out(Some(0.01), None), 9000), Strength::Bad);
    assert_eq!(r.sample(out(Some(0.01), None), 10_500), Strength::Good);
    // Too few packets sent yet: not rated.
    let mut fresh = Rater::default();
    let early = Sample {
        packets_sent: 10,
        remote_jitter: Some(0.9),
        remote_loss: Some(0.9),
        ..Default::default()
    };
    for t in 0..4 {
        assert_eq!(fresh.sample(early, t * 1000), Strength::Good);
    }
}
