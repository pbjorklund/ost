//! Why OneDrive's shared views leave an entry out.

use super::*;
use serde_json::json;

fn entry(file: serde_json::Value) -> serde_json::Value {
    json!({ "file": file })
}

#[test]
fn removed_unsupported_and_incomplete_entries_are_left_out() {
    let base = json!({
        "SubstrateContentDomainId": "scd-1",
        "SharePointItem": {
            "SiteId": "0a1b2c3d-0000-4000-8000-00000000000a",
            "WebId": "0a1b2c3d-0000-4000-8000-00000000000b",
            "ListId": "0a1b2c3d-0000-4000-8000-00000000000c",
            "UniqueId": "0a1b2c3d-0000-4000-8000-00000000000d",
        },
        "FileExtension": "docx",
        "Visualization": {"Type": "Word", "Title": "Plan", "ContainerUrl": "https://contoso-my.sharepoint.com/personal/x"},
        "ItemProperties": {"Shared": {"LastSharedWithMailboxOwnerDateTime": "2026-11-20T10:00:00Z"}},
    });
    assert_eq!(left_out(&entry(base.clone())), None);
    // SharePoint says it's gone (present and partial are listed).
    for (status, want) in [
        ("Deleted", Some("Removed")),
        ("Present", None),
        ("Partial", None),
    ] {
        let mut f = base.clone();
        f["SharePointOnlineFacetStatus"] = json!(status);
        assert_eq!(left_out(&entry(f)), want, "{status}");
    }
    // No substrate id and no SharePoint ids, unless it's a list or playlist.
    let mut bare = base.clone();
    bare["SubstrateContentDomainId"] = json!("");
    bare["SharePointItem"] = json!({});
    assert_eq!(left_out(&entry(bare.clone())), Some("UnsupportedFileType"));
    let mut playlist = bare.clone();
    playlist["Visualization"]["Type"] = json!("Playlist");
    assert_ne!(left_out(&entry(playlist)), Some("UnsupportedFileType"));
    // Never shared with you, a mail or page or zip, no kind, or a list.
    let mut unshared = base.clone();
    unshared["ItemProperties"]["Shared"] = json!({});
    assert_eq!(
        left_out(&entry(unshared)),
        Some("Missing required properties")
    );
    for ext in ["ics", "eml", "aspx", "zip"] {
        let mut f = base.clone();
        f["FileExtension"] = json!(ext);
        assert_eq!(
            left_out(&entry(f)),
            Some("Missing required properties"),
            "{ext}"
        );
    }
    for kind in ["", "GenericList", "Lists"] {
        let mut f = base.clone();
        f["Visualization"]["Type"] = json!(kind);
        assert_eq!(
            left_out(&entry(f)),
            Some("Missing required properties"),
            "{kind}"
        );
    }
    // OneDrive's own checks follow: no title.
    let mut untitled = base.clone();
    untitled["Visualization"]["Title"] = json!("");
    assert_eq!(left_out(&entry(untitled)), Some("Missing Title property"));
}
