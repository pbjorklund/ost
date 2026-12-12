//! A new event in another of your calendars (the form's calendar picker),
//! against the local test server.

use super::*;
use crate::test_support::{self as ts, MockServer};
use serde_json::json;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

#[tokio::test]
async fn an_event_in_another_calendar_goes_to_graph() {
    let server = MockServer::start();
    server.mint_tokens();
    let client = server.sign_in();
    server.json(
        "POST",
        &format!("{GRAPH}/me/calendars/"),
        201,
        json!({"id": "EV1", "subject": "Plan"}),
    );
    let form = MeetingForm {
        subject: "Plan".into(),
        start: "2026-12-01T10:00:00-05:00".into(),
        end: "2026-12-01T10:30:00-05:00".into(),
        time_zone: "EasternSt".into(),
        calendar_id: "AAMk-cal_2".into(),
        ..Default::default()
    };
    let me = Me {
        name: "Test User".into(),
        mail: "test.user@example.test".into(),
        mri: format!("8:orgid:{}", ts::ME_OID),
    };
    let v = schedule(&client, &form, &me).await.unwrap();
    assert_eq!(v["id"], "EV1");
    let sent: Vec<_> = server
        .requests_to(&format!("{GRAPH}/me/calendars/"))
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].url.contains("/events"), "{}", sent[0].url);
    assert_eq!(sent[0].json()["subject"], "Plan");
    // Not the middle tier.
    assert!(
        server
            .requests_to("https://teams.microsoft.com/api/mt/")
            .iter()
            .all(|r| r.method != "POST")
    );
}
