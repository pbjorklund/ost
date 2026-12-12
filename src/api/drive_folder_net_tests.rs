//! A folder as Graph has it and an item found by name, through the test
//! server.

use super::*;
use crate::test_support::{MockServer, Reply};
use serde_json::json;

const G: &str = "https://graph.microsoft.com/v1.0";

fn item_json(id: &str, name: &str) -> serde_json::Value {
    json!({
        "id": id, "name": name, "size": 3,
        "lastModifiedDateTime": "2026-11-20T10:00:00Z",
        "parentReference": { "driveId": "b!d", "id": "01PARENT" },
        "file": { "mimeType": "text/plain" },
    })
}

#[tokio::test]
async fn a_folder_comes_whole_from_your_drive_a_library_or_an_item() {
    let server = MockServer::start();
    let client = server.sign_in();
    let me_root = json!({"id": "01ROOT", "root": {}, "webUrl": "https://x/Documents"});
    server.json("GET", &format!("{G}/me/drive/root?"), 200, me_root.clone());
    server.json(
        "GET",
        &format!("{G}/drives/b!lib/root?"),
        200,
        json!({"id": "02ROOT", "root": {}}),
    );
    server.json(
        "GET",
        &format!("{G}/drives/b!lib/items/01F?"),
        200,
        json!({"id": "01F", "sharepointIds": {"listId": "L"}}),
    );
    assert_eq!(folder_json(&client, "", "").await.unwrap(), me_root);
    assert_eq!(
        folder_json(&client, "b!lib", "").await.unwrap()["id"],
        "02ROOT"
    );
    assert_eq!(
        folder_json(&client, "b!lib", "01F").await.unwrap()["sharepointIds"]["listId"],
        "L"
    );
    let r = &server.requests_to(&format!("{G}/me/drive/root?"))[0];
    assert_eq!(
        r.query("$select").as_deref(),
        Some("id,name,root,parentReference,sharepointIds,webUrl")
    );
    // Ids that aren't Graph's never reach it.
    assert!(folder_json(&client, "../x", "").await.is_err());
    assert!(folder_json(&client, "b!lib", "a/b").await.is_err());
    assert_eq!(server.requests().len(), 3);
    // Graph's failure.
    server.on("GET", &format!("{G}/drives/b!gone/"), |_| {
        Reply::status(404)
    });
    assert!(folder_json(&client, "b!gone", "").await.is_err());
}

#[tokio::test]
async fn an_item_is_found_by_name_in_its_folder() {
    let server = MockServer::start();
    let client = server.sign_in();
    server.json(
        "GET",
        &format!("{G}/me/drive/root:/"),
        200,
        item_json("01A", "notes.txt"),
    );
    server.json(
        "GET",
        &format!("{G}/drives/b!lib/root:/"),
        200,
        item_json("02A", "plan.txt"),
    );
    server.json(
        "GET",
        &format!("{G}/drives/b!lib/items/01F:/"),
        200,
        item_json("03A", "deep.txt"),
    );
    assert_eq!(
        child(&client, "", "", "notes.txt").await.unwrap().name,
        "notes.txt"
    );
    assert_eq!(
        child(&client, "b!lib", "", "plan.txt").await.unwrap().id,
        "02A"
    );
    assert_eq!(
        child(&client, "b!lib", "01F", "deep.txt").await.unwrap().id,
        "03A"
    );
    let r = &server.requests_to(&format!("{G}/me/drive/root:/"))[0];
    assert!(r.url.contains("notes.txt:"), "{}", r.url);
    // A name with a space goes as one path segment.
    child(&client, "", "", "my notes.txt").await.unwrap();
    let last = server.requests().pop().unwrap();
    assert!(!last.url.contains(' '), "{}", last.url);
    // A bad id, or an answer that isn't an item.
    assert!(child(&client, "b!lib", "..", "x").await.is_err());
    server.json("GET", &format!("{G}/drives/b!empty/root:/"), 200, json!({}));
    let e = child(&client, "b!empty", "", "x").await.unwrap_err();
    assert!(format!("{e:#}").contains("didn't come back"), "{e:#}");
}
