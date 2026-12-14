//! The call-controller and conversation requests, driven through the local
//! HTTPS test server (docs/testing/coverage.md): what each sends (URL,
//! headers, body) and how it reads the service's answers and errors.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const SURL: &str = "https://pub-ent-usea-01-t.trouter.teams.microsoft.com/v4/f/abc/x0a1b2c/";
const EPCONV: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/epconv";
const CONV: &str = "https://api.flightproxy.teams.microsoft.com/api/v2/ep/conv/c1";
const CC: &str = "https://cc-uswe-01.cc.skype.com/cc/v1";
const ME: &str = "8:orgid:11111111-2222-3333-4444-555555555555";

fn params() -> ConversationCallParams<'static> {
    ConversationCallParams {
        ic3_token: "test-ic3",
        trouter_surl: SURL,
        caller_mri: ME,
        caller_display_name: "Test User",
        endpoint_id: "ep-1",
        participant_id: "part-1",
        thread_id: "19:meeting_abc@thread.v2",
        chain_id: "chain-1",
        message_id: "12345678-aaaa-bbbb-cccc-dddddddddddd",
        caller_oid: crate::test_support::ME_OID,
        tenant_id: crate::test_support::TENANT,
    }
}

/// A callback URL as the requests name them.
fn tc(path: &str) -> String {
    trouter_callback(SURL, "ep-1", path)
}

fn http() -> reqwest::Client {
    crate::auth::token_hosts::http_client()
}

/// The headers every conversation request of a work account carries.
fn assert_conversation_headers(req: &crate::test_support::Request) {
    assert_eq!(req.header("authorization"), Some("Bearer test-ic3"));
    assert_eq!(req.header("x-skypetoken"), None);
    assert_eq!(req.header("x-microsoft-skype-chain-id"), Some("chain-1"));
    assert_eq!(
        req.header("x-microsoft-skype-client"),
        Some(SKYPE_CLIENT_HEADER)
    );
    assert_eq!(req.header("referer"), Some("https://teams.microsoft.com/"));
    assert_eq!(req.header("ms-teams-partition"), Some(TEAMS_PARTITION));
    assert_eq!(req.header("ms-teams-region"), Some(TEAMS_REGION));
    assert_eq!(req.header("ms-teams-ring"), Some(TEAMS_RING));
}

fn notification(links: serde_json::Value) -> CallNotification {
    serde_json::from_value(json!({ "callInvitation": { "links": links } })).unwrap()
}

#[test]
fn callbacks_are_per_path_under_our_endpoint() {
    let a = tc("call/end/");
    let b = tc("call/acceptance/");
    let prefix = format!("{SURL}callAgent/ep-1/");
    assert!(a.starts_with(&prefix), "{a}");
    assert!(a.ends_with("/call/end/"), "{a}");
    let hash = &a[prefix.len()..a.len() - "/call/end/".len()];
    assert_eq!(hash.len(), 8);
    assert!(hash.bytes().all(|b| b.is_ascii_hexdigit()));
    // Each path its own hash, the same every time.
    assert_ne!(
        a.replace("call/end/", ""),
        b.replace("call/acceptance/", "")
    );
    assert_eq!(a, tc("call/end/"));
    // Another endpoint, another hash.
    assert_ne!(a, trouter_callback(SURL, "ep-2", "call/end/"));
}

#[test]
fn link_names_lists_every_link_path() {
    let v = json!({
        "links": { "leave": "x", "addParticipant": "y" },
        "callLeg": { "links": { "end": "z" }, "id": 1 },
        "other": { "a": 1 }
    });
    let mut names = link_names(&v);
    names.sort();
    assert_eq!(
        names,
        vec![
            "/callLeg/links/end",
            "/links/addParticipant",
            "/links/leave"
        ]
    );
    assert!(link_names(&json!([1, 2])).is_empty());
}

#[test]
fn capabilities_always_carry_ours() {
    let caps = client_endpoint_capabilities();
    assert_eq!(
        caps & CLIENT_ENDPOINT_CAPABILITIES,
        CLIENT_ENDPOINT_CAPABILITIES
    );
    // Only supportsCollabLeader may be added.
    assert_eq!(
        caps & !(CLIENT_ENDPOINT_CAPABILITIES | SUPPORTS_COLLAB_LEADER),
        0
    );
    // Not blockPresenterJoinInEvents (the web's town hall restriction).
    assert_eq!(CLIENT_ENDPOINT_CAPABILITIES & 16384, 0);
}

#[test]
fn echo_thread_is_the_one_to_one_with_the_bot() {
    assert_eq!(
        echo_thread_id("me-oid"),
        "19:me-oid_cf28171e-fcfd-47e4-a1d6-79460b0b3ca0@unq.gbl.spaces"
    );
    assert!(ECHO_BOT_MRI.ends_with(ECHO_BOT_OID));
    assert_eq!(
        attendee_preferences()["requestedEndpointMeetingRoles"][0],
        "attendee"
    );
}

#[test]
fn a_meeting_codes_thread_is_its_conversations_group_chat() {
    // Joined: the conversation's own chat, wherever other threads sit.
    let joined = serde_json::json!({
        "lobbyThreadId": "19:meeting_NGE4YTNlMWE@thread.v2",
        "activeModalities": {"groupChat": {"threadId": "19:meeting_ZTJhZWUx@thread.v2", "messageId": "0"}}
    });
    assert_eq!(
        meeting_thread_of(&joined).as_deref(),
        Some("19:meeting_ZTJhZWUx@thread.v2")
    );
    // Held in the lobby: no groupChat yet, so no thread (the meeting is
    // joined by its meetingData), not another thread from the answer.
    let lobby = serde_json::json!({
        "activeModalities": null,
        "lobbyThreadId": "19:meeting_NGE4YTNlMWE@thread.v2"
    });
    assert_eq!(meeting_thread_of(&lobby), None);
    let odd =
        serde_json::json!({"activeModalities": {"groupChat": {"threadId": "19:a b@thread.v2"}}});
    assert_eq!(meeting_thread_of(&odd), None);
}

