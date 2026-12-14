//! What a Teams link may name: chat and channel ids, message ids, people's
//! addresses, SharePoint file addresses.

use super::*;

#[test]
fn ids_and_addresses_are_checked_strictly() {
    for ok in [
        "19:abc@thread.v2",
        "19:a_b-c=d.e@unq.gbl.spaces",
        "48:notes",
    ] {
        assert!(valid_thread(ok), "{ok}");
    }
    for bad in [
        "no-colon",
        "1:abc@thread.v2",
        "ab:abc",
        "19:",
        "19:a<b>",
        "19:a/b",
        &format!("19:{}", "a".repeat(260)),
    ] {
        assert!(!valid_thread(bad), "{bad}");
    }
    assert!(valid_message_id("1765000000000"));
    for bad in ["", "12a", &"1".repeat(21)] {
        assert!(!valid_message_id(bad), "{bad}");
    }
    for ok in ["ann@example.test", "o'neil+x@example.co.uk"] {
        assert!(valid_user(ok), "{ok}");
    }
    for bad in [
        "ann",
        "@example.test",
        "ann@localhost",
        "ann@exa mple.test",
        "<ann>@example.test",
        &format!("{}@example.test", "a".repeat(320)),
    ] {
        assert!(!valid_user(bad), "{bad}");
    }
}

#[test]
fn only_a_tenants_sharepoint_file_is_one() {
    assert!(is_sharepoint_file(
        "https://contoso.sharepoint.com/sites/x/Shared%20Documents/a.docx"
    ));
    assert!(is_sharepoint_file(
        "https://contoso-my.sharepoint.com/personal/u/a.xlsx?web=1"
    ));
    for bad in [
        "http://contoso.sharepoint.com/a.docx",
        "https://sharepoint.com/a.docx",
        "https://.sharepoint.com/a.docx",
        "https://evil.com@contoso.sharepoint.com/a.docx",
        "https://contoso.sharepoint.com:444/a.docx",
        "https://contoso.sharepoint.com.evil.test/a.docx",
        "https://con$oso.sharepoint.com/a.docx",
    ] {
        assert!(!is_sharepoint_file(bad), "{bad}");
    }
}
