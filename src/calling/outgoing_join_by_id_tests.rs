//! Join with an ID (`resolve_meeting_id`) and a breakout room's kept main
//! meeting conversation (`keep_conversation`) against the local test
//! server, with a Trouter endpoint for this thread: the meeting an ID and
//! passcode stand for (its thread, organizer and subject, the probe left
//! again), or joined by its meetingData while its lobby names no thread;
//! and the main meeting's conversation joined again without a call.

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};
use serde_json::json;

const EPCONV: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/epconv";
const CONV: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/kept-1";
const SURL: &str = "https://pub-ent-usea-01-t.trouter.teams.microsoft.com/v4/f/abc/";

/// A signed-in account whose region names the conversation service, and a
/// connected Trouter endpoint on this thread.
fn connected(server: &MockServer) {
    let mut c = signed_in_config();
    c.set_region_gtms(json!({
        "chatService": "https://amer.ng.msg.teams.microsoft.com",
        "middleTier": "https://teams.microsoft.com/api/mt/amer",
        "calling_conversationServiceUrl": EPCONV,
    }));
    server.sign_in_with(c);
    crate::trouter::test_endpoint::set(Some((SURL.into(), "epid-1".into())));
}

struct NoEndpoint;
impl Drop for NoEndpoint {
    fn drop(&mut self) {
        crate::trouter::test_endpoint::set(None);
    }
}

#[tokio::test]
async fn a_meeting_id_resolves_to_its_meeting() {
    let _clear = NoEndpoint;
    let server = MockServer::start();
    connected(&server);
    let leave = format!("{CONV}/leave");
    let org = "aaaaaaaa-0000-0000-0000-000000000011";
    let ten = "aaaaaaaa-0000-0000-0000-000000000012";
    server.json(
        "POST",
        EPCONV,
        201,
        json!({
            "conversationController": CONV,
            "subject": "Weekly sync",
            "links": { "leave": leave },
            "meetingInfo": { "organizerId": org, "tenantId": ten },
            "groupChat": { "threadId": "19:meeting_Qnk=@thread.v2" }
        }),
    );
    server.on("DELETE", &leave, |_| Reply::status(204));
    let (link, subject) = resolve_meeting_id(" 123 456 ", "p w").await.unwrap();
    assert_eq!(subject, "Weekly sync");
    assert_eq!(link.thread_id, "19:meeting_Qnk=@thread.v2");
    assert_eq!(link.message_id, "0");
    assert_eq!(link.organizer_id.as_deref(), Some(org));
    assert_eq!(link.tenant_id.as_deref(), Some(ten));
    assert!(link.meeting_data.is_none());
    let sent = server.requests_to(EPCONV)[0].json();
    assert_eq!(sent["meetingData"]["meetingCode"], "123456");
    assert_eq!(sent["meetingData"]["passcode"], "pw");
    // Its callbacks go to this call's own tag under our endpoint.
    assert!(sent.to_string().contains(SURL), "{sent}");
    assert_eq!(server.requests_to(&leave).len(), 1, "the probe is left");
}

/// Joined with an ID before the push channel has connected (OST just
/// started): the join waits for it and goes on once it's there, its
/// callbacks under that endpoint (TASK-0803).
#[tokio::test]
async fn a_join_by_id_before_the_push_channel_connects_goes_on_once_it_does() {
    let _clear = NoEndpoint;
    let server = MockServer::start();
    connected(&server);
    // Not connected yet.
    crate::trouter::test_endpoint::set(None);
    let leave = format!("{CONV}/leave");
    server.json(
        "POST",
        EPCONV,
        201,
        json!({
            "conversationController": CONV,
            "subject": "Weekly sync",
            "links": { "leave": leave },
            "groupChat": { "threadId": "19:meeting_Qnk=@thread.v2" }
        }),
    );
    server.on("DELETE", &leave, |_| Reply::status(204));
    let connects = tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        crate::trouter::test_endpoint::set(Some((SURL.into(), "epid-1".into())));
    });
    let started = std::time::Instant::now();
    let (link, subject) = resolve_meeting_id("123456", "pw").await.unwrap();
    connects.await.unwrap();
    assert!(started.elapsed() >= std::time::Duration::from_millis(100));
    assert_eq!(subject, "Weekly sync");
    assert_eq!(link.thread_id, "19:meeting_Qnk=@thread.v2");
    let sent = server.requests_to(EPCONV);
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0].json().to_string().contains(SURL),
        "{}",
        sent[0].json()
    );
}

#[tokio::test]
async fn a_meeting_held_in_its_lobby_is_joined_by_its_id() {
    let _clear = NoEndpoint;
    let server = MockServer::start();
    connected(&server);
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let (link, subject) = resolve_meeting_id("987", "x").await.unwrap();
    assert_eq!(subject, "");
    assert!(link.thread_id.is_empty());
    assert_eq!(link, MeetingLink::by_code("987", "x"));
}

#[tokio::test]
async fn the_main_meetings_conversation_is_kept_without_a_call() {
    let _clear = NoEndpoint;
    let server = MockServer::start();
    connected(&server);
    let leave = format!("{CONV}/leave");
    server.json("POST", CONV, 200, json!({ "links": { "leave": leave } }));
    let link = MeetingLink {
        thread_id: "19:meeting_main@thread.v2".into(),
        message_id: "0".into(),
        organizer_id: Some("o1".into()),
        tenant_id: Some("t1".into()),
        meeting_data: None,
    };
    let join = "https://teams.microsoft.com/l/meetup-join/main";
    let kept = keep_conversation(join, &link, CONV).await.unwrap();
    assert_eq!(kept.join_url, join);
    assert_eq!(kept.link, link);
    assert_eq!(kept.controller, CONV);
    assert_eq!(kept.leave_link.as_deref(), Some(leave.as_str()));
    assert!(!kept.call_tag().is_empty());
    assert_eq!(kept.me["endpointId"], "epid-1");
    assert_eq!(kept.me["participantId"], kept.participant_id.as_str());
    assert_eq!(
        kept.me["id"],
        format!("8:orgid:{}", crate::test_support::ME_OID)
    );
    let body = server.requests_to(CONV)[0].json();
    assert_eq!(
        body["meetingInfo"],
        json!({ "tenantId": "t1", "organizerId": "o1" })
    );
    assert!(
        body.to_string()
            .contains(&format!("{SURL}x{}/", kept.call_tag())),
        "callbacks under the kept call's own tag: {body}"
    );
}