#[test]
fn meeting_threads_and_ids_are_found_in_an_answer() {
    assert_eq!(
        find_thread(r#"{"x":"19:meeting_YWJj@thread.v2","y":1}"#).as_deref(),
        Some("19:meeting_YWJj@thread.v2")
    );
    assert_eq!(
        find_thread(r#"{"threadId":"19:abc-def@thread.tacv2"}"#).as_deref(),
        Some("19:abc-def@thread.tacv2")
    );
    // No thread, no end, or characters a thread id doesn't have.
    assert_eq!(find_thread(r#"{"threadId":"8:orgid:x"}"#), None);
    assert_eq!(find_thread(r#"{"threadId":"19:abc"}"#), None);
    assert_eq!(find_thread(r#"{"t":"19:a b@thread.v2"}"#), None);
    let uuid = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    assert_eq!(
        find_uuid_after(
            &format!(r#"{{"organizerId":"{uuid}"}}"#),
            "\"organizerId\":\""
        )
        .as_deref(),
        Some(uuid)
    );
    assert_eq!(
        find_uuid_after(r#"{"organizerId":"not-a-uuid"}"#, "\"organizerId\":\""),
        None
    );
    assert_eq!(find_uuid_after("{}", "\"organizerId\":\""), None);
}

#[test]
fn meeting_data_needs_a_conversation_update_with_a_code() {
    // A call's event, not the conversation's.
    let call = r#"{"callAgentPath":"call/progress/","body":{"meetingData":{"meetingCode":"1"}}}"#;
    assert!(meeting_data_of(call, None).is_none());
    // An empty code.
    let empty = r#"{"callAgentPath":"conversation/x/","body":{"meetingData":{"meetingCode":""}}}"#;
    assert!(meeting_data_of(empty, None).is_none());
    // No passcode: null.
    let no_pass =
        r#"{"callAgentPath":"conversation/x/","body":{"meetingData":{"meetingCode":"42"}}}"#;
    assert_eq!(
        meeting_data_of(no_pass, None),
        Some(json!({ "meetingCode": "42", "passcode": null }))
    );
    // Not JSON.
    assert!(meeting_data_of("\"meetingData\" {", None).is_none());
    assert_eq!(surl_tag("https://t/xnothex/"), None);
    assert_eq!(surl_tag("https://t/x/"), None);
}

#[tokio::test]
async fn meeting_data_already_there_or_none_without_a_wait() {
    let mut rx = crate::event_hub::subscribe();
    // Nothing comes: no wait, no data.
    assert!(
        await_meeting_data(&mut rx, Some("feed01"), None)
            .await
            .is_none()
    );
    crate::event_hub::publish(
        crate::event_hub::EventKind::Call,
        r#"{"callAgentPath":"conversation/conversationUpdate/","callTag":"other","body":{"meetingData":{"meetingCode":"1"}}}"#.into(),
    );
    crate::event_hub::publish(
        crate::event_hub::EventKind::Call,
        r#"{"callAgentPath":"conversation/conversationUpdate/","callTag":"feed01","body":{"meetingData":{"meetingCode":"77","passcode":"pw"}}}"#.into(),
    );
    // Another call's update is skipped; ours is read.
    assert_eq!(
        await_meeting_data(&mut rx, Some("feed01"), None).await,
        Some(json!({ "meetingCode": "77", "passcode": "pw" }))
    );
    // One that comes within the wait.
    let later = tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        crate::event_hub::publish(
            crate::event_hub::EventKind::Call,
            r#"{"callAgentPath":"conversation/conversationUpdate/","callTag":"feed02","body":{"meetingData":{"meetingCode":"88"}}}"#.into(),
        );
    });
    assert_eq!(
        await_meeting_data(
            &mut rx,
            Some("feed02"),
            Some(std::time::Duration::from_secs(5))
        )
        .await,
        Some(json!({ "meetingCode": "88", "passcode": null }))
    );
    later.await.unwrap();
}

#[tokio::test]
async fn phase_one_creates_the_conversation_with_our_callbacks() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV, "links": { "addParticipant": format!("{CONV}/add") } }),
    );
    let got = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap();
    assert_eq!(got.conversation_controller, CONV);
    assert_eq!(got.add_participant_url, Some(format!("{CONV}/add")));
    assert!(got.response_body.contains("conversationController"));

    let sent = server.requests_to(EPCONV);
    assert_eq!(sent.len(), 1);
    let req = &sent[0];
    assert_conversation_headers(req);
    assert_eq!(req.header("x-ms-migration"), Some("True"));
    assert_eq!(
        req.header("x-microsoft-skype-message-id"),
        Some("12345678-aaaa-bbbb-cccc-dddddddddddd")
    );
    let body = req.json();
    let conv = &body["conversationRequest"];
    assert_eq!(
        conv["roster"]["rosterUpdate"],
        tc("conversation/rosterUpdate/")
    );
    assert_eq!(
        conv["links"]["conversationEnd"],
        tc("conversation/conversationEnd/")
    );
    assert_eq!(
        conv["links"]["receiveMessage"],
        tc("conversation/receiveMessage/")
    );
    assert_eq!(conv["properties"]["allowConversationWithoutHost"], true);
    // A work account's request has no application type.
    assert!(conv.get("applicationType").is_none());
    assert_eq!(body["groupChat"]["threadId"], "19:meeting_abc@thread.v2");
    assert_eq!(body["participants"]["from"]["id"], ME);
    assert_eq!(body["participants"]["from"]["endpointId"], "ep-1");
    assert_eq!(body["participants"]["from"]["participantId"], "part-1");
    assert_eq!(body["debugContent"]["causeId"], "12345678");
    assert!(body["meetingInfo"].is_null());
}

#[tokio::test]
async fn phase_one_reads_the_controller_wherever_it_is() {
    let server = MockServer::start();
    let _client = server.sign_in();
    // Nested in the conversation response.
    server.json(
        "POST",
        EPCONV,
        200,
        json!({ "conversationResponse": { "conversationController": CONV } }),
    );
    let got = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap();
    assert_eq!(got.conversation_controller, CONV);
    assert_eq!(got.add_participant_url, None);
    // Only in the Location header.
    server.on("POST", EPCONV, |_| {
        Reply::json(201, json!({})).header("location", "https://cc.skype.com/conv/loc")
    });
    let got = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap();
    assert_eq!(got.conversation_controller, "https://cc.skype.com/conv/loc");
    // Nowhere.
    server.json("POST", EPCONV, 201, json!({}));
    let err = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("No conversationController"),
        "{err:#}"
    );
    // Not JSON.
    server.on("POST", EPCONV, |_| Reply::text(200, "<html>"));
    let err = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not valid JSON"), "{err:#}");
    // Refused.
    server.on("POST", EPCONV, |_| Reply::text(403, "forbidden"));
    let err = create_conversation(&http(), EPCONV, &params())
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Phase 1 epconv failed (403"), "{msg}");
    assert!(msg.contains("forbidden"), "{msg}");
}

#[tokio::test]
async fn phase_two_joins_with_the_offer_and_reads_the_cluster() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.on("POST", CONV, |_| {
        Reply::json(200, json!({ "ok": true })).header(
            "x-microsoft-skype-proxy-cluster-context",
            "https://cc.skype.com/active",
        )
    });
    let joined = join_conversation_with_sdp(&http(), CONV, &params(), "v=0 offer")
        .await
        .unwrap();
    assert_eq!(
        joined.cc_active_url.as_deref(),
        Some("https://cc.skype.com/active")
    );
    assert!(joined.response_body.contains("ok"));
    let req = &server.requests_to(CONV)[0];
    assert_conversation_headers(req);
    let body = req.json();
    let inv = &body["callInvitation"];
    assert_eq!(inv["mediaContent"]["blob"], "v=0 offer");
    assert_eq!(inv["mediaContent"]["contentType"], "application/sdp");
    assert_eq!(inv["callModalities"], json!(["Audio"]));
    assert_eq!(inv["links"]["acceptance"], tc("call/acceptance/"));
    assert_eq!(inv["links"]["end"], tc("call/end/"));
    assert_eq!(
        inv["clientContentForMediaController"]["dominantSpeakerInfo"],
        tc("call/dominantSpeakerInfo/")
    );
    assert_eq!(
        body["conversationRequest"]["links"]["confirmUnmute"],
        tc("conversation/confirmUnmute/")
    );
    assert_eq!(body["conversationRequest"]["suppressDialout"], true);
    assert_eq!(
        body["meetingInfo"]["organizerId"],
        crate::test_support::ME_OID
    );
    assert_eq!(body["meetingInfo"]["tenantId"], crate::test_support::TENANT);
    assert_eq!(body["participants"]["to"], json!([]));

    // No cluster header: none.
    server.json("POST", CONV, 200, json!({}));
    let joined = join_conversation_with_sdp(&http(), CONV, &params(), "v=0")
        .await
        .unwrap();
    assert_eq!(joined.cc_active_url, None);
    server.on("POST", CONV, |_| Reply::text(500, "boom"));
    let err = join_conversation_with_sdp(&http(), CONV, &params(), "v=0")
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("Phase 2 join failed (500"),
        "{err:#}"
    );
    // A controller off Teams' services gets no request (nor our token).
    let n = server.requests().len();
    let err = join_conversation_with_sdp(&http(), "https://evil.example/conv", &params(), "v=0")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not a Teams service link"));
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn accepting_names_the_modalities_and_the_microphone() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let acceptance = format!("{CC}/acceptance/1");
    server.json("POST", &acceptance, 200, json!({}));
    let n = notification(json!({ "acceptance": acceptance }));

    accept_call(&http(), "test-skype", &n).await.unwrap();
    accept_call_with(&http(), "test-skype", &n, true, true)
        .await
        .unwrap();
    let sent = server.requests_to(&acceptance);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-skype"));
    assert_eq!(sent[0].header("authorization"), None);
    assert_eq!(
        sent[0].json(),
        json!({ "acceptedCallModalities": ["Audio"],
                "endpointMetadata": { "isCallMediaCaptured": false, "isMicrophoneOn": false } })
    );
    assert_eq!(
        sent[1].json(),
        json!({ "acceptedCallModalities": ["Audio", "Video"],
                "endpointMetadata": { "isCallMediaCaptured": true, "isMicrophoneOn": true } })
    );

    server.on("POST", &acceptance, |_| Reply::text(410, "gone"));
    let err = accept_call(&http(), "test-skype", &n).await.unwrap_err();
    assert!(
        err.to_string().contains("Call acceptance failed (410"),
        "{err:#}"
    );
    assert!(err.to_string().contains("gone"), "{err:#}");
    assert!(!super::answer_refused_as_taken(&err));
    // Another device's accept won: refused as taken (its 412), the
    // message as before.
    server.on("POST", &acceptance, |_| Reply::text(412, "taken"));
    let err = accept_call(&http(), "test-skype", &n).await.unwrap_err();
    assert!(
        err.to_string()
            .starts_with("Call acceptance failed (412 Precondition Failed)"),
        "{err:#}"
    );
    assert!(super::answer_refused_as_taken(&err));
}

#[tokio::test]
async fn invitations_missing_a_link_send_nothing() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let no_invitation: CallNotification = serde_json::from_value(json!({})).unwrap();
    let no_links: CallNotification =
        serde_json::from_value(json!({ "callInvitation": {} })).unwrap();
    let no_acceptance = notification(json!({ "end": format!("{CC}/end") }));
    let msg = |e: anyhow::Error| e.to_string();
    assert!(
        msg(accept_call(&http(), "t", &no_invitation).await.unwrap_err())
            .contains("No callInvitation")
    );
    assert!(msg(accept_call(&http(), "t", &no_links).await.unwrap_err()).contains("No links"));
    assert!(
        msg(accept_call(&http(), "t", &no_acceptance).await.unwrap_err())
            .contains("No acceptance URL")
    );
    assert!(
        msg(send_media_answer(&http(), "t", &no_invitation, "v=0")
            .await
            .unwrap_err())
        .contains("No callInvitation")
    );
    assert!(
        msg(send_media_answer(&http(), "t", &no_links, "v=0")
            .await
            .unwrap_err())
        .contains("No links")
    );
    assert!(
        msg(send_media_answer(&http(), "t", &no_acceptance, "v=0")
            .await
            .unwrap_err())
        .contains("No mediaAnswer URL")
    );
    assert!(
        msg(end_call(&http(), "t", &no_invitation).await.unwrap_err())
            .contains("No callInvitation")
    );
    assert!(msg(end_call(&http(), "t", &no_links).await.unwrap_err()).contains("No links"));
    let no_end = notification(json!({ "acceptance": format!("{CC}/a") }));
    assert!(msg(end_call(&http(), "t", &no_end).await.unwrap_err()).contains("No end URL"));
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn the_media_answer_and_the_end_go_to_their_links() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let answer = format!("{CC}/mediaAnswer/1");
    let end = format!("{CC}/end/1");
    server.json("POST", &answer, 202, json!({}));
    server.json("POST", &end, 200, json!({}));
    let n = notification(json!({ "mediaAnswer": answer, "end": end }));
    send_media_answer(&http(), "test-skype", &n, "v=0 answer")
        .await
        .unwrap();
    end_call(&http(), "test-skype", &n).await.unwrap();
    let a = &server.requests_to(&answer)[0];
    assert_eq!(a.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(
        a.json(),
        json!({ "mediaContent": { "blob": "v=0 answer", "contentType": "application/sdp" } })
    );
    let e = &server.requests_to(&end)[0];
    assert_eq!(e.header("x-skypetoken"), Some("test-skype"));
    assert_eq!(e.json(), json!({}));

    server.on("POST", &answer, |_| Reply::text(500, "nope"));
    server.on("POST", &end, |_| Reply::text(404, "unknown call"));
    let err = send_media_answer(&http(), "t", &n, "v=0")
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("Media answer failed (500"),
        "{err:#}"
    );
    let err = end_call(&http(), "t", &n).await.unwrap_err();
    assert!(err.to_string().contains("Call end failed (404"), "{err:#}");
}

#[tokio::test]
async fn the_acceptance_acknowledgement_registers_every_call_callback() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let ack = format!("{CC}/ack/1");
    server.json(
        "POST",
        &ack,
        201,
        json!({ "state": { "isMultiParty": true, "isHostless": true } }),
    );
    let got = acknowledge_call_acceptance(&http(), &ack, &params())
        .await
        .unwrap();
    assert!(became_hostless_meeting(&got));
    let req = &server.requests_to(&ack)[0];
    assert_conversation_headers(req);
    let body = req.json();
    let links = &body["callAcceptanceAcknowledgement"]["links"];
    for (name, path) in [
        ("end", "call/end/"),
        ("mediaRenegotiation", "call/mediaRenegotiation/"),
        ("transfer", "call/transfer/"),
        ("holdCompletion", "call/holdCompletion/"),
        ("call", "call/updateMediaDescriptions"),
    ] {
        assert_eq!(links[name], tc(path), "{name}");
    }
    assert_eq!(
        body["callAcceptanceAcknowledgement"]["clientContentForMediaController"]["csrcInfo"],
        tc("call/csrcInfo/")
    );

    // 202 Accepted: no body.
    server.on("POST", &ack, |_| Reply::status(202));
    let got = acknowledge_call_acceptance(&http(), &ack, &params())
        .await
        .unwrap();
    assert!(got.is_null());
    assert!(!became_hostless_meeting(
        &json!({ "state": { "isMultiParty": true } })
    ));

    server.on("POST", &ack, |_| Reply::text(430, "timeout"));
    let err = acknowledge_call_acceptance(&http(), &ack, &params())
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("Call acceptance acknowledgement failed"),
        "{err:#}"
    );
    let n = server.requests().len();
    let err = acknowledge_call_acceptance(&http(), "https://evil.example/ack", &params())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not a Teams service link"));
    assert_eq!(server.requests().len(), n);
}

