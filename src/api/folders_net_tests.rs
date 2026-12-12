//! The chat list's sections through the test server: the CSA address by
//! account and region, the credentials, and each change's body.

use super::*;
use crate::test_support::{MockServer, Reply, Request, TENANT, signed_in_config};
use serde_json::json;

/// The Americas' CSA folders address (the test config's chat service is
/// amer.ng.msg…).
const AMER: &str =
    "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/conversationFolders";

/// A work client of the test's own (its minted CSA token is its own) and
/// Azure AD minting `test-csa`.
fn work_client(server: &MockServer) -> TeamsClient {
    let oid = uuid::Uuid::new_v4().to_string();
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        &oid,
        Some(TENANT.into()),
        Some("Test User".into()),
        Some(format!("u-{oid}@contoso.test")),
    ));
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-csa", "token_type": "Bearer", "expires_in": 3600 }),
    );
    server.sign_in_with(c)
}

/// A personal account (Teams free).
fn personal_client(server: &MockServer) -> TeamsClient {
    use base64::Engine;
    let claims = json!({ "oid": "00000000-0000-0000-0ca2-738c364862c6", "name": "Free User",
                         "preferred_username": "free@outlook.test" });
    let jwt = format!(
        "h.{}.s",
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(claims.to_string())
    );
    let identity = crate::identity::AccountIdentity::from_personal_id_token(&jwt).unwrap();
    let mut c = signed_in_config();
    c.set_identity(identity);
    let client = server.sign_in_with(c);
    assert!(client.is_personal());
    client
}

fn the_reply() -> serde_json::Value {
    json!({
        "folderHierarchyVersion": 42,
        "conversationFolders": [
            { "id": "f-fav", "folderType": "Favorites", "name": "Favorites", "sortType": "UserDefinedCustomOrder",
              "conversationFolderItems": [{ "conversationId": "19:a@thread.v2" }, { "itemType": "Slice" }] },
            { "id": "f-mine", "folderType": "UserDefined", "name": "Mine", "sortType": "MostRecent", "isExpanded": false },
            { "id": "f-new", "folderType": "EngageCommunities", "name": "x" },
            { "id": "f-muted", "folderType": "MutedChats", "name": "MutedChats" },
        ],
        "conversationFolderOrder": ["f-mine", "f-fav"],
    })
}

fn folder(id: &str, kind: &str, title: &str) -> Folder {
    Folder {
        id: id.into(),
        kind: kind.into(),
        title: title.into(),
        sort: "MostRecent".into(),
        expanded: true,
        items: Vec::new(),
        ..Default::default()
    }
}

/// The one change request sent so far.
fn the_change(server: &MockServer) -> Request {
    let sent: Vec<Request> = server
        .requests_to(AMER)
        .into_iter()
        .filter(|r| r.method != "GET")
        .collect();
    assert_eq!(sent.len(), 1, "{sent:?}");
    sent.into_iter().next().unwrap()
}

#[tokio::test]
async fn a_work_accounts_sections_come_from_its_regions_csa() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("GET", AMER, 200, the_reply());
    let f = folders(&client).await.unwrap();
    assert_eq!(f.version, 42);
    assert_eq!(
        f.folders
            .iter()
            .map(|x| (x.id.as_str(), x.title.as_str()))
            .collect::<Vec<_>>(),
        [
            ("f-mine", "Mine"),
            ("f-fav", "Favorites"),
            ("f-new", "Communities")
        ]
    );
    assert!(!f.folders[0].expanded && f.folders[1].expanded);
    assert_eq!(f.folders[1].items, ["19:a@thread.v2"]);
    assert!(f.folders[0].is_users());
    let sent = server.requests_to(AMER);
    assert_eq!(sent[0].header("authorization"), Some("Bearer test-csa"));
    assert_eq!(
        sent[0]
            .query("supportsAdditionalSystemGeneratedFolders")
            .as_deref(),
        Some("true")
    );
    assert_eq!(sent[0].query("supportsSliceItems").as_deref(), Some("true"));
    // The token was minted for chatsvcagg.
    let minted = server.requests_to("https://login.microsoftonline.com/");
    assert!(minted[0].text().contains("chatsvcagg.teams.microsoft.com"));
}

#[tokio::test]
async fn a_personal_accounts_sections_come_from_teams_free_with_its_skype_token() {
    let server = MockServer::start();
    let client = personal_client(&server);
    let url = "https://teams.live.com/api/csa/api/v1/teams/users/me/conversationFolders";
    server.json("GET", url, 200, the_reply());
    assert_eq!(folders(&client).await.unwrap().folders.len(), 3);
    // (Not answered yet: an error.)
    assert!(
        remove_item(&client, 42, "19:a@thread.v2", "f-fav")
            .await
            .is_err()
    );
    server.json("POST", url, 200, json!({}));
    remove_item(&client, 42, "19:a@thread.v2", "f-fav")
        .await
        .unwrap();
    let sent = server.requests_to(url);
    assert!(
        sent.iter()
            .all(|r| r.header("x-skypetoken") == Some("test-skype"))
    );
    assert!(sent.iter().all(|r| r.header("authorization").is_none()));
    assert!(
        server
            .requests_to("https://login.microsoftonline.com/")
            .is_empty()
    );
}

