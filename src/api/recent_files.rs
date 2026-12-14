//! Your recent files, as Teams' OneDrive app and its file pickers list
//! them. Graph's `/me/drive/recent` is retired (it returns nothing after
//! November 2026, with no Graph replacement); Teams never used it. Its
//! OneDrive app (OneDrive's `filebrowser.aspx`) reads SharePoint's recent
//! files service on your OneDrive's site, `sp.RecentFileCollection.
//! DeltaSync?top=500` (captured on winpc 2026-11-25), and leaves out what
//! OneDrive's `isInvalidOdbRecentItem` rejects: hidden or deleted files,
//! files never opened, folders other than OneNote notebooks, images,
//! classic attachments, other sources and a few file types. Home also
//! shows the service's top files (`GetRecentFiles?top=40`), which hold a
//! few DeltaSync leaves out (`merge_home`). The rows come newest opened
//! first.

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::{Value, json};

use super::client::TeamsClient;
use super::drive::DriveItem;
use super::sharing;

/// One recent file.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Recent {
    /// The file's name ("ost-share-test.txt"; a notebook's folder name).
    pub name: String,
    /// The name Teams shows: without the extension, or the title.
    pub title: String,
    /// Extension, lowercase; "one" for a OneNote notebook.
    pub kind: String,
    pub notebook: bool,
    /// OneDrive's type for it (Visualization.Type: "Word", "Pdf",
    /// "Fluid", "Folder", …), which its filter pills match.
    pub vis_type: String,
    /// A folder (OneDrive also counts "Other" items of a folder content
    /// type), not a notebook.
    pub folder: bool,
    /// The file's address in its library.
    pub web_url: String,
    /// Where OneDrive opens it (Doc.aspx, Loop), else `web_url`.
    pub open_url: String,
    /// Its place: the site's title ("OST Test Team"), "My Files" (or "My
    /// Whiteboards", "My Lists"), or "OST Test 3's Files" (or
    /// "…'s Whiteboards", "…'s Lists") for someone else's OneDrive.
    pub location: String,
    /// When you last opened it (ISO).
    pub opened: String,
    /// The Owner column.
    pub owner: String,
    pub size: u64,
    /// The file's last change (ISO) and who made it.
    pub modified: String,
    pub modified_by: String,
    /// The Activity column, when there is one.
    pub activity: Option<Activity>,
    /// SharePoint's address for it.
    pub site_url: String,
    pub site_id: String,
    pub web_id: String,
    pub list_id: String,
    pub list_item_id: String,
    pub unique_id: String,
}

/// The recent service's activity for a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Activity {
    /// OneDrive's icon for it, as OST names them: "edit", "comment",
    /// "commentResponse", "share", "mention", "createTask", "view",
    /// "attach", "trending", "calendar", or "" (none).
    pub kind: String,
    /// OneDrive's ActivityType (1 frequently opened, 2 recently opened, 3
    /// weekly opened, 9 shared with you, …). Home's Activity column leaves
    /// out 1 to 3 and Shared's 3, but a narrow list's Name cell names them
    /// ("You recently opened this"; TASK-0414).
    pub activity_type: u64,
    /// The message with the people's names in ("OST Test 3 shared this in
    /// a Teams chat").
    pub text: String,
    /// The raw message ("{0} edited this") and its first person.
    pub format: String,
    pub user: String,
    /// When (ISO).
    pub time: String,
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn first(vals: &[&Value]) -> String {
    vals.iter()
        .map(|v| s(v))
        .find(|t| !t.is_empty())
        .unwrap_or_default()
}

/// The reply's entries (its `value` is JSON text).
pub fn entries(reply: &Value) -> Vec<Value> {
    let v: Value = match &reply["value"] {
        Value::String(t) => serde_json::from_str(t).unwrap_or_default(),
        other => other.clone(),
    };
    v["files"].as_array().cloned().unwrap_or_default()
}

/// When you last opened it (OneDrive: the user relationship's last
/// access, else the client access recorded in your mailbox).
pub fn opened(entry: &Value) -> String {
    let x = &entry["file"];
    first(&[
        &x["UserRelationship"]["LastAccessDateTime"],
        &x["ItemProperties"]["ClientAccessByMailboxOwner"]["LastAccessDateTime"],
    ])
}

/// A real GUID (OneDrive's check of SharePoint ids).
fn guid(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|g| !g.is_empty() && g != "00000000-0000-0000-0000-000000000000")
}

fn is_notebook(x: &Value) -> bool {
    x["ItemProperties"]["Default"]["ProgID"].as_str() == Some("OneNote.Notebook")
        || x["FileExtension"].as_str() == Some("note")
}

