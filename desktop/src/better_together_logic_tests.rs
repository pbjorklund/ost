//! Better Together's decisions (better_together_logic.rs).

use super::*;

#[test]
fn only_a_heard_salt_proves_a_phone_is_near() {
    let with = |salt: u64| serde_json::json!({ "salt": [salt] });
    assert!(salt_proves_near(&with(4242), 4242));
    assert!(!salt_proves_near(&with(4241), 4242));
    // Before any beacon the desktop's salt is 0: a phone sending 0
    // proves nothing.
    assert!(!salt_proves_near(&with(0), 0));
    assert!(!salt_proves_near(&serde_json::json!({}), 0));
    // Saying it's wired doesn't either.
    let wired =
        |salt: u64| serde_json::json!({ "salt": [salt], "capabilities": ["WIRED_CONNECTION"] });
    assert_eq!(bt::connection_type(&wired(0)), bt::CONNECTION_WIRED);
    assert!(!salt_proves_near(&wired(0), 0));
    assert!(!salt_proves_near(&wired(7), 4242));
}

/// Only the phone itself, before or after it re-registered, moves its
/// pairing; a third endpoint can't move another phone's.
#[test]
fn only_the_phone_moves_its_pairing() {
    assert!(endpoint_update_allowed("a", "a", "a2"));
    assert!(endpoint_update_allowed("a2", "a", "a2"));
    assert!(!endpoint_update_allowed("evil", "a", "a2"));
    assert!(!endpoint_update_allowed("", "", ""));
}

fn fresh() -> State {
    State {
        devices: Vec::new(),
        salt: 0,
        urls: HashMap::new(),
        seq: 0,
        prompt: None,
        waiting: HashMap::new(),
        misses: HashMap::new(),
    }
}

fn phone(id: &str, name: &str) -> PairedDevice {
    PairedDevice::from_pair(
        id,
        &serde_json::json!({"deviceName": name, "clientType": "android", "clientVersion": "1.0"}),
    )
}

/// Manage devices lists each phone with its status; a pairing is kept
/// once, moved only by the phone itself and never onto another's id, and
/// forgotten.
#[test]
fn pairings_are_listed_kept_moved_and_forgotten() {
    let mut s = fresh();
    keep_paired(&mut s, phone("a", "Pixel"), "https://bt.example/a");
    s.misses.insert("a".into(), 1);
    keep_paired(&mut s, phone("a", "Pixel 9"), "");
    assert_eq!(s.devices.len(), 1, "paired again: once");
    assert!(s.misses.is_empty());
    assert_eq!(s.urls["a"], "https://bt.example/a");
    keep_paired(&mut s, phone("b", "iPhone"), "https://bt.example/b");

    let list: serde_json::Value = serde_json::from_str(&devices_json_of(&s.devices)).unwrap();
    assert_eq!(list[0]["endPointId"], "a");
    assert_eq!(list[0]["deviceName"], "Pixel 9");
    assert_eq!(list[0]["connectionStatus"], s.devices[0].connection_status);

    // A status set: what it was; an unknown phone has none.
    assert_eq!(
        set_status_in(&mut s.devices, "a", bt::STATUS_LOCKED),
        Some(bt::STATUS_CONNECTED),
        "a phone paired is connected"
    );
    assert_eq!(s.devices[0].connection_status, bt::STATUS_LOCKED);
    assert_eq!(set_status_in(&mut s.devices, "zz", bt::STATUS_LOCKED), None);
    assert_eq!(lock_status(true), bt::STATUS_LOCKED);
    assert_eq!(lock_status(false), bt::STATUS_CONNECTED);

    // Moved to its new id, with the details it sent; not onto b's.
    let details = serde_json::json!({"deviceName": "Pixel 10", "clientType": "android", "clientVersion": "2.0"});
    assert!(move_pairing(&mut s.devices, "a", "a2", Some(&details)));
    assert_eq!(s.devices[0].end_point_id, "a2");
    assert_eq!(s.devices[0].device_name, "Pixel 10");
    assert!(move_pairing(&mut s.devices, "a2", "a3", None));
    assert_eq!(s.devices[0].device_name, "Pixel 10");
    assert!(!move_pairing(&mut s.devices, "a3", "b", None), "b's id");
    assert!(!move_pairing(&mut s.devices, "nobody", "c", None));
    assert!(move_pairing(&mut s.devices, "b", "b", None), "the same id");

    // Forgotten, with its misses.
    s.misses.insert("b".into(), 1);
    assert!(forget_in(&mut s, "b"));
    assert!(!s.misses.contains_key("b"));
    assert!(!forget_in(&mut s, "b"));
    assert_eq!(s.devices.len(), 1);
}