#[tokio::test]
async fn sections_that_cannot_be_read_are_an_error() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.on("GET", AMER, |_| Reply::text(500, "down"));
    let e = folders(&client).await.unwrap_err();
    assert!(format!("{e:#}").contains("Conversation folders"), "{e:#}");
    // No token to be had: nothing is asked of the CSA.
    let server = MockServer::start();
    let client = work_client(&server);
    server.on("POST", "https://login.microsoftonline.com/", |_| {
        Reply::json(
            400,
            json!({ "error": "invalid_grant", "error_description": "expired" }),
        )
    });
    assert!(folders(&client).await.is_err());
    assert!(server.requests_to(AMER).is_empty());
}

#[tokio::test]
async fn expanding_a_section_puts_it_with_its_server_name() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    set_expanded(
        &client,
        7,
        &folder("t~u~Favorites", "Favorites", "Favorites"),
        false,
    )
    .await
    .unwrap();
    let r = the_change(&server);
    assert_eq!(
        r.path(),
        "/api/csa/amer/api/v1/teams/users/me/conversationFolders/t%7Eu%7EFavorites"
    );
    assert_eq!(
        r.json(),
        json!({ "folderHierarchyVersion": 7, "folderName": "Favorites", "isExpanded": false, "sortType": "MostRecent" })
    );
    assert_eq!(r.header("authorization"), Some("Bearer test-csa"));
    assert_eq!(r.query("supportsSliceItems").as_deref(), Some("true"));
}

#[tokio::test]
async fn a_users_section_keeps_its_own_name_and_can_be_renamed() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    let mine = folder("my id", "UserCreated", "My stuff");
    rename(&client, 9, &mine, "Projects", None).await.unwrap();
    let r = the_change(&server);
    assert!(r.path().ends_with("/my%20id"), "{}", r.path());
    assert_eq!(
        r.json(),
        json!({ "folderHierarchyVersion": 9, "folderName": "Projects", "isExpanded": true, "sortType": "MostRecent" })
    );
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    set_expanded(&client, 9, &mine, true).await.unwrap();
    assert_eq!(the_change(&server).json()["folderName"], "My stuff");
}

#[tokio::test]
async fn collapse_all_patches_the_expanded_state() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PATCH", AMER, 200, json!({}));
    set_all_expanded(&client, 3, &["a".into(), "b".into()], false)
        .await
        .unwrap();
    let r = the_change(&server);
    assert_eq!(r.method, "PATCH");
    assert!(
        r.path()
            .ends_with("/conversationFolders/batchUpdateExpandedState")
    );
    assert_eq!(
        r.json(),
        json!({ "folderHierarchyVersion": 3, "folderIds": ["a", "b"], "isExpanded": false })
    );
}

#[tokio::test]
async fn a_new_section_can_take_a_chat_from_another() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("POST", AMER, 200, json!({}));
    create(
        &client,
        5,
        "New",
        Some("19:c@thread.v2"),
        Some("f-old"),
        None,
    )
    .await
    .unwrap();
    let r = the_change(&server);
    assert!(r.path().ends_with("/conversationFolders"));
    assert_eq!(
        r.json(),
        json!({ "folderHierarchyVersion": 5, "folderName": "New", "sortType": "UserDefinedCustomOrder", "isExpanded": true,
                "actions": [{ "action": "AddFolder", "itemId": "19:c@thread.v2" },
                            { "action": "RemoveItem", "folderId": "f-old", "itemId": "19:c@thread.v2" }] })
    );
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("POST", AMER, 200, json!({}));
    create(&client, 5, "Empty", None, Some("f-old"), None)
        .await
        .unwrap();
    assert_eq!(
        the_change(&server).json()["actions"],
        json!([{ "action": "AddFolder", "itemId": null }])
    );
}

#[tokio::test]
async fn deleting_a_section_sends_the_version() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("DELETE", AMER, 200, json!({}));
    delete(&client, 11, "f/x").await.unwrap();
    let r = the_change(&server);
    assert_eq!(r.method, "DELETE");
    assert!(r.path().ends_with("/f%2Fx"), "{}", r.path());
    assert_eq!(r.json(), json!({ "folderHierarchyVersion": 11 }));
}