#[tokio::test]
async fn the_call_leg_gets_our_callbacks_twice_over() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leg = format!("{CC}/callLeg/1");
    server.json("POST", &leg, 200, json!({}));
    register_cc_callbacks(&http(), &leg, &params())
        .await
        .unwrap();
    let req = &server.requests_to(&leg)[0];
    assert_conversation_headers(req);
    let body = req.json();
    assert_eq!(
        body["callAcceptanceAcknowledgement"],
        body["callParticipantUpdate"]
    );
    assert_eq!(
        body["callParticipantUpdate"]["links"]["retargetCompletion"],
        tc("call/retargetCompletion/")
    );
    server.on("POST", &leg, |_| Reply::text(400, "bad"));
    let err = register_cc_callbacks(&http(), &leg, &params())
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("CC callback registration failed (400")
    );
    let err = register_cc_callbacks(&http(), "https://cc.skype.com.evil.example/leg", &params())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not a Teams service link"));
}

#[tokio::test]
async fn the_test_call_is_a_group_call_with_the_echo_bot_invited_after() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": format!("{CONV}?i=1"),
                "links": { "active": "https://cc.skype.com/active", "addParticipant": format!("{CONV}/add") } }),
    );
    let mut p = params();
    let thread = echo_thread_id(crate::test_support::ME_OID);
    p.thread_id = &thread;
    let (created, joined) = create_echo_call(&http(), EPCONV, &p, "v=0 echo")
        .await
        .unwrap();
    assert_eq!(created.conversation_controller, format!("{CONV}?i=1"));
    assert_eq!(created.add_participant_url, Some(format!("{CONV}/add")));
    assert_eq!(
        joined.cc_active_url.as_deref(),
        Some("https://cc.skype.com/active")
    );
    let body = server.requests_to(EPCONV)[0].json();
    assert_eq!(body["scenario"], "UserInitiatedTestCall");
    assert_eq!(body["groupChat"]["threadId"], thread);
    assert_eq!(body["participants"]["to"], json!([]));
    assert_eq!(body["conversationRequest"]["suppressDialout"], true);
    assert_eq!(body["callInvitation"]["mediaContent"]["blob"], "v=0 echo");
    assert_eq!(
        body["callInvitation"]["mediaContent"]["contentType"],
        OFFER_CONTENT_TYPE
    );

    // The bot is added at the controller's /add, keeping its query.
    let add = format!("{CONV}/add?i=1");
    server.json("POST", &format!("{CONV}/add"), 200, json!({}));
    invite_echo_bot(&http(), &created.conversation_controller, &p)
        .await
        .unwrap();
    let req = server
        .requests()
        .into_iter()
        .find(|r| r.url == add)
        .expect("the bot's invite");
    assert_conversation_headers(&req);
    // A fresh message id (the service dedupes on it).
    assert_ne!(
        req.header("x-microsoft-skype-message-id"),
        Some(p.message_id)
    );
    let body = req.json();
    assert_eq!(body["participants"]["to"][0]["id"], ECHO_BOT_MRI);
    assert_eq!(body["groupChat"]["threadId"], thread);
    assert_eq!(
        body["links"]["addParticipantFailure"],
        tc("conversation/addParticipantFailure/")
    );
    // Without a query, and refused.
    server.on("POST", &format!("{CONV}/add"), |_| Reply::text(403, "no"));
    let err = invite_echo_bot(&http(), &format!("{CONV}/"), &p)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("Echo bot invite failed (403"));
    assert_eq!(server.requests().last().unwrap().url, format!("{CONV}/add"));

    // Prepared, it sends nothing until it runs (the call goes on without
    // waiting for it, TASK-0497); then it sends the same request.
    let sent = server.requests().len();
    server.json("POST", &format!("{CONV}/add"), 202, json!({}));
    let invite = invite_echo_bot_request(&http(), &created.conversation_controller, &p).unwrap();
    assert_eq!(server.requests().len(), sent);
    tokio::spawn(invite).await.unwrap().unwrap();
    assert_eq!(server.requests().len(), sent + 1);
    assert_eq!(server.requests().last().unwrap().url, add);

    // A controller that isn't a Teams service link gets no token.
    let err = invite_echo_bot(&http(), "https://example.com/conv/c1", &p)
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("not a Teams service link"),
        "{err}"
    );
    assert_eq!(server.requests().len(), sent + 1);
}