/// Why OneDrive's Home leaves an entry out (`isInvalidOdbRecentItem`,
/// with `isInvalidRecentItem` and `isInvalidODBItem`), None when it is
/// listed.
pub fn left_out(entry: &Value) -> Option<&'static str> {
    let x = &entry["file"];
    let kind = x["Visualization"]["Type"].as_str().unwrap_or_default();
    let facet = x["SharePointOnlineFacetStatus"]
        .as_str()
        .unwrap_or_default();
    let hidden = x["IsHidden"]
        .as_bool()
        .or_else(|| x["ItemProperties"]["AggregatedActivities"]["IsHidden"].as_bool())
        .unwrap_or(false);
    if hidden {
        return Some("hidden");
    }
    // A deleted file stays behind as an empty copy (links and attachments
    // whose file is gone are not counted as deleted).
    let deleted = x["IsDeleted"].as_bool().unwrap_or_else(|| {
        let link = matches!(
            x["StorageProviderContext"].as_u64().unwrap_or(0),
            5 | 6 | 8 | 9 | 11 | 12
        );
        let gone = facet == "NotPresent" || facet == "Partial";
        !(gone && link) && x["IsEmptyCopy"].as_bool().unwrap_or(false)
    });
    if deleted {
        return Some("deleted");
    }
    if !facet.is_empty() && facet != "Present" {
        return Some("NotPresent");
    }
    if opened(entry).is_empty() {
        return Some("NotOpened");
    }
    if kind == "Folder" && !is_notebook(x) {
        return Some("Folder");
    }
    if kind == "Image" {
        return Some("Image");
    }
    if s(&x["SubstrateContentDomainId"]).is_empty()
        && kind != "GenericList"
        && kind != "Playlist"
        && !sp_ids(x)
    {
        return Some("ClassicAttachment");
    }
    let source = x["Source"].as_str().unwrap_or_default();
    if !source.is_empty() && source != "SharePoint" && source != "OneDriveForBusiness" {
        return Some("Source");
    }
    invalid_odb(x)
}

/// A real GUID for each of SharePoint's ids (OneDrive's check).
pub(crate) fn sp_ids(x: &Value) -> bool {
    let sp = &x["SharePointItem"];
    guid(&sp["SiteId"]) && guid(&sp["WebId"]) && guid(&sp["ListId"]) && guid(&sp["UniqueId"])
}

/// OneDrive's `isInvalidODBItem` over an entry's `file`: why a OneDrive
/// for work list leaves it out, None when it may be listed.
pub(crate) fn invalid_odb(x: &Value) -> Option<&'static str> {
    let kind = x["Visualization"]["Type"].as_str().unwrap_or_default();
    let scd = s(&x["SubstrateContentDomainId"]);
    let ids = sp_ids(x);
    if s(&x["Visualization"]["Title"]).is_empty() {
        return Some("Missing Title property");
    }
    let container = s(&x["Visualization"]["ContainerUrl"]);
    if container
        .split('/')
        .skip(3)
        .take(2)
        .any(|seg| seg.eq_ignore_ascii_case("contentstorage"))
    {
        return Some("RaasFile");
    }
    if x["ItemProperties"]["Default"]["BaseType"].as_str() == Some("GenericList")
        && kind == "Folder"
    {
        return Some("BadListType");
    }
    let scd_item = match x["IsSCDItem"].as_bool() {
        Some(b) => b && !scd.is_empty(),
        None => !scd.is_empty() && !ids,
    };
    if scd_item {
        let app = s(&x["ContentSourceApplication"]);
        let sem = &x["ItemProperties"]["SemanticProperties"];
        let complete = ["Title", "Url", "IconUrl"]
            .iter()
            .all(|k| !s(&sem[*k]).is_empty());
        if !app.is_empty() && app != "App.SCD.Microsoft.PowerBI" || !complete {
            return Some("UnsupportedFileType");
        }
    }
    let ext = x["FileExtension"]
        .as_str()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if ["ics", "eml", "aspx"].contains(&ext.as_str()) {
        return Some("UnsupportedFileType");
    }
    None
}

/// OneDrive's icon for an activity type (its ActivityType enum mapped to
/// glyphs, as its NameMetaDataCell maps them), as OST's Activity column
/// names them.
fn activity_kind(t: u64) -> &'static str {
    match t {
        2 => "view",
        4 | 5 | 16 | 17 => "edit",
        6 | 7 | 18 | 19 => "comment",
        8 | 13 | 15 => "commentResponse",
        9 => "share",
        10 => "attach",
        11 | 12 | 20 | 21 | 26 | 27 => "mention",
        22 => "trending",
        23 => "calendar",
        28..=35 => "createTask",
        _ => "",
    }
}

