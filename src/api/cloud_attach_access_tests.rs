//! Whether a 1:1 chat's other person can open a cloud file linked in a
//! message (SharePoint's CheckPermissions, as Teams checks before it shows
//! "The recipient can't access this item"), against the test server.

use super::*;
use crate::test_support::{ME_OID, MockServer};

const OTHER: &str = "22222222-3333-4444-5555-666666666666";
const GRAPH: &str = "https://graph.microsoft.com/v1.0";
const HOST: &str = "ostd-attach-access.sharepoint.com";

#[tokio::test]
async fn the_other_person_is_checked_and_you_are_not() {
    let server = MockServer::start();
    let client = server.sign_in();
    // (SharePoint's token is minted from the refresh token.)
    server.mint_tokens();
    let chat = format!("19:{ME_OID}_{OTHER}@unq.gbl.spaces");
    server.json(
        "GET",
        &format!("{GRAPH}/users/{ME_OID}"),
        200,
        json!({"mail": "me@x.test", "displayName": "Me"}),
    );
    server.json(
        "GET",
        &format!("{GRAPH}/users/{OTHER}"),
        200,
        json!({"mail": "Ann@x.test", "displayName": "Ann"}),
    );
    let check = format!(
        "https://{HOST}/personal/a_b_com/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)/CheckPermissions"
    );
    server.json(
        "POST",
        &check,
        200,
        json!({"d": {"CheckPermissions": {"results": [
            {"inputEntity": "i:0#.f|membership|ann@x.test", "hasAccess": false}
        ]}}}),
    );
    let file = CloudFile {
        site_url: format!("https://{HOST}/personal/a_b_com"),
        unique_id: "{0A1B2C3D-0000-4000-8000-00000000000A}".into(),
        list_id: "{0A1B2C3D-0000-4000-8000-00000000000B}".into(),
        ..Default::default()
    };
    let access = chat_access(&client, &chat, &file).await.unwrap();
    assert_eq!(
        access,
        ChatAccess {
            no_access: true,
            group: false
        }
    );
    // Only Ann is asked about.
    assert_eq!(
        server.requests_to(&check)[0].json(),
        json!({"recipients": [{"email": "i:0#.f|membership|ann@x.test"}]})
    );
    // A file with no SharePoint item to check: nothing asked, no warning.
    let none = chat_access(&client, &chat, &CloudFile::default())
        .await
        .unwrap();
    assert_eq!(none, ChatAccess::default());
    assert_eq!(server.requests_to(&check).len(), 1);
}
