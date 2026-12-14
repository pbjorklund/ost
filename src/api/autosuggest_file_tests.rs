//! A file suggestion's line for the shapes the other tests don't send: no
//! author, a sharer known only by address, an Outlook attachment, a
//! sharer-less match, a channel file found by its author or outside a
//! library, and Loop files without a reader address.

use super::*;

fn sub(r: Value) -> String {
    file(&r)["sub"].as_str().unwrap().to_string()
}

#[test]
fn who_made_or_shared_a_file() {
    // No author: no line.
    assert_eq!(sub(json!({"FileName": "a.docx"})), "");
    // Found by its sender's address: shared by that address.
    assert_eq!(
        sub(
            json!({"Author": "Ann", "PropertyHits": ["EmailSenderAddress"],
                   "From": {"EmailAddress": {"Address": "bob@x.test"}}, "SpoUniqueId": "f1"})
        ),
        "Shared by bob@x.test"
    );
    // An Outlook attachment (no SharePoint id).
    assert_eq!(
        sub(json!({"Author": "Ann", "PropertyHits": ["EmailSenderName"],
                   "From": {"EmailAddress": {"Name": "Bob"}}, "FileSourceType": "ClassicAttachment"})),
        "Shared by Bob in Outlook"
    );
    // Shared with you but no sharer named: who made it.
    assert_eq!(
        sub(json!({"Author": "Ann", "UserRelationshipType": "None"})),
        "Created by Ann"
    );
}

#[test]
fn a_channel_files_place_shows_unless_found_by_its_author() {
    let channel = |hits: Value, url: &str| {
        json!({"Author": "Ann", "PropertyHits": hits, "FileSourceType": "SharepointOnline",
               "SourceTitle": "Test Team", "AccessUrl": url})
    };
    let in_general = "https://x.sharepoint.com/sites/T/Shared%20Documents/General/a.docx";
    assert_eq!(sub(channel(json!([]), in_general)), "Test Team > General");
    assert_eq!(
        sub(channel(json!(["Author"]), in_general)),
        "Created by Ann"
    );
    assert_eq!(
        sub(channel(json!(["AuthorEmail"]), in_general)),
        "Created by Ann"
    );
    // Not in a document library: who made it.
    assert_eq!(
        sub(channel(
            json!([]),
            "https://x.sharepoint.com/sites/T/Pages/a.aspx"
        )),
        "Created by Ann"
    );
}

#[test]
fn a_loop_file_opens_its_reader_only_when_it_has_one() {
    let loop_file = |kind: &str, alt: &str| {
        file(&json!({"FileName": "Plan.loop", "FileExtension": "LOOP", "AccessUrl": "https://x/plan.loop",
                     "AlternateAccessUrlType": kind, "AlternateAccessUrl": alt}))["url"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert_eq!(
        loop_file("ReaderUrl", "https://x/reader"),
        "https://x/reader"
    );
    assert_eq!(loop_file("ReaderUrl", ""), "https://x/plan.loop");
    assert_eq!(
        loop_file("EditUrl", "https://x/edit"),
        "https://x/plan.loop"
    );
}
