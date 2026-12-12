//! Search suggestions' People and Channel rows, and groups OST doesn't show.

use super::*;
use serde_json::json;

fn me() -> Me {
    Me {
        oid: "11111111-2222-3333-4444-555555555555".into(),
        mri: "8:orgid:11111111-2222-3333-4444-555555555555".into(),
        mail: "me@example.test".into(),
        name: "Me".into(),
    }
}

#[test]
fn a_person_suggestion_is_named_by_their_teams_id() {
    let r = json!({
        "PeopleType": "Person",
        "ExternalDirectoryObjectId": "AAAAAAAA-0000-0000-0000-000000000001",
        "DisplayName": "Ann Example",
        "UserPrincipalName": "ann@example.test",
        "JobTitle": "Engineer",
    });
    let p = convert("People", &r, "ann", &me(), &Names::new()).unwrap();
    assert_eq!(p["mri"], "8:orgid:aaaaaaaa-0000-0000-0000-000000000001");
    assert_eq!(p["oid"], "aaaaaaaa-0000-0000-0000-000000000001");
    // Not a person OST can name (a bare group, say): no row.
    let group = json!({"PeopleType": "Group", "DisplayName": "All"});
    assert!(convert("People", &group, "all", &me(), &Names::new()).is_none());
}

#[test]
fn a_channel_suggestion_carries_its_team() {
    let r = json!({
        "ThreadId": "19:c@thread.tacv2", "GroupId": "g1", "Name": "Design",
        "TeamName": "Product", "ChannelType": "Private",
    });
    let c = convert("Channel", &r, "des", &me(), &Names::new()).unwrap();
    assert_eq!(
        c,
        json!({"kind": "channel", "thread": "19:c@thread.tacv2", "group": "g1",
               "title": "Design", "sub": "Product", "ctype": "Private"})
    );
    assert!(convert("Bookmark", &r, "des", &me(), &Names::new()).is_none());
}

/// A file's line: who created it, who shared it (in Outlook for a classic
/// attachment), or a channel file's team and folder; Loop and Fluid open
/// their reader address.
#[test]
fn a_files_line_says_who_made_or_shared_it_or_where_it_is() {
    let row = |v: serde_json::Value| convert("File", &v, "q", &me(), &Names::new()).unwrap();
    let created = row(
        json!({"FileName": "a.docx", "FileExtension": "DOCX", "Author": "Ann",
        "AccessUrl": "https://x/a.docx", "SpoUniqueId": "u1"}),
    );
    assert_eq!(created["ext"], "docx");
    assert!(created["sub"].as_str().unwrap().contains("Ann"));
    assert_eq!(created["id"], "u1");
    // Shared with you (no relationship), by name else address.
    let shared = row(
        json!({"FileName": "b.pdf", "Author": "Ann", "UserRelationshipType": "None",
        "From": {"EmailAddress": {"Address": "bob@example.test"}}, "SpoUniqueId": "u2"}),
    );
    assert!(
        shared["sub"].as_str().unwrap().contains("bob@example.test"),
        "{shared}"
    );
    assert!(!shared["sub"].as_str().unwrap().contains("Outlook"));
    let outlook = row(
        json!({"FileName": "c.pdf", "PropertyHits": ["EmailSenderName"],
        "FileSourceType": "ClassicAttachment", "From": {"EmailAddress": {"Name": "Cat"}}}),
    );
    let line = outlook["sub"].as_str().unwrap();
    assert!(line.contains("Cat") && line.contains("Outlook"), "{line}");
    // Found by its sender with no sender known: the author line stays.
    let nobody =
        row(json!({"FileName": "d.pdf", "Author": "Dee", "PropertyHits": ["EmailSenderAddress"]}));
    assert!(nobody["sub"].as_str().unwrap().contains("Dee"));
    // A channel file: team > folder, unless found by its author.
    let url = "https://contoso.sharepoint.com/sites/Product/Shared%20Documents/Design/e.pptx";
    let channel = row(
        json!({"FileName": "e.pptx", "FileSourceType": "SharepointOnline",
        "AccessUrl": url, "SourceTitle": "Product"}),
    );
    let by_author = row(
        json!({"FileName": "e.pptx", "FileSourceType": "SharepointOnline",
        "AccessUrl": url, "SourceTitle": "Product", "Author": "Eve", "PropertyHits": ["Author"]}),
    );
    assert!(by_author["sub"].as_str().unwrap().contains("Eve"));
    assert_eq!(channel["sub"], "Product > Design");
    // Loop opens its reader address; without one, its own.
    let lp = row(
        json!({"FileName": "f.loop", "FileExtension": "loop", "AccessUrl": "https://x/f",
        "AlternateAccessUrlType": "ReaderUrl", "AlternateAccessUrl": "https://reader/f"}),
    );
    assert_eq!(lp["url"], "https://reader/f");
    let lp2 = row(
        json!({"FileName": "f.loop", "FileExtension": "loop", "AccessUrl": "https://x/f",
        "AlternateAccessUrlType": "ReaderUrl"}),
    );
    assert_eq!(lp2["url"], "https://x/f");
}