#[tokio::test]
async fn a_one_to_one_call_rings_its_callee_peer_to_peer() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let (created, joined) =
        create_1to1_call_to(&http(), EPCONV, &params(), "v=0", Some("8:orgid:callee"))
            .await
            .unwrap();
    assert_eq!(created.conversation_controller, CONV);
    assert_eq!(joined.cc_active_url, None);
    let body = server.requests_to(EPCONV)[0].json();
    assert!(body["groupChat"].is_null());
    assert_eq!(
        body["participants"]["to"],
        json!([{ "id": "8:orgid:callee" }])
    );
    assert_eq!(body["conversationRequest"]["suppressDialout"], false);
    assert_eq!(
        body["callInvitation"]["callModalities"],
        json!(["Audio", "Video", "ScreenViewer"])
    );
    assert!(body.get("scenario").is_none());
    assert!(body.get("participantPropertyBag").is_none());
    assert!(
        body["endpointState"]["endpointProperties"]
            .get("preheatProperties")
            .is_none()
    );

    // No callee: tied to the chat.
    create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap();
    let body = server.requests_to(EPCONV)[1].json();
    assert_eq!(body["groupChat"]["threadId"], "19:meeting_abc@thread.v2");
    assert_eq!(body["participants"]["to"], json!([]));
}

