use super::*;

/// The stored mode reads back as the check-in's mode; banners go to the
/// window's sink once there is one.
#[test]
fn mode_and_banners() {
    for (stored, want) in [
        (0u8, Mode::Off),
        (1, Mode::Ask),
        (2, Mode::On),
        (9, Mode::Off),
    ] {
        MODE.store(stored, Ordering::SeqCst);
        assert_eq!(mode(), want, "{stored}");
    }
    MODE.store(0, Ordering::SeqCst);

    // (Alone on the sink: the network tests raise banners too.)
    let _sink = super::net_tests::SINK_LOCK.blocking_lock();
    // No sink yet: dropped.
    notify("firstRun", serde_json::json!({}));
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let s = seen.clone();
    *SINK.lock().unwrap() = Some(Box::new(move |kind, data| {
        s.lock().unwrap().push((kind.to_string(), data));
    }));
    notify("deviceHome", serde_json::json!({"placeId": "p1"}));
    *SINK.lock().unwrap() = None;
    assert_eq!(
        *seen.lock().unwrap(),
        [(
            "deviceHome".to_string(),
            serde_json::json!({"placeId": "p1"})
        )]
    );
}