#[tokio::test]
async fn moving_reordering_and_removing_chats() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("POST", AMER, 200, json!({}));
    move_item(&client, 1, "19:m@thread.v2", "f-to", Some("f-from"))
        .await
        .unwrap();
    move_item(&client, 2, "19:n@thread.v2", "f-to", None)
        .await
        .unwrap();
    reorder_items(
        &client,
        3,
        "f-to",
        &["19:n@thread.v2".into(), "19:m@thread.v2".into()],
    )
    .await
    .unwrap();
    remove_item(&client, 4, "19:m@thread.v2", "f-to")
        .await
        .unwrap();
    let sent: Vec<serde_json::Value> = server.requests_to(AMER).iter().map(|r| r.json()).collect();
    assert_eq!(
        sent[0]["actions"],
        json!([{ "action": "AddItem", "folderId": "f-to", "itemId": "19:m@thread.v2", "itemIndex": 0 },
               { "action": "RemoveItem", "folderId": "f-from", "itemId": "19:m@thread.v2" }])
    );
    assert_eq!(sent[1]["actions"].as_array().unwrap().len(), 1);
    assert_eq!(sent[1]["folderHierarchyVersion"], 2);
    assert_eq!(sent[2]["actions"][0]["action"], "ReorderItems");
    assert_eq!(sent[2]["supportsSliceItems"], true);
    assert_eq!(
        sent[3],
        json!({ "folderHierarchyVersion": 4, "actions": [{ "action": "RemoveItem", "folderId": "f-to", "itemId": "19:m@thread.v2" }] })
    );
    // A refused change is an error.
    server.on("POST", AMER, |_| Reply::text(409, "version"));
    let e = remove_item(&client, 4, "19:m@thread.v2", "f-to")
        .await
        .unwrap_err();
    assert!(format!("{e:#}").contains("Conversation folders"), "{e:#}");
}

#[tokio::test]
async fn a_keyboard_drop_puts_the_chat_at_its_place_in_the_section() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("POST", AMER, 200, json!({}));
    move_item_at(&client, 7, "19:k@thread.v2", "f-to", Some("f-fav"), 2)
        .await
        .unwrap();
    move_item_at(&client, 8, "19:k@thread.v2", "f-to", None, -3)
        .await
        .unwrap();
    let sent: Vec<serde_json::Value> = server.requests_to(AMER).iter().map(|r| r.json()).collect();
    assert_eq!(
        sent[0]["actions"],
        json!([{ "action": "AddItem", "folderId": "f-to", "itemId": "19:k@thread.v2", "itemIndex": 2 },
               { "action": "RemoveItem", "folderId": "f-fav", "itemId": "19:k@thread.v2" }])
    );
    // (A place before the first is the first.)
    assert_eq!(sent[1]["actions"][0]["itemIndex"], 0);
    assert_eq!(sent[1]["folderHierarchyVersion"], 8);
}

#[test]
fn every_kind_of_section_is_titled_and_hidden_ones_left_out() {
    for (kind, title) in [
        ("QuickViews", "Quick views"),
        ("Favorites", "Favorites"),
        ("RecentChats", "Chats"),
        ("TeamsAndChannels", "Teams and channels"),
        ("EngageCommunities", "Communities"),
        ("MeetingChats", "Meeting chats"),
        ("MutedChats", "Muted chats"),
        ("HiddenChannels", "Hidden channels"),
        ("UserCreated", "own name"),
    ] {
        assert_eq!(title_of(kind, "own name"), title, "{kind}");
    }
    assert!(shown("Favorites", false));
    assert!(!shown("Favorites", true));
    for hidden in ["MeetingChats", "MutedChats", "HiddenChannels", "Unknown"] {
        assert!(!shown(hidden, false), "{hidden}");
    }
    assert!(folder("x", "UserDefined", "t").is_users());
    assert!(!folder("x", "QuickViews", "t").is_users());
    // An empty reply: no sections, version 0.
    assert_eq!(folders_from(&json!({})), Folders::default());
}

#[test]
fn the_csa_goes_by_the_chat_services_region() {
    let mut c = signed_in_config();
    c.set_region_gtms(json!({ "chatService": "https://emea.ng.msg.teams.microsoft.com" }));
    let client = TeamsClient::for_tests(c);
    assert_eq!(
        base(&client),
        "https://teams.microsoft.com/api/csa/emea/api/v1/teams/users/me/conversationFolders"
    );
    // A chat service without a host part: the Americas'.
    let mut c = signed_in_config();
    c.set_region_gtms(json!({ "chatService": "no-scheme" }));
    let client = TeamsClient::for_tests(c);
    assert!(base(&client).starts_with("https://teams.microsoft.com/api/csa/amer/"));
    assert_eq!(encode("a b+c"), "a%20b%2Bc");
}