#[tokio::test]
async fn transfer_voicemail_and_attendant_calls_carry_their_extras() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let voicemail = CallExtras {
        voicemail: Some(VOICEMAIL_GREETING.into()),
        ..Default::default()
    };
    create_1to1_call_with(&http(), EPCONV, &params(), "v=0", ME, &voicemail)
        .await
        .unwrap();
    let attendant = CallExtras {
        personal_attendant: true,
        ..Default::default()
    };
    create_1to1_call_with(&http(), EPCONV, &params(), "v=0", ME, &attendant)
        .await
        .unwrap();
    let unpark = CallExtras {
        unpark_code: Some(7),
        transferor: Some(json!({ "details": { "id": "8:orgid:t" } })),
        transfer_context: Some(json!({ "ctx": 1 })),
        ..Default::default()
    };
    create_1to1_call_with(&http(), EPCONV, &params(), "v=0", CALL_PARK_MRI, &unpark)
        .await
        .unwrap();
    let sent = server.requests_to(EPCONV);
    let vm = sent[0].json();
    assert_eq!(
        vm["participants"]["to"],
        json!([{ "id": ME, "endpointType": "voicemail" }])
    );
    assert_eq!(
        vm["callInvitation"]["voicemailSettings"],
        json!({ "localResourcePath": "greeting" })
    );
    let pa = sent[1].json();
    assert_eq!(
        pa["participants"]["to"],
        json!([{ "id": ME, "endpointType": "personalAttendant" }])
    );
    assert!(pa["callInvitation"].get("voicemailSettings").is_none());
    let park = sent[2].json();
    assert_eq!(park["participants"]["to"], json!([{ "id": "4:*11" }]));
    assert_eq!(
        park["callInvitation"]["unparkContent"],
        json!({ "pickupCode": 7 })
    );
    assert_eq!(
        park["callInvitation"]["transferor"]["details"]["id"],
        "8:orgid:t"
    );
    assert_eq!(
        park["callInvitation"]["clientTransferContext"],
        json!({ "ctx": 1 })
    );
}

#[tokio::test]
async fn a_failed_call_request_says_why() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.on("POST", EPCONV, |_| Reply::text(503, "busy"));
    let err = create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("1:1 call epconv failed (503"),
        "{err:#}"
    );
    assert!(err.to_string().contains("busy"));
    server.on("POST", EPCONV, |_| Reply::text(200, "not json"));
    let err = create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not valid JSON"), "{err:#}");
    server.json("POST", EPCONV, 200, json!({ "links": {} }));
    let err = create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("No conversationController"),
        "{err:#}"
    );
    // The controller in the nested response, then in Location.
    server.json(
        "POST",
        EPCONV,
        200,
        json!({ "conversationResponse": { "conversationController": CONV } }),
    );
    let (c, _) = create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap();
    assert_eq!(c.conversation_controller, CONV);
    server.on("POST", EPCONV, |_| {
        Reply::json(201, json!({})).header("location", "https://cc.skype.com/conv/9")
    });
    let (c, _) = create_1to1_call(&http(), EPCONV, &params(), "v=0")
        .await
        .unwrap();
    assert_eq!(c.conversation_controller, "https://cc.skype.com/conv/9");
}

#[tokio::test]
async fn group_calls_ring_nudge_or_join() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let members = vec!["8:orgid:a".to_string(), "8:orgid:b".to_string()];
    for kind in [
        GroupCallKind::Ring,
        GroupCallKind::Huddle,
        GroupCallKind::Join,
    ] {
        create_group_call(&http(), EPCONV, &params(), "v=0", &members, kind)
            .await
            .unwrap();
    }
    let sent = server.requests_to(EPCONV);
    let ring = sent[0].json();
    assert_eq!(
        ring["participants"]["to"],
        json!([{ "id": "8:orgid:a" }, { "id": "8:orgid:b" }])
    );
    assert!(ring["conversationRequest"]["conversationType"].is_null());
    assert!(ring["participants"].get("invitationType").is_none());
    assert_eq!(ring["conversationRequest"]["suppressDialout"], false);
    assert_eq!(ring["groupChat"]["threadId"], "19:meeting_abc@thread.v2");
    let huddle = sent[1].json();
    assert_eq!(
        huddle["conversationRequest"]["conversationType"],
        "huddleGroupCall"
    );
    assert_eq!(huddle["participants"]["invitationType"], "nudge");
    assert_eq!(huddle["participants"]["to"].as_array().unwrap().len(), 2);
    let join = sent[2].json();
    assert_eq!(join["participants"]["to"], json!([]));
    assert_eq!(join["conversationRequest"]["suppressDialout"], true);
}

