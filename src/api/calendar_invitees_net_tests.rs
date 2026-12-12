//! A meeting's invitees from your calendar, against the local test server.

use super::*;
use crate::test_support::MockServer;
use serde_json::json;

const GRAPH: &str = "https://graph.microsoft.com/v1.0";

#[tokio::test]
async fn a_meetings_invitees_come_from_your_calendar() {
    let server = MockServer::start();
    let client = server.sign_in();
    let uid = "040000008200E00074C5B7101A82E0080000000012345";
    server.json(
        "GET",
        &format!("{GRAPH}/me/events?"),
        200,
        json!({"value": [{
            "organizer": {"emailAddress": {"address": "org@example.test", "name": "Org"}},
            "attendees": [
                {"emailAddress": {"name": "Ann", "address": "ann@example.test"},
                 "type": "required", "status": {"response": "accepted"}},
                {"emailAddress": {"name": "Room 4", "address": "room4@example.test"},
                 "type": "resource", "status": {"response": "none"}},
            ],
        }]}),
    );
    let (organizer, people) = meeting_invitees(&client, uid).await.unwrap().unwrap();
    assert_eq!(organizer, "org@example.test");
    assert_eq!(people.len(), 2);
    assert_eq!(
        (
            people[0].name.as_str(),
            people[0].kind.as_str(),
            people[0].response.as_str()
        ),
        ("Ann", "required", "accepted")
    );
    assert_eq!(people[1].address, "room4@example.test");
    let r = &server.requests_to(&format!("{GRAPH}/me/events?"))[0];
    assert_eq!(
        r.query("$filter").as_deref(),
        Some(format!("iCalUId eq '{uid}'").as_str())
    );
    assert_eq!(r.query("$top").as_deref(), Some("1"));

    // Not in your calendar: none.
    server.json(
        "GET",
        &format!("{GRAPH}/me/events?"),
        200,
        json!({"value": []}),
    );
    assert!(meeting_invitees(&client, uid).await.unwrap().is_none());
    // Not an iCalUId: nothing asked.
    let before = server.requests().len();
    assert!(meeting_invitees(&client, "bad\nuid").await.is_err());
    assert_eq!(server.requests().len(), before);
}
