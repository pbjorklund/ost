//! Whether Interpreter is ours to turn on, against the engine's test
//! server: the meeting policy, a Copilot licence, and "for everyone".

use super::*;
use teams_cli::test_support::{MockServer, Reply, signed_in_config};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";

fn signed_in(server: &MockServer, copilot: bool) {
    let mut c = signed_in_config();
    c.set_license_details(json!({ "isCopilot": copilot }));
    server.mint_tokens();
    server.sign_in_with(c);
}

fn policy(server: &MockServer, ai: Option<&str>) {
    let value = match ai {
        Some(v) => json!({ "aiInterpreter": v }),
        None => json!({}),
    };
    server.json(
        "POST",
        &format!("{MT}/beta/users/effectivePolicies"),
        200,
        json!({ "policies": [{ "policyName": "teamsMeetingPolicy", "policyValue": value }] }),
    );
}

#[tokio::test]
async fn interpreter_follows_the_policy_and_the_licence() {
    let server = MockServer::start();
    // Enabled with a Copilot licence: yours to turn on.
    signed_in(&server, true);
    policy(&server, Some("Enabled"));
    assert!(interpreter_available(false).await);
    // Without the licence: only when the meeting has it on for everyone.
    signed_in(&server, false);
    assert!(!interpreter_available(false).await);
    assert!(interpreter_available(true).await);
    // The policy unset: for everyone only.
    policy(&server, None);
    assert!(!interpreter_available(false).await);
    assert!(interpreter_available(true).await);
    // Disabled: never.
    policy(&server, Some("Disabled"));
    assert!(!interpreter_available(true).await);
    // The policy unreadable: as unset.
    server.on(
        "POST",
        &format!("{MT}/beta/users/effectivePolicies"),
        |_| Reply::status(500),
    );
    assert!(interpreter_available(true).await);
}

/// Your dial plan is read once from your effective policies.
#[tokio::test]
async fn the_dial_plan_is_read_once() {
    let server = MockServer::start();
    signed_in(&server, false);
    let url = format!("{MT}/beta/users/effectivePolicies");
    server.json(
        "POST",
        &url,
        200,
        json!({ "tenantDialPlan": { "value": { "normalizationRules": [
            { "pattern": "^(\\d{4})$", "translation": "+1425555$1" },
        ] } } }),
    );
    let before = DIAL_PLAN.read().is_ok_and(|p| p.is_some());
    load_dial_plan().await;
    if !before {
        // (Read here: its rule came with it.)
        assert!(DIAL_PLAN.read().unwrap().as_ref().unwrap().has_rules());
    }
    let asked = server.requests_to(&url).len();
    assert_eq!(asked, usize::from(!before));
    // Read already: nothing asked again.
    load_dial_plan().await;
    assert_eq!(server.requests_to(&url).len(), asked);
}

const G: &str = "https://graph.microsoft.com/v1.0";

fn graph_item(id: &str, name: &str) -> serde_json::Value {
    json!({
        "id": id, "name": name, "size": 12,
        "lastModifiedDateTime": "2026-11-20T10:00:00Z",
        "lastModifiedBy": { "user": { "displayName": "OST Test 1" } },
        "parentReference": { "driveId": "b!d", "id": "01PARENT" },
        "file": { "mimeType": "video/mp4" },
    })
}

/// OneDrive's places as the view lists them: media and meeting recordings
/// with your favorites' ids (none to be had here); a place's failure is
/// its listing's.
#[tokio::test]
async fn onedrive_places_list_their_items_with_favorites() {
    let server = MockServer::start();
    signed_in(&server, false);
    server.json(
        "POST",
        &format!("{G}/search/query"),
        200,
        json!({ "value": [{ "hitsContainers": [{ "hits": [
            { "resource": graph_item("01P", "clip.mp4") },
        ]}]}]}),
    );
    let media = drive_place("media", "", "", &[]).await.unwrap();
    assert_eq!(media["view"], "media");
    assert_eq!(media["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        media["favorite_ids"],
        json!([]),
        "favorites unavailable: none"
    );
    server.json(
        "GET",
        &format!("{G}/me/drive/root:/Recordings:/children"),
        200,
        json!({ "value": [graph_item("01M1", "Standup.mp4")] }),
    );
    let meetings = drive_place("meetings", "", "", &[]).await.unwrap();
    assert_eq!(meetings["items"].as_array().unwrap().len(), 1);
    server.on(
        "GET",
        &format!("{G}/me/drive/root:/Recordings:/children"),
        |_| Reply::text(403, "denied"),
    );
    assert!(drive_place("meetings", "", "", &[]).await.is_err());
}

/// Pushed messages become a chat's views as a page's would; one a page
/// wouldn't show as it came means the chat is fetched instead.
#[tokio::test]
async fn pushed_messages_become_views_or_send_the_chat_to_be_fetched() {
    let server = MockServer::start();
    signed_in(&server, false);
    let message = |id: &str, kind: &str| {
        json!({
            "id": id,
            "messagetype": kind,
            "content": "<p>hello</p>",
            "from": "https://amer.ng.msg.teams.microsoft.com/v1/users/ME/contacts/8:orgid:pat",
            "imdisplayname": "Pat",
            "originalarrivaltime": "2026-12-11T10:00:00.000Z",
            "composetime": "2026-12-11T10:00:00.000Z",
        })
    };
    let views = pushed_views("19:pushed@thread.v2", vec![message("100", "RichText/Html")])
        .await
        .expect("views");
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, "100");
    assert!(views[0].text.contains("hello"), "{:?}", views[0].text);
    // A meeting's objects have no row of their own: the chat is fetched.
    assert!(
        pushed_views(
            "19:pushed@thread.v2",
            vec![
                message("101", "RichText/Html"),
                message("102", "RichText/Media_MeetingObjects"),
            ],
        )
        .await
        .is_none()
    );
}