fn activity(entry: &Value) -> Option<Activity> {
    let a = &entry["activity"];
    let format = s(&a["message_format"]);
    // (Home's Activity column leaves out "You recently opened this", but a
    // narrow list names it in the Name cell: kept, with its type.)
    let t = a["type"].as_u64().unwrap_or(0);
    if format.is_empty() {
        return None;
    }
    let users: Vec<String> = a["users"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|u| s(&u["display_name"]))
        .collect();
    let mut text = format.clone();
    for (i, u) in users.iter().enumerate() {
        text = text.replace(&format!("{{{i}}}"), u);
    }
    Some(Activity {
        kind: activity_kind(t).into(),
        activity_type: t,
        text,
        format,
        user: users.first().cloned().unwrap_or_default(),
        time: s(&a["timestamp"]),
    })
}

/// OneDrive's place line (its `getContainerTitle.odb`, file browser
/// bundle of 2026-11-13): a classic attachment's mail subject; on your
/// OneDrive "My Whiteboards", "My Lists" or "My Files" by the item's type;
/// on someone else's OneDrive "{owner}'s Whiteboards", "{owner}'s Lists"
/// or "{owner}'s Files" the same way; anywhere else the container's title.
fn location(x: &Value, personal: &str) -> String {
    let kind = s(&x["Visualization"]["Type"]);
    let list = matches!(kind.as_str(), "GenericList" | "Playlist" | "Lists");
    // ClassicAttachment (2) and ClassicAttachmentInCalendar (7).
    if matches!(x["StorageProviderContext"].as_u64(), Some(2 | 7)) {
        return s(&x["ItemProperties"]["Shared"]["SubjectProperty"]);
    }
    let site = s(&x["SharePointItem"]["SitePath"]);
    let trim = |u: &str| u.trim_end_matches('/').to_ascii_lowercase();
    if !personal.is_empty() && trim(&site) == trim(personal) {
        return if kind == "Whiteboard" {
            "My Whiteboards"
        } else if list {
            "My Lists"
        } else {
            "My Files"
        }
        .into();
    }
    let title = first(&[
        &x["Visualization"]["ContainerTitle"],
        &x["ItemProperties"]["SemanticProperties"]["ContainerName"],
    ]);
    if title.is_empty() {
        return title;
    }
    let class = s(&x["SharePointItem"]["ContentClass"]).to_ascii_lowercase();
    let onedrive = match x["Source"].as_str().filter(|v| !v.is_empty()) {
        Some(source) => source == "OneDriveForBusiness",
        None => {
            class == "sts_listitem_mysitedocumentlibrary"
                || class == "sts_list_genericlist"
                    && s(&x["Visualization"]["AccessUrl"]).contains("/personal/")
        }
    };
    if !onedrive {
        title
    } else if list {
        format!("{title}'s Lists")
    } else if kind == "Whiteboard" {
        format!("{title}'s Whiteboards")
    } else {
        format!("{title}'s Files")
    }
}

/// One listed entry; `personal` is your OneDrive's site.
pub fn parse(entry: &Value, personal: &str) -> Recent {
    let x = &entry["file"];
    let sp = &x["SharePointItem"];
    let name = s(&x["FileName"]);
    let notebook = is_notebook(x);
    let ext = s(&x["FileExtension"]).to_ascii_lowercase();
    let kind = x["Visualization"]["Type"].as_str().unwrap_or_default();
    let folder =
        kind == "Folder" || kind == "Other" && s(&sp["ContentTypeId"]).starts_with("0x0120");
    // OneDrive's name: a folder's name, a file's name without its
    // extension, else the title.
    let title = if folder {
        name.clone()
    } else {
        match name.rsplit_once('.') {
            Some((stem, e)) if !ext.is_empty() && e.eq_ignore_ascii_case(&ext) => stem.to_string(),
            _ => first(&[&x["Visualization"]["Title"], &x["FileName"]]),
        }
    };
    let web_url = first(&[
        &sp["FileUrl"],
        &x["ItemProperties"]["Default"]["DocumentLink"],
    ]);
    Recent {
        title,
        vis_type: if notebook {
            "OneNote".into()
        } else {
            kind.to_string()
        },
        kind: if notebook { "one".into() } else { ext },
        notebook,
        folder: folder && !notebook,
        open_url: first(&[
            &x["Visualization"]["AccessUrl"],
            &x["ItemProperties"]["SemanticProperties"]["Url"],
            &sp["FileUrl"],
        ]),
        web_url,
        location: location(x, personal),
        opened: opened(entry),
        owner: s(&x["Document"]["Author"]),
        size: x["FileSize"].as_u64().unwrap_or(0),
        modified: s(&x["FileModifiedTime"]),
        modified_by: s(&sp["ModifiedByDisplayName"]),
        activity: activity(entry),
        site_url: s(&sp["SitePath"]),
        site_id: s(&sp["SiteId"]),
        web_id: s(&sp["WebId"]),
        list_id: s(&sp["ListId"]),
        list_item_id: s(&sp["ListItemId"]),
        unique_id: s(&sp["UniqueId"]),
        name,
    }
}