/// A connected phone that misses twice in a row is lost; an answer in
/// between starts the count again.
#[test]
fn two_missed_keep_alives_lose_a_phone() {
    let mut s = fresh();
    assert_eq!(keep_alive(&mut s, "a", false), KeepAlive::Missed);
    assert_eq!(keep_alive(&mut s, "a", true), KeepAlive::Alive);
    assert!(s.misses.is_empty());
    assert_eq!(keep_alive(&mut s, "a", false), KeepAlive::Missed);
    assert_eq!(keep_alive(&mut s, "a", false), KeepAlive::Lost);
    assert!(s.misses.is_empty(), "counted again from none");
    assert_eq!(lost_status(true), bt::STATUS_LOCKED);
    assert_eq!(lost_status(false), bt::STATUS_PAIRED_NOT_CONNECTED);
}

/// What goes to a phone and what comes back: its target and whether it
/// answers; an OK answer, or what it said; the salt answers; a phone that
/// no longer knows this PC; the user's answer to pairing.
#[test]
fn commands_and_answers() {
    let d = outgoing_details(serde_json::json!({"salt": [1]}), "a", command::KEEP_ALIVE);
    assert_eq!(d["targetEndpointId"], "a");
    assert_eq!(d["companionResponseRequired"], true);
    assert_eq!(d["salt"], serde_json::json!([1]));
    let d = outgoing_details(serde_json::json!({}), "a", command::UNPAIR);
    assert_eq!(d["companionResponseRequired"], false);
    assert_eq!(
        outgoing_details(serde_json::json!({}), "a", command::UNLOCK)["companionResponseRequired"],
        true
    );

    let ok = serde_json::json!({"statusCode": bt::STATUS_OK, "x": 1});
    assert_eq!(response_result(ok.clone()), Ok(ok));
    let no = serde_json::json!({"statusCode": bt::STATUS_ERROR, "errorCode": "NotPaired"});
    let err = response_result(no).unwrap_err();
    assert!(not_paired_answer(&err), "{err}");
    assert!(!not_paired_answer("no response"));
    assert!(response_result(serde_json::json!({})).is_err());

    // The salt made at run time, not a fixed value (CodeQL).
    let heard = (std::process::id() % 60_000) as u16 + 1;
    assert_eq!(
        salt_answer(heard, None),
        serde_json::json!({"salt": [heard]})
    );
    assert_eq!(
        salt_answer(heard, Some("NOT_IN_PROXIMITY")),
        serde_json::json!({"salt": [heard], "errorCode": "NOT_IN_PROXIMITY"})
    );

    assert_eq!(pair_outcome::<(), ()>(Ok(Ok(true))), None);
    assert_eq!(
        pair_outcome::<(), ()>(Ok(Ok(false))),
        Some(bt::REJECTED_BY_USER)
    );
    assert_eq!(
        pair_outcome::<(), ()>(Ok(Err(()))),
        Some(bt::REJECTED_BY_USER)
    );
    assert_eq!(
        pair_outcome::<(), ()>(Err(())),
        Some(bt::REJECTED_BY_TIMEOUT)
    );
}
