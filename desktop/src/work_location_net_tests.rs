//! Teams' automatic work location for a network (`process`) against the
//! engine's local HTTPS test server (teams_cli::test_support): the office
//! networks' list, kept a day; a listed Wi-Fi reported (checked in), or
//! only looked up while the switch was never set; check-outs only with
//! your consent; nothing on an empty list or offline.

use super::*;
use serde_json::json;
use teams_cli::test_support::{MockServer, Reply, signed_in_config};

const LOC: &str = "https://loc.teams.microsoft.com/amer";

/// Held by the tests that install or raise banners on the process-wide
/// sink ([`SINK`]), so one's banners don't reach another's.
pub(super) static SINK_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const UPS: &str = "https://presence.teams.microsoft.com";

/// A server with the location service, its office networks `list`, a
/// check-in naming Building 1 and a look-up naming it too.
fn located(list: &[&str]) -> MockServer {
    let server = MockServer::start();
    let mut cfg = signed_in_config();
    let mut gtms = cfg.get_region_gtms().unwrap();
    gtms["iC3LocationService"] = json!(format!("{LOC}/"));
    cfg.set_region_gtms(gtms);
    server.sign_in_with(cfg);
    server.mint_tokens();
    server.json(
        "GET",
        &format!("{LOC}/v1/me/ssid-allowlist"),
        200,
        json!({ "SSIDList": list }),
    );
    let building = json!({"placeId": "b1", "name": "Building 1"});
    server.json(
        "PUT",
        &format!("{LOC}/v1/me/endpoints/"),
        200,
        building.clone(),
    );
    server.json("GET", &format!("{LOC}/v1/me/endpoints/"), 200, building);
    server
}

fn wifi(ssid: &str) -> Network {
    Network::Wifi(ssid.into(), "f4:92:bf:78:c4:67".into())
}

#[tokio::test]
async fn offline_does_nothing() {
    let server = located(&["Office"]);
    let mut allow = None;
    assert_eq!(
        process(Mode::On, &Network::Offline, &mut allow)
            .await
            .unwrap(),
        "offline"
    );
    assert!(allow.is_none());
    assert!(server.requests().iter().all(|r| !r.url.starts_with(LOC)));
}

/// A listed office Wi-Fi checks you in (its access point, and its name),
/// and the list is read once a day, not for every change.
#[tokio::test]
async fn an_office_wifi_checks_you_in() {
    let server = located(&["Office"]);
    let mut allow = None;
    let r = process(Mode::On, &wifi("Office"), &mut allow)
        .await
        .unwrap();
    assert!(r.contains("Building 1"), "{r}");
    let put: Vec<_> = server
        .requests_to(&format!("{LOC}/v1/me/endpoints/"))
        .into_iter()
        .filter(|r| r.method == "PUT")
        .collect();
    assert_eq!(put.len(), 1);
    assert!(put[0].url.ends_with("/location/network"), "{}", put[0].url);
    let body = put[0].json();
    assert_eq!(body["bssid"], "f4:92:bf:78:c4:67");
    assert_eq!(body["ssid"], "Office");
    assert_eq!(body["shouldUpdate"], true);
    assert_eq!(put[0].header("x-ms-client-os"), Some("linux"));

    process(Mode::On, &wifi("Office"), &mut allow)
        .await
        .unwrap();
    assert_eq!(
        server
            .requests_to(&format!("{LOC}/v1/me/ssid-allowlist"))
            .len(),
        1,
        "the list is kept"
    );
}