/// The listed files of a reply, newest opened first.
pub fn listed(reply: &Value, personal: &str) -> Vec<Recent> {
    let mut rows: Vec<Recent> = entries(reply)
        .iter()
        .filter(|e| left_out(e).is_none())
        .map(|e| parse(e, personal))
        .collect();
    // ISO times in UTC sort as text; parse anyway for odd offsets.
    let key = |r: &Recent| {
        crate::clock::parse_instant(&r.opened)
            .map(crate::clock::millis)
            .unwrap_or(0)
    };
    rows.sort_by_key(|r| std::cmp::Reverse(key(r)));
    rows
}

/// Your OneDrive's recent files service's reply, and your OneDrive's
/// site.
pub async fn fetch_reply(client: &TeamsClient) -> Result<(Value, String)> {
    let personal = super::quick_access::personal_site(client).await?;
    let reply = sharing::get_with(
        &format!("{personal}/_api/sp.RecentFileCollection.DeltaSync?top=500"),
        &[("accept", "application/json")],
    )
    .await
    .context("Recent files")?;
    Ok((reply, personal))
}

/// The file types OneDrive's Home asks the recent service for (its
/// `recentEdgeworthSupport.odb` apps).
pub const HOME_APPS: &str =
    "Word,Excel,PowerPoint,OneNote,Pdf,Video,Visio,Fluid,Playlist,Whiteboard,Lists";

/// The entries of `sp.RecentFileCollection.GetRecentFiles` (its `value`
/// is JSON text of an array; DeltaSync's holds `{files}`).
pub fn top_entries(reply: &Value) -> Vec<Value> {
    let v: Value = match &reply["value"] {
        Value::String(t) => serde_json::from_str(t).unwrap_or_default(),
        other => other.clone(),
    };
    match v {
        Value::Array(a) => a,
        other => other["files"].as_array().cloned().unwrap_or_default(),
    }
}

/// OneDrive's Home list (RecentDataManager, file browser bundle
/// 2026-11-13): it shows the recent service's top files
/// (`GetRecentFiles?top=40`) and adds DeltaSync's, each file once (by its
/// `Id`). The top files hold some DeltaSync leaves out: a chat's Loop
/// notes (`loop_loopThread.loop` in its chat's container) and a recap's
/// Highlights pages in Meeting Artifacts (seen with ost-test1 2026-11-27).
/// The result is shaped as DeltaSync's reply.
pub fn merge_home(delta: &Value, top: &Value) -> Value {
    let mut files = entries(delta);
    let mut seen: std::collections::HashSet<String> = files
        .iter()
        .map(|e| s(&e["file"]["Id"]))
        .filter(|id| !id.is_empty())
        .collect();
    for e in top_entries(top) {
        let id = s(&e["file"]["Id"]);
        if id.is_empty() || seen.insert(id) {
            files.push(e);
        }
    }
    json!({ "value": json!({ "files": files }).to_string() })
}

/// Your OneDrive's Home as Teams' OneDrive app fills it (see
/// `merge_home`), and your OneDrive's site.
pub async fn fetch_home_reply(client: &TeamsClient) -> Result<(Value, String)> {
    let personal = super::quick_access::personal_site(client).await?;
    let prefer = format!("useSmartCache, filetypes=\"{HOME_APPS}\"");
    let delta_url = format!("{personal}/_api/sp.RecentFileCollection.DeltaSync?top=500");
    let top_url = format!("{personal}/_api/sp.RecentFileCollection.GetRecentFiles?top=40");
    let delta_headers = [("accept", "application/json")];
    let top_headers = [("accept", "application/json"), ("prefer", prefer.as_str())];
    let (delta, top) = tokio::join!(
        sharing::get_with(&delta_url, &delta_headers),
        sharing::get_with(&top_url, &top_headers)
    );
    let delta = delta.context("Recent files")?;
    let top = top.unwrap_or_else(|e| {
        tracing::warn!("Recent files (top): {e:#}");
        Value::Null
    });
    Ok((merge_home(&delta, &top), personal))
}

