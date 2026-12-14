//! OneDrive's Home for entries the other tests don't have: lists and
//! playlists with no SharePoint ids, OneDrive for work's own source, a
//! container in Microsoft's content storage, a list's folder, and Power BI
//! and other SCD items.

use super::*;
use serde_json::json;

/// An opened entry whose `file` is `x` (with a title).
fn entry(mut x: Value) -> Value {
    x["UserRelationship"] = json!({"LastAccessDateTime": "2026-12-01T10:00:00Z"});
    if x["Visualization"]["Title"].is_null() {
        x["Visualization"]["Title"] = json!("Item");
    }
    json!({ "file": x })
}

#[test]
fn lists_and_playlists_need_no_sharepoint_ids() {
    for kind in ["GenericList", "Playlist"] {
        let e = entry(json!({"Visualization": {"Type": kind}, "Source": "OneDriveForBusiness"}));
        assert_eq!(left_out(&e), None, "{kind}");
    }
    // Anything else without them is an attachment.
    let e = entry(json!({"Visualization": {"Type": "Word"}}));
    assert_eq!(left_out(&e), Some("ClassicAttachment"));
}

#[test]
fn onedrive_leaves_out_storage_files_list_folders_and_incomplete_scd_items() {
    let ids = json!({"SiteId": "11111111-1111-1111-1111-111111111111",
                     "WebId": "22222222-2222-2222-2222-222222222222",
                     "ListId": "33333333-3333-3333-3333-333333333333",
                     "UniqueId": "44444444-4444-4444-4444-444444444444"});
    let with = |extra: Value| {
        let mut x = json!({"Visualization": {"Type": "Word"}, "SharePointItem": ids.clone()});
        for (k, v) in extra.as_object().unwrap() {
            if k == "Visualization" {
                for (vk, vv) in v.as_object().unwrap() {
                    x["Visualization"][vk] = vv.clone();
                }
            } else {
                x[k] = v.clone();
            }
        }
        left_out(&entry(x))
    };
    assert_eq!(with(json!({})), None);
    assert_eq!(
        with(
            json!({"Visualization": {"ContainerUrl": "https://x.sharepoint.com/contentstorage/CSP_1"}})
        ),
        Some("RaasFile")
    );
    // A list's folder (a notebook isn't left out as a folder first).
    assert_eq!(
        with(
            json!({"Visualization": {"Type": "Folder"}, "FileExtension": "note",
                    "ItemProperties": {"Default": {"BaseType": "GenericList"}}})
        ),
        Some("BadListType")
    );
    // An SCD item: Power BI's with its title, address and icon is fine;
    // another app's, or one missing its icon, isn't.
    let sem =
        json!({"Title": "Sales", "Url": "https://app.powerbi.com/x", "IconUrl": "https://x/i.png"});
    let scd = |app: &str, sem: Value| {
        with(
            json!({"IsSCDItem": true, "SubstrateContentDomainId": "scd-1",
                    "ContentSourceApplication": app, "ItemProperties": {"SemanticProperties": sem}}),
        )
    };
    assert_eq!(scd("App.SCD.Microsoft.PowerBI", sem.clone()), None);
    assert_eq!(
        scd("App.SCD.Other", sem.clone()),
        Some("UnsupportedFileType")
    );
    assert_eq!(
        scd(
            "App.SCD.Microsoft.PowerBI",
            json!({"Title": "Sales", "Url": "https://x"})
        ),
        Some("UnsupportedFileType")
    );
    // Calendar items, mail and pages aren't files to open here.
    assert_eq!(
        with(json!({"FileExtension": "EML"})),
        Some("UnsupportedFileType")
    );
}