#[tokio::test]
async fn a_channel_meeting_has_its_title_and_post() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    create_channel_meeting(&http(), EPCONV, &params(), "v=0", "Standup", None)
        .await
        .unwrap();
    create_channel_meeting(&http(), EPCONV, &params(), "v=0", "Reply", Some("1796"))
        .await
        .unwrap();
    let sent = server.requests_to(EPCONV);
    let post = sent[0].json();
    assert_eq!(post["conversationRequest"]["subject"], "Standup");
    assert_eq!(
        post["conversationRequest"]["conversationType"],
        "adHocMeeting"
    );
    assert_eq!(
        post["conversationRequest"]["properties"]["enableGroupCallMeetupGeneration"],
        true
    );
    assert!(post["groupChat"]["messageId"].is_null());
    let reply = sent[1].json();
    assert_eq!(reply["groupChat"]["messageId"], "1796");
    assert_eq!(
        reply["conversationRequest"]["properties"]["enableGroupCallMeetupGeneration"],
        false
    );
}

#[tokio::test]
async fn a_meeting_is_joined_conversation_first_then_call_with_its_code() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leave = format!("{CONV}/leave");
    // The conversation join; its update (naming the meeting's code) comes
    // while we wait.
    server.on("POST", EPCONV, |_| {
        crate::event_hub::publish(
            crate::event_hub::EventKind::Call,
            r#"{"callAgentPath":"conversation/conversationUpdate/","callTag":"0a1b2c","body":{"meetingData":{"meetingCode":"555","passcode":"pw"}}}"#.into(),
        );
        Reply::json(
            201,
            json!({ "conversationController": CONV, "links": { "leave": format!("{CONV}/leave") } }),
        )
    });
    server.json(
        "POST",
        CONV,
        200,
        json!({ "conversationController": CONV, "links": { "active": "https://cc.skype.com/a" } }),
    );
    let how = MeetingJoinOptions {
        meeting_data_wait: Some(std::time::Duration::from_secs(5)),
        ..Default::default()
    };
    let (created, joined) = join_meeting(
        &http(),
        EPCONV,
        &params(),
        "v=0 meeting",
        "0",
        Some(("org-oid", "org-tenant")),
        &how,
    )
    .await
    .unwrap();
    assert_eq!(created.conversation_controller, CONV);
    assert_eq!(
        joined.cc_active_url.as_deref(),
        Some("https://cc.skype.com/a")
    );

    let conv_join = server.requests_to(EPCONV);
    assert_eq!(conv_join.len(), 1);
    assert_conversation_headers(&conv_join[0]);
    let cj = conv_join[0].json();
    assert!(cj.get("callInvitation").is_none());
    assert_eq!(cj["groupChat"]["messageId"], "0");
    assert_eq!(
        cj["meetingInfo"],
        json!({ "tenantId": "org-tenant", "organizerId": "org-oid" })
    );
    let call: Vec<_> = server
        .requests_to(CONV)
        .into_iter()
        .filter(|r| r.url == CONV)
        .collect();
    assert_eq!(call.len(), 1);
    let body = call[0].json();
    assert_eq!(
        body["callInvitation"]["mediaContent"]["blob"],
        "v=0 meeting"
    );
    assert_eq!(
        body["meetingData"],
        json!({ "meetingCode": "555", "passcode": "pw" })
    );
    // The thread is known: it stays.
    assert_eq!(body["groupChat"]["threadId"], "19:meeting_abc@thread.v2");
    assert_eq!(body["meetingInfo"]["organizerId"], "org-oid");
    assert_eq!(
        body["participantPropertyBag"]["aiVoiceConsent"]["value"]["aiVoiceConsentValue"],
        "0"
    );
    assert!(body.get("participationPreferences").is_none());
    // Nothing failed, nothing left.
    assert!(server.requests_to(&leave).is_empty());
}

#[tokio::test]
async fn a_preheated_attendee_join_is_hidden_and_asks_to_attend() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    server.json("POST", CONV, 200, json!({ "conversationController": CONV }));
    let how = MeetingJoinOptions {
        preheat: true,
        as_attendee: true,
        meeting_data: Some(json!({ "meetingCode": "1", "passcode": "p" })),
        ..Default::default()
    };
    let sdp = "v=0\r\nm=audio 9 UDP 111\r\na=mid:0\r\na=sendrecv\r\nm=video 9 UDP 96\r\na=mid:1\r\na=sendrecv\r\n";
    join_meeting(&http(), EPCONV, &params(), sdp, "0", None, &how)
        .await
        .unwrap();
    let body = server.requests_to(CONV)[0].json();
    let inv = &body["callInvitation"];
    assert_eq!(inv["callModalities"], json!(["Audio", "ScreenViewer"]));
    assert_eq!(inv["voicemailSettings"], json!({}));
    assert!(inv["clientTransferContext"].is_null());
    assert_eq!(
        inv["mediaContent"]["mediaDescriptions"],
        json!({ "descriptions": [{ "mid": "1", "direction": "recvonly" }], "requestId": 1 })
    );
    assert!(body["contentSharing"].is_null());
    assert_eq!(
        body["endpointState"]["endpointProperties"]["preheatProperties"],
        1
    );
    assert_eq!(
        body["participationPreferences"],
        json!({ "requestedEndpointMeetingRoles": ["attendee"] })
    );
    // Known already: sent without waiting.
    assert_eq!(body["meetingData"]["meetingCode"], "1");
    // Our own meeting: our organizer id.
    assert_eq!(
        body["meetingInfo"]["organizerId"],
        crate::test_support::ME_OID
    );
}

