//! Putting the chat list's sections in a new order, against the local
//! test server.

use super::*;
use crate::test_support::{MockServer, TENANT, signed_in_config};
use serde_json::json;

const AMER: &str =
    "https://teams.microsoft.com/api/csa/amer/api/v1/teams/users/me/conversationFolders";

#[tokio::test]
async fn sections_are_reordered_with_the_version() {
    let server = MockServer::start();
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
    let client = server.sign_in_with(c);
    server.json("POST", AMER, 200, json!({}));
    reorder_folders(&client, 7, &["f-b".into(), "f-a".into()])
        .await
        .unwrap();
    let sent: Vec<serde_json::Value> = server.requests_to(AMER).iter().map(|r| r.json()).collect();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0],
        reorder_folders_body(7, &["f-b".into(), "f-a".into()])
    );
    assert_eq!(sent[0]["folderHierarchyVersion"], 7);
    assert_eq!(sent[0]["actions"][0]["action"], "ReorderFolders");
}