/// While your switch was never set, a listed Wi-Fi is only looked up (no
/// check-in) for Teams' first-run banner.
#[tokio::test]
async fn before_you_choose_the_network_is_only_looked_up() {
    let server = located(&["Office"]);
    let mut allow = None;
    // Teams' first-run banner names the building.
    let banners = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let r = {
        let _sink = SINK_LOCK.lock().await;
        let seen = banners.clone();
        *SINK.lock().unwrap() = Some(Box::new(move |kind, data| {
            seen.lock().unwrap().push((kind.to_string(), data));
        }));
        let r = process(Mode::Ask, &wifi("Office"), &mut allow).await;
        *SINK.lock().unwrap() = None;
        r.unwrap()
    };
    assert!(r.starts_with("first run: "), "{r}");
    assert!(r.contains("b1"), "{r}");
    assert_eq!(
        *banners.lock().unwrap(),
        [(
            "firstRun".to_string(),
            json!({"building": "Building 1", "placeId": "b1"})
        )]
    );
    let asked = server.requests_to(&format!("{LOC}/v1/me/endpoints/"));
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].method, "GET");
    assert_eq!(
        asked[0].query("bssid").as_deref(),
        Some("f4:92:bf:78:c4:67")
    );
    assert_eq!(asked[0].query("ssid").as_deref(), Some("Office"));
}

/// Leaving the office network checks out only with your consent, and
/// only when your work location came from a check-in: not opted in, no
/// work location, or one you set yourself, and nothing is removed.
#[tokio::test]
async fn check_outs_need_consent_and_a_check_in() {
    let server = located(&["Office"]);
    server.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([]),
    );
    let mut allow = None;
    assert_eq!(
        process(Mode::Ask, &Network::Wired, &mut allow)
            .await
            .unwrap(),
        "WIRED_CONNECTION: not opted in"
    );
    assert_eq!(
        process(Mode::On, &wifi("Cafe"), &mut allow).await.unwrap(),
        "SSID_MISMATCH: no work location"
    );
    // A hidden network is never on the list.
    let r = process(Mode::On, &wifi(""), &mut allow).await.unwrap();
    assert_eq!(r, "nothing to do (Wi-Fi, 1 office networks)");
    assert!(
        server
            .requests_to(&format!("{LOC}/v1/me/endpoints/"))
            .is_empty(),
        "nothing reported or removed"
    );
    // A work location you set yourself isn't checked out.
    let manual = located(&["Office"]);
    manual.json(
        "POST",
        &format!("{UPS}/v1/presence/getpresence/"),
        200,
        json!([{"mri": format!("8:orgid:{}", teams_cli::test_support::ME_OID), "presence": {
            "availability": "Available",
            "workLocation": {"location": "Office", "locationSource": "Manual",
                             "approximateDetails": {"name": "b1"}}}}]),
    );
    let mut allow = None;
    assert_eq!(
        process(Mode::On, &wifi("Cafe"), &mut allow).await.unwrap(),
        "SSID_MISMATCH: work location not from a check-in"
    );
    assert!(
        manual
            .requests_to(&format!("{LOC}/v1/me/endpoints/"))
            .is_empty(),
        "not checked out"
    );
}

/// An empty office list (Teams unsubscribes) does nothing; a list that
/// can't be read fails the change (tried again later).
#[tokio::test]
async fn no_office_networks_or_no_list() {
    let _server = located(&[]);
    let mut allow = None;
    assert_eq!(
        process(Mode::On, &Network::Wired, &mut allow)
            .await
            .unwrap(),
        "nothing to do (wired, 0 office networks)"
    );

    let server = MockServer::start();
    let mut cfg = signed_in_config();
    let mut gtms = cfg.get_region_gtms().unwrap();
    gtms["iC3LocationService"] = json!(format!("{LOC}/"));
    cfg.set_region_gtms(gtms);
    server.sign_in_with(cfg);
    server.mint_tokens();
    server.on("GET", &format!("{LOC}/v1/me/ssid-allowlist"), |_| {
        Reply::text(503, "busy")
    });
    let mut allow = None;
    let e = process(Mode::On, &wifi("Office"), &mut allow)
        .await
        .unwrap_err();
    assert!(e.to_string().contains("HTTP 503"), "{e:#}");
    assert!(allow.is_none());
}
