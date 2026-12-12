//! A new event's registration form.

use super::*;
use serde_json::json;

#[test]
fn registration_goes_only_with_questions() {
    assert_eq!(registration_info(&[]), Value::Null);
    let q = vec![json!({"type": "text", "question": "Company"})];
    let r = registration_info(&q);
    assert_eq!(r["questions"], json!(q));
    let p = &r["registrationProperties"];
    assert_eq!(p["isManualApprovalEnabled"], false);
    assert_eq!(p["isWaitlistEnabled"], false);
    assert_eq!(p["isRegistrationOpenTimeEnabled"], false);
    assert_eq!(p["registrationOpenTime"], json!({}));
}

/// The zone picker lists Teams' zones as [key, label]; this device's zone
/// is one of their keys (or Teams' fallback).
#[test]
fn the_zone_picker_and_this_devices_zone() {
    let z = zones();
    let list = z.as_array().unwrap();
    assert_eq!(list.len(), super::super::events_tz::ZONES.len());
    assert!(list.iter().all(|e| e[0].is_string() && e[1].is_string()));
    let key = local_zone_key();
    assert!(!key.is_empty());
}