#[tokio::test]
async fn a_meeting_known_by_its_id_only_has_no_thread() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    server.json("POST", CONV, 200, json!({ "conversationController": CONV }));
    let mut p = params();
    p.thread_id = "";
    let how = MeetingJoinOptions {
        meeting_data: Some(json!({ "meetingCode": "9", "passcode": "x" })),
        ..Default::default()
    };
    join_meeting(&http(), EPCONV, &p, "v=0", "0", None, &how)
        .await
        .unwrap();
    // Both requests by meetingData, no group chat or meetingInfo.
    let cj = server.requests_to(EPCONV)[0].json();
    assert_eq!(cj["meetingData"]["meetingCode"], "9");
    assert!(cj["groupChat"].is_null());
    assert!(cj["meetingInfo"].is_null());
    // A work account doesn't ask for a personal meeting to come back.
    assert!(cj.get("meetingPreferences").is_none());
    let call = server.requests_to(CONV)[0].json();
    assert_eq!(call["meetingData"]["meetingCode"], "9");
    assert!(call["groupChat"].is_null());
    assert!(call["meetingInfo"].is_null());
}

#[tokio::test]
async fn going_back_to_a_kept_conversation_posts_the_call_straight_to_it() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json("POST", CONV, 200, json!({ "conversationController": CONV }));
    let how = MeetingJoinOptions {
        conversation_url: Some(CONV),
        ..Default::default()
    };
    join_meeting(&http(), EPCONV, &params(), "v=0", "0", None, &how)
        .await
        .unwrap();
    assert!(server.requests_to(EPCONV).is_empty());
    let body = server.requests_to(CONV)[0].json();
    assert!(body["groupChat"].is_null());
    assert!(body.get("callInvitation").is_some());
}

#[tokio::test]
async fn a_failed_conversation_join_falls_back_to_one_request() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.sequence(
        "POST",
        EPCONV,
        vec![
            Reply::text(500, "conversation join failed"),
            Reply::json(201, json!({ "conversationController": CONV })),
        ],
    );
    join_meeting(
        &http(),
        EPCONV,
        &params(),
        "v=0",
        "0",
        None,
        &MeetingJoinOptions::default(),
    )
    .await
    .unwrap();
    let sent = server.requests_to(EPCONV);
    assert_eq!(sent.len(), 2);
    assert!(sent[0].json().get("callInvitation").is_none());
    assert!(sent[1].json().get("callInvitation").is_some());
}

#[tokio::test]
async fn a_refused_meeting_call_leaves_the_joined_conversation() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leave = format!("{CONV}/leave");
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV, "links": { "leave": leave } }),
    );
    server.on("POST", CONV, |_| Reply::text(403, "lobby bypass refused"));
    server.json("POST", &leave, 200, json!({}));
    let err = join_meeting(
        &http(),
        EPCONV,
        &params(),
        "v=0",
        "0",
        None,
        &MeetingJoinOptions::default(),
    )
    .await
    .unwrap_err();
    assert!(
        err.to_string().contains("1:1 call epconv failed (403"),
        "{err:#}"
    );
    let left = server.requests_to(&leave);
    assert_eq!(left.len(), 1);
    let body = left[0].json();
    assert_eq!(body["callTransactionEnd"]["code"], 0);
    assert_eq!(body["participants"]["from"]["id"], ME);
    // A leave that fails is only logged.
    server.on("POST", &leave, |_| Reply::status(500));
    assert!(
        join_meeting(
            &http(),
            EPCONV,
            &params(),
            "v=0",
            "0",
            None,
            &MeetingJoinOptions::default(),
        )
        .await
        .is_err()
    );
    assert_eq!(server.requests_to(&leave).len(), 2);
}

#[tokio::test]
async fn rejoining_a_conversation_without_a_call() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leave = format!("{CONV}/leave");
    // Joined at the conversation's own URL: that is the controller.
    server.json("POST", CONV, 200, json!({ "links": { "leave": leave } }));
    let (controller, got_leave) =
        join_conversation_without_call(&http(), CONV, &params(), "0", Some(("o", "t")))
            .await
            .unwrap();
    assert_eq!(controller, CONV);
    assert_eq!(got_leave.as_deref(), Some(leave.as_str()));
    let req = &server.requests_to(CONV)[0];
    assert_conversation_headers(req);
    // A fresh message id each time.
    assert_ne!(
        req.header("x-microsoft-skype-message-id"),
        Some(params().message_id)
    );
    let body = req.json();
    assert!(body.get("callInvitation").is_none());
    assert_eq!(
        body["meetingInfo"],
        json!({ "tenantId": "t", "organizerId": "o" })
    );

    // A leave link that isn't Teams' is dropped; a controller that isn't fails.
    server.json(
        "POST",
        CONV,
        200,
        json!({ "links": { "leave": "https://evil.example/leave" } }),
    );
    let (_, got_leave) = join_conversation_without_call(&http(), CONV, &params(), "0", None)
        .await
        .unwrap();
    assert_eq!(got_leave, None);
    server.json(
        "POST",
        EPCONV,
        200,
        json!({ "conversationController": "https://evil.example/conv" }),
    );
    let err = join_conversation_without_call(&http(), EPCONV, &params(), "0", None)
        .await
        .unwrap_err();
    assert!(
        err.to_string().contains("No conversationController"),
        "{err:#}"
    );
    server.on("POST", CONV, |_| {
        Reply::json(200, json!({})).header("location", "https://cc.skype.com/conv/l")
    });
    let (controller, _) = join_conversation_without_call(&http(), CONV, &params(), "0", None)
        .await
        .unwrap();
    assert_eq!(controller, "https://cc.skype.com/conv/l");
    server.on("POST", CONV, |_| Reply::text(404, "gone"));
    let err = join_conversation_without_call(&http(), CONV, &params(), "0", None)
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("Joining the meeting's conversation failed (404"),
        "{err:#}"
    );
}