#[tokio::test]
async fn a_sections_view_sort_and_display_change_only_what_was_picked() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    update_folder(
        &client,
        9,
        &folder("f-fav", "Favorites", "Favorites"),
        None,
        Some("UnreadOnly"),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        the_change(&server).json(),
        json!({ "folderHierarchyVersion": 9, "supportsAdditionalSystemGeneratedFolders": true, "supportsSliceItems": true, "viewType": "UnreadOnly" })
    );
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    update_folder(
        &client,
        10,
        &folder("f-tc", "TeamsAndChannels", "Teams and channels"),
        None,
        None,
        Some(false),
    )
    .await
    .unwrap();
    assert_eq!(
        the_change(&server).json(),
        json!({ "folderHierarchyVersion": 10, "supportsAdditionalSystemGeneratedFolders": true, "supportsSliceItems": true, "isHierarchicalViewEnabled": false })
    );
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("PUT", AMER, 200, json!({}));
    update_folder(
        &client,
        11,
        &folder("f-mine", "UserCreated", "Mine"),
        Some("MostRecent"),
        None,
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        the_change(&server).json(),
        json!({ "folderHierarchyVersion": 11, "supportsAdditionalSystemGeneratedFolders": true, "supportsSliceItems": true, "sortType": "MostRecent" })
    );
}

#[tokio::test]
async fn a_quick_views_slice_is_shown_or_hidden_by_its_gesture() {
    let server = MockServer::start();
    let client = work_client(&server);
    server.json("POST", AMER, 200, json!({}));
    set_slice_gesture(&client, 12, "f-qv", "slice-discover", "Hide", None)
        .await
        .unwrap();
    assert_eq!(
        the_change(&server).json(),
        json!({ "folderHierarchyVersion": 12, "actions": [{ "action": "UpdateItem", "folderId": "f-qv", "itemId": "slice-discover", "selectedGesture": "Hide" }] })
    );
}

#[test]
fn a_sections_view_display_and_slices_are_read() {
    let f = folders_from(&json!({
        "folderHierarchyVersion": 3,
        "conversationFolders": [
            { "id": "f-qv", "folderType": "QuickViews", "name": "QuickViews",
              "conversationFolderItems": [
                { "conversationId": "slice-activities-replies", "itemType": "Slice", "selectedGesture": "ShowIfUnread", "firstSeenAt": 1765000000000i64 },
                { "conversationId": "slice-discover", "itemType": "Slice", "selectedGesture": "Hide", "firstSeenAt": "2026-12-01T10:00:00Z" },
                { "conversationId": "19:a@thread.v2" }] },
            { "id": "f-fav", "folderType": "Favorites", "name": "Favorites", "viewType": "UnreadOnly" },
            { "id": "f-tc", "folderType": "TeamsAndChannels", "name": "TeamsAndChannels", "isHierarchicalViewEnabled": false },
        ],
    }));
    assert_eq!(f.folders[0].slices.len(), 2);
    assert_eq!(
        f.folders[0].slices[0],
        SliceItem {
            id: "slice-activities-replies".into(),
            gesture: "ShowIfUnread".into(),
            first_seen: 1765000000000,
            first_nav: 0,
        }
    );
    assert_eq!(f.folders[0].slices[1].gesture, "Hide");
    assert_eq!(f.folders[0].slices[1].first_seen, 1796119200000);
    assert_eq!(f.folders[0].view, "All");
    assert!(f.folders[0].hierarchical);
    assert_eq!(f.folders[1].view, "UnreadOnly");
    assert!(!f.folders[2].hierarchical);
}

// Issue #400: the CSA base is the profile's chatSvcAggAfd when it names
// one. The reporter's chat service is on se.ng.msg… and its CSA on
// /api/csa/emea; OST called /api/csa/se and got 401.
#[tokio::test]
async fn the_sections_come_from_the_profiles_csa_region() {
    let server = MockServer::start();
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity::work(
        &uuid::Uuid::new_v4().to_string(),
        Some(TENANT.into()),
        Some("Test User".into()),
        Some("u-400@contoso.test".into()),
    ));
    c.set_region_gtms(json!({
        "chatService": "https://se.ng.msg.teams.microsoft.com",
        "chatSvcAggAfd": "https://teams.microsoft.com/api/csa/emea",
    }));
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({ "access_token": "test-csa", "token_type": "Bearer", "expires_in": 3600 }),
    );
    let client = server.sign_in_with(c);
    let emea = "https://teams.microsoft.com/api/csa/emea/api/v1/teams/users/me/conversationFolders";
    server.json("GET", emea, 200, json!({"folderHierarchyVersion": 7, "conversationFolders": [], "conversationFolderOrder": []}));
    assert_eq!(folders(&client).await.unwrap().version, 7);
    assert_eq!(server.requests_to(emea).len(), 1);
    assert!(
        server
            .requests_to("https://teams.microsoft.com/api/csa/se/")
            .is_empty()
    );
}
