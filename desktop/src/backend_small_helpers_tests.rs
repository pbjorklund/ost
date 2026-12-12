//! Small backend helpers: your presence for the header, the policy's
//! refusal of the signed-in account, the system's zone, Edge on the PATH.

use super::*;

#[test]
fn your_presence_goes_to_the_header_as_json() {
    let p = teams_cli::api::presence::UserPresence {
        mri: "8:orgid:me".into(),
        availability: "Busy".into(),
        activity: "InACall".into(),
        note_html: String::new(),
        note_text: String::new(),
        note_pinned: false,
        note_expiry: String::new(),
        forced_until: String::new(),
        work_location: String::new(),
        work_location_source: String::new(),
        work_location_building: String::new(),
        work_location_building_id: String::new(),
        last_active: "2026-12-11T10:00:00Z".into(),
        out_of_office: true,
        focus: false,
    };
    let v: serde_json::Value = serde_json::from_str(&my_presence_json(&p)).unwrap();
    assert_eq!(v["availability"], "Busy");
    assert_eq!(v["activity"], "InACall");
    assert_eq!(v["outOfOffice"], true);
    assert_eq!(v["focus"], false);
    assert_eq!(v["lastActive"], "2026-12-11T10:00:00Z");
}

#[test]
fn a_signed_in_work_account_is_refused_only_by_policy() {
    let server = teams_cli::test_support::MockServer::start();
    let _c = server.sign_in();
    // The default policy lets a work account in.
    assert_eq!(account_policy_refusal(), None);
}

#[test]
fn the_systems_zone_and_edge_are_found_or_not() {
    let tz = system_time_zone();
    assert!(!tz.is_empty() && !tz.starts_with(':'), "{tz}");
    // (Edge isn't on a build box's PATH; when it is, it's one of its names.)
    if let Some(e) = edge_command() {
        assert!(e.starts_with("microsoft-edge"), "{e}");
    }
}