/// Your recent files from your OneDrive's recent files service.
pub async fn fetch(client: &TeamsClient) -> Result<Vec<Recent>> {
    let (reply, personal) = fetch_reply(client).await?;
    Ok(listed(&reply, &personal))
}

/// Graph's path to a recent file's drive item (by its SharePoint ids).
pub fn graph_path(r: &Recent) -> Option<String> {
    let host = r.site_url.split('/').nth(2).filter(|h| !h.is_empty())?;
    let ok = |id: &str| {
        !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
    };
    let item_ok = !r.list_item_id.is_empty() && r.list_item_id.bytes().all(|b| b.is_ascii_digit());
    let host_ok = host
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b));
    if !(ok(&r.site_id) && ok(&r.web_id) && ok(&r.list_id) && item_ok && host_ok) {
        return None;
    }
    Some(format!(
        "/sites/{host},{},{}/lists/{}/items/{}/driveItem",
        r.site_id, r.web_id, r.list_id, r.list_item_id
    ))
}

/// A recent file as the OneDrive app's rows take it, from Graph's item
/// when there is one (its ids serve the row's actions), with the recent
/// service's name, kind and addresses.
pub fn drive_item(r: &Recent, graph: Option<DriveItem>) -> DriveItem {
    let mut it = graph.unwrap_or_else(|| DriveItem {
        // Without Graph's ids: SharePoint's unique id keeps rows apart.
        id: r.unique_id.clone(),
        size: r.size,
        modified: r.modified.clone(),
        modified_by: r.modified_by.clone(),
        sharing: "Private".into(),
        // A shared folder stays a folder.
        is_folder: r.folder,
        ..Default::default()
    });
    it.name = r.name.clone();
    it.kind = r.kind.clone();
    // A notebook opens in OneNote, not as a folder.
    if r.notebook {
        it.is_folder = false;
        it.child_count = 0;
    }
    if r.notebook || it.web_url.is_empty() {
        it.web_url = r.open_url.clone();
    }
    it.sp_site = r.site_url.clone();
    it.sp_list = r.list_id.clone();
    it.sp_item = r.unique_id.clone();
    it
}

/// Graph's items for these files, in one `$batch` per 20, a few batches
/// at once (None where Graph has none).
pub async fn graph_items(client: &TeamsClient, files: &[Recent]) -> Vec<Option<DriveItem>> {
    let mut out: Vec<Option<DriveItem>> = vec![None; files.len()];
    let (at, paths): (Vec<usize>, Vec<String>) = files
        .iter()
        .enumerate()
        .filter_map(|(i, r)| graph_path(r).map(|p| (i, format!("{p}?{}", super::drive::SELECT))))
        .unzip();
    let bodies = super::drive_speed::graph_gets(client, &paths).await;
    for (i, body) in at.into_iter().zip(bodies) {
        if let Some(b) = body {
            out[i] = super::drive::parse_item(&b);
        }
    }
    out
}

/// The OneDrive app's Home rows: its recent files as drive items, with
/// Opened, Owner and Activity as Teams shows them.
pub fn home_row(r: &Recent, item: &DriveItem, now: &jiff::ZonedDateTime) -> Value {
    use super::list_rows::{activity_time, decorate};
    let local = |t: &str| crate::clock::parse_instant(t).map(crate::clock::local);
    let mut v = decorate(item, None, now);
    v["title"] = json!(r.title);
    v["location"] = json!(r.location);
    v["owner"] = json!(r.owner);
    v["vis_type"] = json!(r.vis_type);
    if let Some(t) = local(&r.opened) {
        v["modified_text"] = json!(activity_time(&t, now));
        v["modified_title"] = json!(crate::clock::format(&t, "%-m/%-d/%Y %-I:%M %p"));
    }
    if let Some(a) = &r.activity {
        let (lead, rest) = a.lead_rest();
        v["activity"] = json!({
            "kind": a.kind,
            "type": a.activity_type,
            "text": a.text,
            "lead": lead,
            "rest": rest,
            "time": local(&a.time).map(|t| activity_day(&t, now)).unwrap_or_default(),
        });
    }
    v
}

impl Activity {
    /// The message split as OneDrive draws it: the first person's name in
    /// bold ("OST Test 3"), then the rest ("shared this in a Teams chat");
    /// no name when it starts otherwise ("You edited this").
    pub fn lead_rest(&self) -> (String, String) {
        match self.format.strip_prefix("{0}") {
            Some(_) if !self.user.is_empty() && self.text.starts_with(&self.user) => (
                self.user.clone(),
                self.text[self.user.len()..].trim_start().to_string(),
            ),
            _ => (String::new(), self.text.clone()),
        }
    }
}

