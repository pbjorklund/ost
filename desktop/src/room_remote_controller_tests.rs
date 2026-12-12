//! Control Room System's side of the room remote against the engine's
//! test server: a session started with the room's account, the room's
//! acceptance, pairing with the beacon's salt, commands and the room's
//! updates over the session's links, and ending it.

use super::*;
use serde_json::json;
use teams_cli::test_support::{MockServer, Reply, Request};

const BROADCAST: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/x/broadcast-1";
const SESSION: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/x/session-1";
const ROOM: &str = "28:ble-remote-room@example.test";

/// The posts sent to `url` so far.
fn posts(server: &MockServer, url: &str) -> Vec<Request> {
    server
        .requests_to(url)
        .into_iter()
        .filter(|r| r.method == "POST")
        .collect()
}

/// Waits (real time, up to 10 s) until `url` has had `n` posts; the last.
async fn nth_post(server: &MockServer, url: &str, n: usize) -> Request {
    for _ in 0..1000 {
        let p = posts(server, url);
        if p.len() >= n {
            return p[n - 1].clone();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no post {n} to {url}");
}

/// The room's response to a command (`cause`: the command's cause id).
fn response(cause: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut details = json!({"requestCauseId": cause, "statusCode": 200});
    if let (Some(d), Some(e)) = (details.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            d.insert(k.clone(), v.clone());
        }
    }
    json!({"registrationId": "room-ep", "command": "response", "commandDetails": details})
}

fn cause_of(r: &Request) -> String {
    r.json()["debugContent"]["causeId"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

// One test: the controller's state is process-wide.
#[tokio::test]
async fn the_controller_pairs_sends_commands_takes_updates_and_ends() {
    // (The beacon scan's counts are process-wide: room_ble's count test
    // waits.)
    let _scans = crate::room_ble::SCANS_LOCK.lock().await;
    let server = MockServer::start();
    let _client = server.sign_in();
    teams_cli::trouter::test_endpoint::set(Some((
        "https://trouter.test/surl/".into(),
        "epid-1".into(),
    )));
    server.json(
        "POST",
        rr::SESSIONS_URL,
        201,
        json!({"links": {"outgoingSession": "https://api.flightproxy.teams.microsoft.com/api/v2/ep/x/out-1"}}),
    );
    server.json("POST", BROADCAST, 200, json!({}));
    server.json("DELETE", SESSION, 200, json!({}));

    let generation = {
        let mut r = remote();
        r.generation += 1;
        r.room_name = "Room".into();
        r.generation
    };
    // (The room's beacon is heard from here on.)
    crate::room_ble::hear_room_for_tests(teams_cli::api::rooms::Beacon {
        mri: ROOM.into(),
        rssi: -40,
        code: Some(4242),
        adjacent: true,
    });

    let connecting = connect(ROOM.into(), "19:meeting@thread.v2".into(), generation);
    let room = async {
        // The session goes to the room's account.
        let start = nth_post(&server, rr::SESSIONS_URL, 1).await;
        assert!(start.json().to_string().contains(ROOM), "{}", start.json());
        // The room accepts, with its links.
        controller_message(
            "/x/acceptance",
            json!({"registrationId": "room-ep",
                   "sessionAcceptanceResponse": {"links": {"broadcast": BROADCAST, "session": SESSION}}}),
        )
        .await;
        // Pairing carries the beacon's salt; the room answers with its
        // controls and name.
        let pair = nth_post(&server, BROADCAST, 1).await;
        let body = pair.json();
        assert_eq!(body["command"], command::PAIR);
        assert_eq!(body["commandDetails"]["salt"], json!([4242]));
        assert_eq!(body["commandDetails"]["targetEndpointId"], "room-ep");
        controller_message(
            "/x/receive",
            response(
                &cause_of(&pair),
                json!({"supportedCapabilities": {"mediaControls": ["toggleMute"]},
                       "initialState": {"toggleMute": true},
                       "roomEndpointInfo": {"userDisplayName": "Room 4"}}),
            ),
        )
        .await;
    };
    let (paired, ()) = tokio::join!(connecting, room);
    assert_eq!(paired, Ok(()));
    {
        let r = remote();
        assert_eq!(r.room_endpoint, "room-ep");
        assert_eq!(r.broadcast, BROADCAST);
        assert_eq!(r.outgoing, SESSION);
        assert_eq!(r.room_name, "Room 4");
        assert!(r.caps.mute);
        assert!(r.state.muted);
    }

    // A command and its response.
    let sending = command_to_room(command::LEAVE_MEETING, json!({"conversationId": "19:m"}));
    let answering = async {
        let sent = nth_post(&server, BROADCAST, 2).await;
        assert_eq!(sent.json()["command"], command::LEAVE_MEETING);
        controller_message("/x/receive", response(&cause_of(&sent), json!({}))).await;
    };
    let (reply, ()) = tokio::join!(sending, answering);
    assert_eq!(reply.unwrap()["statusCode"], 200);

    // The room's updates: merged into its state and controls, each
    // answered with a response.
    let update = |name: &str, details: serde_json::Value| {
        json!({"registrationId": "room-ep", "command": name, "commandDetails": details,
               "debugContent": {"causeId": format!("c-{name}")}})
    };
    controller_message(
        "/x/receive",
        update(command::STATE_UPDATE, json!({"toggleCamera": true})),
    )
    .await;
    assert!(remote().state.camera);
    assert!(remote().state.muted, "the rest kept");
    controller_message(
        "/x/receive",
        update(
            command::CAPABILITY_UPDATE,
            json!({"mediaControls": ["toggleCamera"]}),
        ),
    )
    .await;
    controller_message("/x/receive", update(command::UNPAIR, json!({}))).await;
    let answers: Vec<serde_json::Value> = posts(&server, BROADCAST)
        .iter()
        .skip(2)
        .map(|r| r.json())
        .collect();
    assert_eq!(answers.len(), 3);
    assert!(answers.iter().all(|a| a["command"] == command::RESPONSE));
    assert_eq!(
        answers[0]["commandDetails"]["requestCauseId"],
        "c-stateUpdate"
    );
    // Something that isn't a message is dropped; a response nobody waits
    // for goes nowhere.
    controller_message("/x/receive", json!("not a message")).await;
    controller_message("/x/receive", response("nobody", json!({}))).await;
    assert_eq!(posts(&server, BROADCAST).len(), 5);

    // A command the room refuses, or one that can't be sent, has no reply.
    server.on("POST", BROADCAST, |_| Reply::status(500));
    assert!(
        command_to_room(command::LEAVE_MEETING, json!({}))
            .await
            .is_none()
    );
    assert!(remote().waiting.is_empty());

    // Ending: DELETE on the session; the links go.
    end_session(generation).await;
    let ends: Vec<Request> = server
        .requests_to(SESSION)
        .into_iter()
        .filter(|r| r.method == "DELETE")
        .collect();
    assert_eq!(ends.len(), 1);
    assert_eq!(ends[0].json()["sessionEnd"]["reason"], "noError");
    assert!(remote().broadcast.is_empty() && remote().outgoing.is_empty());
    // Nothing left to end, or another session's generation: nothing sent.
    end_session(generation).await;
    end_session(generation + 7).await;
    assert_eq!(server.requests_to(SESSION).len(), 1);
    assert!(
        command_to_room(command::LEAVE_MEETING, json!({}))
            .await
            .is_none(),
        "no broadcast link"
    );

    // The room's side ending the session, or refusing it: no acceptance
    // waits any more.
    let (tx, _rx) = tokio::sync::oneshot::channel();
    remote().accepted = Some(tx);
    controller_message("/x/rejection", json!({})).await;
    assert!(remote().accepted.is_none());
    let (tx, _rx) = tokio::sync::oneshot::channel();
    remote().accepted = Some(tx);
    controller_message("/x/end", json!({})).await;
    assert!(remote().accepted.is_none());

    // A refused session start, then a room that isn't near: their errors.
    server.on("POST", rr::SESSIONS_URL, |_| Reply::status(403));
    assert_eq!(
        connect(ROOM.into(), "19:meeting@thread.v2".into(), generation).await,
        Err(rr::error::CONNECTION_FAILED)
    );
    teams_cli::trouter::test_endpoint::set(None);
    assert_eq!(
        connect(ROOM.into(), "19:meeting@thread.v2".into(), generation).await,
        Err(rr::error::CONNECTION_FAILED),
        "no push channel"
    );

    // The pane closing ends the session and drops what's on its way.
    let before = remote().generation;
    close();
    for _ in 0..500 {
        if remote().generation != before {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(remote().generation, before + 1);
    assert!(remote().waiting.is_empty());
}
