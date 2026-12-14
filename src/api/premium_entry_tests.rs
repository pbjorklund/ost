//! Teams Premium's pill and menu row for the licences, policies and ECS
//! settings the other tests don't reach: a Premium licence, a trial
//! licence without management, the lazy eligibility check, a policy that
//! turns trials off, a promotion not started yet, and how long a first
//! view counts.

use super::*;

const END: &str = "2027-01-15T01:42:45.9200065Z";

fn at(iso: &str) -> jiff::Timestamp {
    crate::clock::parse_instant(iso).unwrap()
}

/// ost-test1's ECS premium settings (2026-11-27): the promotion ended
/// 2026-05-10.
fn ecs() -> EntryConfig {
    EntryConfig::from_ecs(&serde_json::json!({
        "enableDtbPolicyCheck": true,
        "enableTeamsPremiumGlobalEntry": true,
        "enableTeamsPremiumLicensedBenefitsGlobal": true,
        "premiumTitleBarConfig": {"postTrialPromoDurationInDays": 14, "promoDurationInDays": 14, "promoEndDate": "2026-05-10T07:00:00Z"}
    }))
}

fn eligible() -> Trial {
    Trial::from_eligibility(200, &serde_json::json!({})).unwrap()
}

fn active() -> Trial {
    Trial::from_entity(
        200,
        &serde_json::json!({"lowFrictionEntityDetails": {"state": 1, "endDate": END}}),
    )
    .unwrap()
}

/// `entry` on 2026-11-27 (UTC) with the device's marks `marks`.
fn on_the_27th(
    trial: Option<&Trial>,
    policy: &str,
    licence: (bool, bool),
    cfg: &EntryConfig,
    marks: &EntryMarks,
) -> Entry {
    entry(
        trial,
        policy,
        licence.0,
        licence.1,
        cfg,
        marks,
        at("2026-11-27T12:00:00Z"),
        &jiff::tz::TimeZone::UTC,
    )
}

#[test]
fn a_premium_licence_has_only_the_benefits_row() {
    // (Teams doesn't ask about a trial for a licence that isn't one.)
    let e = on_the_27th(
        Some(&eligible()),
        "ENABLED",
        (true, false),
        &ecs(),
        &EntryMarks::default(),
    );
    assert_eq!((e.pill, e.menu), (None, None));
    assert!(e.benefits_row);
    assert_eq!(e.marks, EntryMarks::default());
    // Without ECS's licensed benefits: not even that.
    let mut cfg = ecs();
    cfg.licensed_benefits = false;
    let e = on_the_27th(None, "ENABLED", (true, false), &cfg, &EntryMarks::default());
    assert!(!e.benefits_row);
}

#[test]
fn a_trial_licence_without_premium_management_shows_nothing() {
    let e = on_the_27th(
        Some(&active()),
        "ENABLED",
        (false, true),
        &ecs(),
        &EntryMarks::default(),
    );
    assert_eq!((e.pill, e.menu, e.benefits_row), (None, None, false));
}

#[test]
fn the_lazy_check_offers_premium_without_asking_when_the_policy_allows() {
    let mut cfg = ecs();
    cfg.lazy_check = true;
    cfg.promo_end = Some("2026-12-31T00:00:00Z".into());
    // The policy allows trials: "Get Premium" and Unlock, no trial asked.
    let e = on_the_27th(
        None,
        "ENABLED",
        (false, false),
        &cfg,
        &EntryMarks::default(),
    );
    assert_eq!(e.pill, Some(Pill::PreTrial));
    assert_eq!(e.menu, Some(MenuRow::Unlock));
    assert!(e.marks.first_view_pre.is_some(), "the first view is kept");
    // The policy unknown while Teams checks it: nothing yet.
    let e = on_the_27th(None, "", (false, false), &cfg, &EntryMarks::default());
    assert_eq!((e.pill, e.menu), (None, None));
    // Without the policy check, unknown is enough.
    cfg.policy_check = false;
    let e = on_the_27th(None, "", (false, false), &cfg, &EntryMarks::default());
    assert_eq!(e.pill, Some(Pill::PreTrial));
    // A Premium manager isn't offered the trial.
    cfg.policy_check = true;
    let e = on_the_27th(None, "ENABLED", (true, true), &cfg, &EntryMarks::default());
    assert_eq!((e.pill, e.menu), (None, None));
}

#[test]
fn trials_turned_off_by_policy_offer_a_licence_when_ecs_says_so() {
    let mut cfg = ecs();
    cfg.policy_disabled_entry = true;
    let e = on_the_27th(
        Some(&eligible()),
        "DISABLED",
        (false, false),
        &cfg,
        &EntryMarks::default(),
    );
    assert_eq!(e.pill, None);
    assert_eq!(e.menu, Some(MenuRow::Get));
}

#[test]
fn a_promotion_not_started_yet_shows_no_pill() {
    let mut cfg = ecs();
    cfg.promo_start = Some("2027-01-01T00:00:00Z".into());
    cfg.promo_end = Some("2027-02-01T00:00:00Z".into());
    let e = on_the_27th(
        Some(&eligible()),
        "ENABLED",
        (false, false),
        &cfg,
        &EntryMarks::default(),
    );
    assert_eq!(e.pill, None);
    assert_eq!(e.menu, Some(MenuRow::Unlock));
    // Once it has: "Get Premium".
    cfg.promo_start = Some("2026-11-01T00:00:00Z".into());
    let e = on_the_27th(
        Some(&eligible()),
        "ENABLED",
        (false, false),
        &cfg,
        &EntryMarks::default(),
    );
    assert_eq!(e.pill, Some(Pill::PreTrial));
}

#[test]
fn the_pill_shows_for_so_many_days_from_its_first_view() {
    // A promotion by days from the first view (no end date).
    let mut cfg = ecs();
    cfg.promo_end = None;
    cfg.post_trial_promo_days = None;
    let marks = |first: &str| EntryMarks {
        first_view_pre: Some(first.into()),
        ..Default::default()
    };
    let trial = eligible();
    // First seen a week ago: still showing, its first view kept.
    let e = on_the_27th(
        Some(&trial),
        "ENABLED",
        (false, false),
        &cfg,
        &marks("2026-11-20T09:00:00Z"),
    );
    assert_eq!(e.pill, Some(Pill::PreTrial));
    assert_eq!(
        e.marks.first_view_pre.as_deref(),
        Some("2026-11-20T09:00:00Z")
    );
    // First seen 26 days ago: over.
    let e = on_the_27th(
        Some(&trial),
        "ENABLED",
        (false, false),
        &cfg,
        &marks("2026-11-01T09:00:00Z"),
    );
    assert_eq!(e.pill, None);
    // A first view after today (a clock set back): not counted as seen.
    let e = on_the_27th(
        Some(&trial),
        "ENABLED",
        (false, false),
        &cfg,
        &marks("2026-12-01T09:00:00Z"),
    );
    assert_eq!(e.pill, None);
}

#[test]
fn a_kept_trial_end_isnt_replaced_while_days_are_left() {
    let marks = EntryMarks {
        trial_end: Some("2027-01-15T00:00:00Z".into()),
        ..Default::default()
    };
    let e = entry(
        Some(&active()),
        "ENABLED",
        true,
        true,
        &ecs(),
        &marks,
        at("2026-11-16T02:00:00Z"),
        &jiff::tz::TimeZone::UTC,
    );
    assert_eq!(e.pill, Some(Pill::DaysLeft(60)));
    assert_eq!(e.menu, Some(MenuRow::Benefits));
    assert_eq!(e.marks.trial_end, marks.trial_end);
}