/// The Activity column's day on Home ("Mon", "Nov 17"): today and
/// yesterday as OneDrive words them, this week by weekday, then the date.
pub fn activity_day(t: &jiff::ZonedDateTime, now: &jiff::ZonedDateTime) -> String {
    let (day, today) = (t.date(), now.date());
    let days = crate::clock::days_between(day, today);
    if days <= 0 {
        return super::list_rows::activity_time(t, now);
    }
    if days == 1 {
        return "Yesterday".into();
    }
    if days <= 6 {
        return crate::clock::format(t, "%a");
    }
    if crate::clock::format(t, "%Y") == crate::clock::format(now, "%Y") {
        crate::clock::format(t, "%b %-d")
    } else {
        crate::clock::format(t, "%b %-d, %Y")
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str =
        "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com";

    /// Entries cut from ost-test1's DeltaSync reply (captured on winpc
    /// 2026-11-25), each with what Teams' Home did with it.
    fn reply() -> Value {
        let sp = |site: &str, id: &str| {
            json!({
            "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
            "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": id, "ListItemId": "20",
            "SitePath": site, "FileUrl": format!("{site}/Documents/f"), "ModifiedByDisplayName": "OST Test 3",
            "ContentClass": "STS_ListItem_MySiteDocumentLibrary" })
        };
        let me = "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com";
        let files = json!({ "files": [
            // Shown: opened, shared in a chat.
            { "file": { "FileName": "0.2.0 release checklist.loop", "FileExtension": "loop", "SharePointOnlineFacetStatus": "Present",
                        "IsEmptyCopy": false, "StorageProviderContext": 11, "FileSize": 1354,
                        "SharePointItem": sp("https://scnetsolutions-my.sharepoint.com/personal/ost-test3_scnetsolutions_com", "d9840407-cd62-416f-b275-829111b2ccd7"),
                        "ItemProperties": { "AggregatedActivities": { "IsHidden": false } },
                        "UserRelationship": { "LastAccessDateTime": "2026-11-25T15:31:45Z" },
                        "Visualization": { "Title": "0.2.0 release checklist", "Type": "Fluid", "ContainerTitle": "OST Test 3", "AccessUrl": "https://loop.cloud.microsoft/p/x" },
                        "Document": { "Author": "OST Test 3" } },
              "activity": { "message_format": "{0} shared this in a Teams chat", "type": 9, "users": [{ "display_name": "OST Test 3" }], "timestamp": "2026-11-23T15:11:17Z" } },
            // Left out: opened, but its file is only partly there.
            { "file": { "FileName": "OST TEST frmY Y1 1.loop", "FileExtension": "loop", "SharePointOnlineFacetStatus": "Partial",
                        "SharePointItem": sp(me, "aaaaaaaa-cd62-416f-b275-829111b2ccd7"),
                        "UserRelationship": { "LastAccessDateTime": "2026-11-24T13:09:31Z" },
                        "Visualization": { "Title": "OST TEST frmY Y1 1", "Type": "Fluid" } },
              "activity": { "message_format": "You recently opened this", "type": 2 } },
            // Left out: a recording never opened.
            { "file": { "FileName": "OST TEST 73 sync-20261121_054413UTC-Meeting Recording.mp4", "FileExtension": "mp4",
                        "SharePointOnlineFacetStatus": "Present", "SharePointItem": sp(me, "bbbbbbbb-cd62-416f-b275-829111b2ccd7"),
                        "Visualization": { "Title": "OST TEST 73 sync", "Type": "Video" } },
              "activity": { "message_format": "You recorded a meeting", "type": 9 } },
            // Shown: a notebook (a folder), opened by the client.
            { "file": { "FileName": "OST Notebook", "SharePointOnlineFacetStatus": "Present", "SharePointItem": sp(me, "cccccccc-cd62-416f-b275-829111b2ccd7"),
                        "ItemProperties": { "Default": { "ProgID": "OneNote.Notebook" }, "ClientAccessByMailboxOwner": { "LastAccessDateTime": "2026-11-16T16:21:37Z" } },
                        "Visualization": { "Title": "OST Notebook", "Type": "Folder", "ContainerTitle": "OST Test 1",
                                           "AccessUrl": format!("{me}/_layouts/15/Doc.aspx?sourcedoc=%7BCF5E%7D") },
                        "Document": { "Author": "OST Test 1" } } },
            // Left out: a plain folder.
            { "file": { "FileName": "Attachments", "SharePointOnlineFacetStatus": "Present", "SharePointItem": sp(me, "dddddddd-cd62-416f-b275-829111b2ccd7"),
                        "UserRelationship": { "LastAccessDateTime": "2026-11-20T16:43:00Z" },
                        "Visualization": { "Title": "Attachments", "Type": "Folder" } } },
            // Shown: you opened it later than the notebook; "recently
            // opened" is no Activity.
            { "file": { "FileName": "ost-share-test.txt", "FileExtension": "txt", "SharePointOnlineFacetStatus": "Present",
                        "SharePointItem": sp(me, "eeeeeeee-cd62-416f-b275-829111b2ccd7"),
                        "UserRelationship": { "LastAccessDateTime": "2026-11-20T07:16:31Z" },
                        "Visualization": { "Title": "ost-share-test", "Type": "Text", "ContainerTitle": "OST Test 1" },
                        "Document": { "Author": "OST Test 1" } },
              "activity": { "message_format": "You recently opened this", "type": 2, "timestamp": "2026-11-20T07:16:31Z" } },
            // Left out: hidden.
            { "file": { "FileName": "hidden.docx", "FileExtension": "docx", "SharePointItem": sp(me, "ffffffff-cd62-416f-b275-829111b2ccd7"),
                        "ItemProperties": { "AggregatedActivities": { "IsHidden": true } },
                        "UserRelationship": { "LastAccessDateTime": "2026-11-25T00:00:00Z" },
                        "Visualization": { "Title": "hidden", "Type": "Word" } } },
            // Left out: a photo.
            { "file": { "FileName": "p.png", "FileExtension": "png", "SharePointItem": sp(me, "11111111-cd62-416f-b275-829111b2ccd7"),
                        "UserRelationship": { "LastAccessDateTime": "2026-11-25T00:00:00Z" },
                        "Visualization": { "Title": "p", "Type": "Image" } } },
            // Left out: an attachment without SharePoint ids.
            { "file": { "FileName": "a.docx", "FileExtension": "docx",
                        "UserRelationship": { "LastAccessDateTime": "2026-11-25T00:00:00Z" },
                        "Visualization": { "Title": "a", "Type": "Word" } } }
        ] });
        json!({ "value": files.to_string() })
    }

    #[test]
    fn home_lists_what_teams_lists_in_its_order() {
        let rows = listed(&reply(), ME);
        assert_eq!(
            rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            ["0.2.0 release checklist", "ost-share-test", "OST Notebook"]
        );
        let why: Vec<_> = entries(&reply()).iter().map(left_out).collect();
        assert_eq!(
            why,
            [
                None,
                Some("NotPresent"),
                Some("NotOpened"),
                None,
                Some("Folder"),
                None,
                Some("hidden"),
                Some("Image"),
                Some("ClassicAttachment")
            ]
        );
    }

    #[test]
    fn home_adds_the_top_files_delta_sync_leaves_out() {
        let thread = |id: &str, opened: &str| {
            json!({ "file": { "Id": id, "FileName": "loop_loopThread.loop", "FileExtension": "loop",
            "SharePointOnlineFacetStatus": "Present",
            "SharePointItem": { "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
                                "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": "77c386ff-1917-48b7-82ee-65ffe353bd56",
                                "SitePath": "https://scnetsolutions.sharepoint.com/contentstorage/CSP_77c386ff-1917-48b7-82ee-65ffe353bd56",
                                "ContentClass": "STS_ListItem_DocumentLibrary" },
            "UserRelationship": { "LastAccessDateTime": opened },
            "Visualization": { "Title": "loop_loopThread", "Type": "Fluid", "ContainerUrl": "https://aka.ms/spe-openfilelocation",
                               "ContainerTitle": "IC3_TeamsContainerType_41f5f6b8-cc09-4ce4-8ad2-314170d862cd" },
            "Document": { "Author": "SharePoint App" } } })
        };
        let mut delta: Value = serde_json::from_str(reply()["value"].as_str().unwrap()).unwrap();
        delta["files"][0]["file"]["Id"] = json!("SPO@t,checklist");
        let delta = json!({ "value": delta.to_string() });
        // GetRecentFiles' value is an array; the checklist is in both.
        let top = json!({ "value": json!([thread("SPO@t,thread", "2026-11-25T21:44:21Z"),
                                          { "file": { "Id": "SPO@t,checklist" } }]).to_string() });
        let rows = listed(&merge_home(&delta, &top), ME);
        assert_eq!(
            rows.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            [
                "loop_loopThread",
                "0.2.0 release checklist",
                "ost-share-test",
                "OST Notebook"
            ]
        );
        assert_eq!(
            rows[0].location,
            "IC3_TeamsContainerType_41f5f6b8-cc09-4ce4-8ad2-314170d862cd"
        );
        assert_eq!(rows[0].owner, "SharePoint App");
        // Without the top files Home is DeltaSync's.
        assert_eq!(listed(&merge_home(&delta, &Value::Null), ME).len(), 3);
    }

    #[test]
    fn rows_carry_teams_columns() {
        let rows = listed(&reply(), ME);
        let (loop_, txt, nb) = (&rows[0], &rows[1], &rows[2]);
        assert_eq!(loop_.owner, "OST Test 3");
        assert_eq!(loop_.location, "OST Test 3's Files");
        assert_eq!(txt.location, "My Files");
        let a = loop_.activity.as_ref().unwrap();
        assert_eq!(
            (a.kind.as_str(), a.text.as_str()),
            ("share", "OST Test 3 shared this in a Teams chat")
        );
        // "You recently opened this" is kept with its type (Home's column
        // leaves it out; a narrow list's Name cell names it).
        let ta = txt.activity.as_ref().unwrap();
        assert_eq!(
            (ta.kind.as_str(), ta.activity_type, ta.text.as_str()),
            ("view", 2, "You recently opened this")
        );
        assert_eq!(
            (txt.name.as_str(), txt.kind.as_str()),
            ("ost-share-test.txt", "txt")
        );
        // The notebook opens in OneNote, from the client's access time.
        assert!(nb.notebook);
        assert_eq!(nb.kind, "one");
        assert_eq!(nb.opened, "2026-11-16T16:21:37Z");
        let it = drive_item(nb, None);
        assert!(!it.is_folder);
        assert!(it.web_url.contains("Doc.aspx"));
        assert_eq!(it.sp_item, "cccccccc-cd62-416f-b275-829111b2ccd7");
        assert_eq!(
            graph_path(nb).unwrap(),
            "/sites/scnetsolutions-my.sharepoint.com,86beb970-8c88-4ae2-acce-d51c851ec061,a3305c60-5edd-4721-8f56-1352f4b64bcf/lists/c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d/items/20/driveItem"
        );
    }

    /// The place line as OneDrive words it (DeltaSync entries captured on
    /// testpc1 2026-11-27).
    #[test]
    fn place_line_as_onedrive() {
        let me = ME;
        let theirs =
            "https://scnetsolutions-my.sharepoint.com/personal/ost-test3_scnetsolutions_com";
        let entry = |site: &str, kind: &str, class: &str, title: &str| {
            json!({ "Visualization": { "Type": kind, "ContainerTitle": title },
                    "SharePointItem": { "SitePath": site, "ContentClass": class } })
        };
        let odb = "STS_ListItem_MySiteDocumentLibrary";
        assert_eq!(
            location(&entry(theirs, "Whiteboard", odb, "OST Test 3"), me),
            "OST Test 3's Whiteboards"
        );
        assert_eq!(
            location(&entry(theirs, "Fluid", odb, "OST Test 3"), me),
            "OST Test 3's Files"
        );
        assert_eq!(
            location(&entry(theirs, "GenericList", odb, "OST Test 3"), me),
            "OST Test 3's Lists"
        );
        assert_eq!(
            location(&entry(me, "Whiteboard", odb, "OST Test 1"), me),
            "My Whiteboards"
        );
        assert_eq!(
            location(&entry(me, "Word", odb, "OST Test 1"), me),
            "My Files"
        );
        let site = "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam";
        assert_eq!(
            location(
                &entry(
                    site,
                    "Folder",
                    "STS_ListItem_DocumentLibrary",
                    "OST Test Team"
                ),
                me
            ),
            "OST Test Team"
        );
        // A classic mail attachment: its message's subject.
        let mail = json!({ "StorageProviderContext": 2, "ItemProperties": { "Shared": { "SubjectProperty": "Re: plan" } } });
        assert_eq!(location(&mail, me), "Re: plan");
    }

    #[test]
    fn graph_paths_take_only_ids() {
        let mut r = listed(&reply(), ME).remove(0);
        r.list_item_id = "20/../x".into();
        assert!(graph_path(&r).is_none());
    }

    #[test]
    fn home_words_times_as_teams() {
        let at = |s: &str| crate::clock::local(crate::clock::parse_instant(s).unwrap());
        let now = &at("2026-11-25T12:00:00-08:00");
        assert_eq!(activity_day(&at("2026-11-23T07:11:17-08:00"), now), "Mon");
        assert_eq!(
            activity_day(&at("2026-11-17T07:11:17-08:00"), now),
            "Nov 17"
        );
        assert_eq!(
            activity_day(&at("2026-11-24T07:11:17-08:00"), now),
            "Yesterday"
        );
    }
}

#[cfg(test)]
#[path = "recent_files_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "recent_files_lists_tests.rs"]
mod lists_tests;