#[tokio::test]
async fn a_meeting_code_resolves_to_its_thread_and_organizer_then_leaves() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leave = format!("{CONV}/leave");
    let org = "aaaaaaaa-0000-0000-0000-000000000001";
    let ten = "aaaaaaaa-0000-0000-0000-000000000002";
    server.json(
        "POST",
        EPCONV,
        201,
        json!({
            "conversationController": CONV,
            "subject": "Weekly sync",
            "links": { "leave": leave },
            "meetingInfo": { "organizerId": org, "tenantId": ten },
            "groupChat": { "threadId": "19:meeting_Zm9v@thread.v2" }
        }),
    );
    server.on("DELETE", &leave, |_| Reply::status(204));
    let md = json!({ "meetingCode": "123", "passcode": "pw", "meetingUrl": null });
    let mut p = params();
    p.thread_id = "";
    let (thread, organizer, tenant, subject) = resolve_meeting_code(&http(), EPCONV, &p, &md)
        .await
        .unwrap();
    assert_eq!(thread.as_deref(), Some("19:meeting_Zm9v@thread.v2"));
    assert_eq!(organizer.as_deref(), Some(org));
    assert_eq!(tenant.as_deref(), Some(ten));
    assert_eq!(subject, "Weekly sync");
    let body = server.requests_to(EPCONV)[0].json();
    assert_eq!(body["meetingData"], md);
    assert!(body["groupChat"].is_null());
    let left = server.requests_to(&leave);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].method, "DELETE");
    assert_eq!(left[0].header("authorization"), Some("Bearer test-ic3"));

    // In the lobby: no thread yet, and no leave link to use.
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let (thread, organizer, _, subject) = resolve_meeting_code(&http(), EPCONV, &p, &md)
        .await
        .unwrap();
    assert_eq!(thread, None);
    assert_eq!(organizer, None);
    assert_eq!(subject, "");
    assert_eq!(server.requests_to(&leave).len(), 1);
}

#[tokio::test]
async fn a_personal_account_signs_with_the_skype_token_and_resurrects_its_meeting() {
    let server = MockServer::start();
    let mut config = crate::test_support::signed_in_config();
    config.auth_flow = Some(crate::auth::TEAMS_LIVE_FLOW.into());
    let _client = server.sign_in_with(config);
    server.json(
        "POST",
        EPCONV,
        201,
        json!({ "conversationController": CONV }),
    );
    let mut p = params();
    p.thread_id = "";
    p.tenant_id = "";
    let md = json!({ "meetingCode": "1", "passcode": "p" });
    resolve_meeting_code(&http(), EPCONV, &p, &md)
        .await
        .unwrap();
    create_conversation(&http(), EPCONV, &p).await.unwrap();
    let sent = server.requests_to(EPCONV);
    assert_eq!(sent[0].header("x-skypetoken"), Some("test-ic3"));
    assert_eq!(sent[0].header("authorization"), None);
    let body = sent[0].json();
    assert_eq!(
        body["meetingPreferences"],
        json!({ "shouldResurrect": "resurrect" })
    );
    assert!(body["conversationRequest"]["applicationType"].is_string());
    assert!(sent[1].json()["conversationRequest"]["applicationType"].is_string());
}

#[tokio::test]
async fn inviting_someone_rings_them_with_the_call_modalities() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json("POST", &format!("{CONV}/add"), 200, json!({}));
    invite_user(
        &http(),
        &format!("{CONV}?x=1"),
        &params(),
        "8:orgid:b",
        true,
    )
    .await
    .unwrap();
    invite_user(&http(), CONV, &params(), "8:orgid:c", false)
        .await
        .unwrap();
    let sent = server.requests_to(&format!("{CONV}/add"));
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].url, format!("{CONV}/add?x=1"));
    assert_conversation_headers(&sent[0]);
    let video = sent[0].json();
    assert_eq!(video["participants"]["to"][0]["id"], "8:orgid:b");
    assert_eq!(
        video["participantInvitationData"],
        json!({ "callModalities": ["Audio", "Video"], "callDirection": "Outgoing" })
    );
    assert_eq!(
        video["callInvitation"]["callModalities"],
        json!(["Audio", "Video"])
    );
    let audio = sent[1].json();
    assert_eq!(sent[1].url, format!("{CONV}/add"));
    assert_eq!(audio["callInvitation"]["callModalities"], json!(["Audio"]));
    server.on("POST", &format!("{CONV}/add"), |_| {
        Reply::text(404, "no user")
    });
    let err = invite_user(&http(), CONV, &params(), "8:orgid:x", false)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("User invite failed (404"));
}

#[tokio::test]
async fn watching_a_call_subscribes_without_joining() {
    let server = MockServer::start();
    let _client = server.sign_in();
    server.json(
        "POST",
        CONV,
        200,
        json!({ "roster": { "participants": { "8:orgid:a": {} } } }),
    );
    let body = subscribe_conversation(&http(), CONV, &params())
        .await
        .unwrap();
    assert!(body.contains("8:orgid:a"));
    let req = &server.requests_to(CONV)[0];
    assert_conversation_headers(req);
    let sent = req.json();
    assert!(sent.get("callInvitation").is_none());
    assert_eq!(
        sent["conversationRequest"]["roster"]["rosterUpdate"],
        tc("subscription/rosterUpdate/")
    );
    assert_eq!(
        sent["conversationRequest"]["links"]["conversationEnd"],
        tc("subscription/conversationEnd/")
    );
    let long = "x".repeat(1000);
    server.on("POST", CONV, move |_| Reply::text(403, &long));
    let err = subscribe_conversation(&http(), CONV, &params())
        .await
        .unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("Subscribing to the call failed (403"), "{msg}");
    // The service's answer is cut short in the error.
    assert!(msg.len() < 500, "{}", msg.len());
}

#[tokio::test]
async fn leaving_says_why_the_call_ended() {
    let server = MockServer::start();
    let _client = server.sign_in();
    let leave = format!("{CONV}/leave");
    server.json("POST", &leave, 200, json!({}));
    leave_conversation(&http(), &leave, &params(), 487)
        .await
        .unwrap();
    let req = &server.requests_to(&leave)[0];
    assert_conversation_headers(req);
    assert_eq!(
        req.json(),
        json!({
            "participants": { "from": { "id": ME, "displayName": "Test User", "endpointId": "ep-1",
                "participantId": "part-1", "languageId": "en-US" } },
            "conversationTransactionEnd": { "reason": "noError", "code": 0,
                "phrase": "ConversationEndNoModalityConnected" },
            "callTransactionEnd": { "code": 487, "subCode": 0,
                "phrase": "CallEndReasonLocalUserInitiated", "resultCategories": ["Success"] }
        })
    );
    server.on("POST", &leave, |_| Reply::status(404));
    let err = leave_conversation(&http(), &leave, &params(), 408)
        .await
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("Leaving the conversation failed (404")
    );
    let err = leave_conversation(&http(), "https://evil.example/leave", &params(), 0)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("not a Teams service link"));
    assert_eq!(server.requests_to("https://evil.example").len(), 0);
}
