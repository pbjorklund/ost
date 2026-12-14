//! A file already in OneDrive or SharePoint attached to a message, as
//! Teams' Attach > Attach cloud files does it (captured on winpc
//! 2026-11-13, "OST TEST 117" in a group chat and "OST TEST 118" in a
//! channel):
//! - once picked, Teams reads the item through SharePoint's v2.0 `shares`
//!   API (its ids and default link) and its `driveItem/commands` (the
//!   default link's description, which the compose card shows);
//! - on send, in a chat, it invites the chat's other members
//!   (`driveItem/invite`, the default link's role, no other options) and
//!   puts the link SharePoint answers with in the record; in a channel it
//!   invites no one and sends no link;
//! - the `properties.files` record marks the file a "reference".

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::client::TeamsClient;
use super::drive::DriveItem;
use super::sharing;

/// A picked file, ready for the compose box and the record.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CloudFile {
    pub name: String,
    /// Extension, lowercase ("txt").
    pub kind: String,
    /// The file's address ("…/Documents/ost-share-test.txt").
    pub object_url: String,
    /// Its site ("…/personal/ost-test1_scnetsolutions_com"), no slash.
    pub site_url: String,
    /// Graph's drive item id ("01BV…").
    pub item_id: String,
    pub drive_id: String,
    /// SharePoint's item id (a lowercase GUID), the record's `itemid`.
    pub unique_id: String,
    pub list_id: String,
    pub site_id: String,
    pub web_id: String,
    /// The default link's description ("Anyone with the link can edit").
    pub link_description: String,
    /// The default link's scope as Teams records it ("Anyone").
    pub scope: String,
    /// The invite's role: "write" for an edit link, else "read".
    pub role: String,
    /// A link chosen in the card's Link settings (made when it was
    /// applied): its address and id. Empty: Teams' default link, shared on
    /// send.
    #[serde(default)]
    pub share_url: String,
    #[serde(default)]
    pub share_id: String,
}

/// The record's `permissionScope` for a Link settings choice (0 anyone,
/// 1 your organisation, 2 people you choose, 3 existing access, 4 people in
/// this chat). "specificPeople" for this chat is Teams' own (OST TEST 172);
/// the others follow SharePoint's scope names.
pub fn permission_scope(scope: i64) -> &'static str {
    match scope {
        0 => "Anyone",
        1 => "Organization",
        3 => "existingAccess",
        _ => "specificPeople",
    }
}

/// The people in a chat (you too) as Link settings' picker names them:
/// (address, name, directory id).
pub async fn chat_people(client: &TeamsClient, chat_id: &str) -> Vec<(String, String, String)> {
    let mut oids = super::files::member_oids(client, chat_id)
        .await
        .unwrap_or_default();
    if let Some(me) = client.object_id() {
        oids.insert(0, me);
    }
    let mut out = Vec::new();
    for oid in oids.iter().take(50) {
        if let Ok(r) = client
            .graph_get(&format!(
                "/users/{oid}?$select=mail,userPrincipalName,displayName"
            ))
            .await
        {
            let u: Value = r.json().await.unwrap_or_default();
            let mail = [&u["mail"], &u["userPrincipalName"]]
                .into_iter()
                .map(s)
                .find(|m| !m.is_empty())
                .unwrap_or_default();
            if !mail.is_empty() {
                out.push((mail, s(&u["displayName"]), oid.clone()));
            }
        }
    }
    out
}

/// Whether the chat's other people can open a file linked in the message
/// (SharePoint's CheckPermissions for each, as Teams checks before it
/// shows "The recipient can’t access this item").
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ChatAccess {
    /// Someone can't open it.
    pub no_access: bool,
    /// The chat has more than one other person.
    pub group: bool,
}

/// [`ChatAccess`] for `f` in `chat_id`.
pub async fn chat_access(client: &TeamsClient, chat_id: &str, f: &CloudFile) -> Result<ChatAccess> {
    let me = client.object_id().unwrap_or_default().to_ascii_lowercase();
    let people: Vec<String> = chat_people(client, chat_id)
        .await
        .into_iter()
        .filter(|(_, _, oid)| oid.to_ascii_lowercase() != me)
        .map(|(mail, _, _)| mail)
        .collect();
    if people.is_empty() || f.site_url.is_empty() || f.unique_id.is_empty() {
        return Ok(ChatAccess::default());
    }
    let item = sharing::ItemRef {
        site: f.site_url.clone(),
        list: f.list_id.clone(),
        item: f.unique_id.clone(),
    };
    let checked = sharing::check_access(&item, &people).await?;
    Ok(access_of(&checked, people.len()))
}

/// The check's answer for `others` people.
pub fn access_of(checked: &[(String, bool)], others: usize) -> ChatAccess {
    ChatAccess {
        no_access: checked.iter().any(|(_, ok)| !ok),
        group: others > 1,
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn host(url: &str) -> String {
    url.split('/').take(3).collect::<Vec<_>>().join("/")
}

/// Teams' read of the item: `{host}/_api/v2.0/shares/u!…`.
pub fn shares_url(object_url: &str) -> String {
    format!(
        "{}/_api/v2.0/shares/{}/?expand=site,driveItem(select=@microsoft.graph.downloadUrl,file,id,webDavUrl,sharepointIds,eTag,publication,viewpoint/sharing,mainlink)",
        host(object_url),
        super::drive::share_id(object_url)
    )
}

/// The item under its site's v2.0 API (`…/sites/root/items/{id}/driveItem`).
fn item_api(site_url: &str, unique_id: &str) -> String {
    format!("{site_url}/_api/v2.0/sites/root/items/{unique_id}/driveItem")
}

/// The picked item, its default link and its description, from the two
/// replies Teams reads.
pub fn parse(item: &DriveItem, shares: &Value, commands: &Value) -> CloudFile {
    let d = &shares["driveItem"];
    let ids = &d["sharepointIds"];
    let link = &d["viewpoint"]["sharing"]["defaultSharingLink"];
    let edit = s(&link["role"]).eq_ignore_ascii_case("edit")
        || (link["role"].is_null() && s(&commands["invite"]["defaultType"]) == "edit");
    let kind = item
        .name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    CloudFile {
        name: item.name.clone(),
        kind,
        object_url: item.web_url.clone(),
        site_url: s(&ids["siteUrl"]).trim_end_matches('/').to_string(),
        item_id: if d["id"].is_string() {
            s(&d["id"])
        } else {
            item.id.clone()
        },
        drive_id: item.drive_id.clone(),
        unique_id: s(&ids["listItemUniqueId"]).to_ascii_lowercase(),
        list_id: s(&ids["listId"]),
        site_id: s(&ids["siteId"]),
        web_id: s(&ids["webId"]),
        link_description: s(&commands["invite"]["defaultLinkDescription"]),
        scope: s(&link["scope"]),
        role: if edit { "write" } else { "read" }.to_string(),
        ..Default::default()
    }
}

/// Read a picked file as Teams does when it lands in the compose box (a
/// Home or search pick carries only its address: Graph finds its drive).
pub async fn prepare(client: &TeamsClient, item: &DriveItem) -> Result<CloudFile> {
    // A personal OneDrive's file (Teams free's picker): its link is made
    // on send, an anyone link.
    if client.is_personal() {
        return Ok(CloudFile {
            name: item.name.clone(),
            kind: item.kind.clone(),
            object_url: item.web_url.clone(),
            item_id: item.id.clone(),
            drive_id: item.drive_id.clone(),
            link_description: super::personal_files::LINK_DESCRIPTION.into(),
            scope: "Anyone".into(),
            role: "write".into(),
            ..Default::default()
        });
    }
    let found;
    let item = if item.drive_id.is_empty() {
        let mut f = super::drive::item_by_url(client, &item.web_url)
            .await
            .unwrap_or_else(|_| item.clone());
        // Graph answers an Office file with its Doc.aspx page; the record
        // carries the file's own address, as Teams' does (OST TEST 172).
        if !item.web_url.contains("/_layouts/") {
            f.web_url = item.web_url.clone();
        }
        found = f;
        &found
    } else {
        item
    };
    let json = [("accept", "application/json")];
    let shares = sharing::get_with(&shares_url(&item.web_url), &json)
        .await
        .context("Reading the file")?;
    let ids = &shares["driveItem"]["sharepointIds"];
    let site = s(&ids["siteUrl"]).trim_end_matches('/').to_string();
    let unique = s(&ids["listItemUniqueId"]).to_ascii_lowercase();
    let commands = if site.is_empty() || unique.is_empty() {
        Value::Null
    } else {
        sharing::get_with(&format!("{}/commands", item_api(&site, &unique)), &json)
            .await
            .unwrap_or_default()
    };
    Ok(parse(item, &shares, &commands))
}

/// Teams' invite of a chat's other members.
pub fn invite_body(emails: &[String], role: &str) -> Value {
    json!({
        "recipients": emails.iter().map(|e| json!({ "email": e })).collect::<Vec<_>>(),
        "roles": [role]
    })
}

/// The link and its id from the invite's reply.
pub fn invited_link(reply: &Value) -> (String, String) {
    let p = reply["value"]
        .as_array()
        .and_then(|v| v.iter().find(|p| p["link"]["webUrl"].is_string()));
    p.map(|p| (s(&p["link"]["webUrl"]), s(&p["id"])))
        .unwrap_or_default()
}

/// The chiclet's breadcrumbs: the site address's last two segments
/// (".../personal/ost-test1_scnetsolutions_com" is "personal" and
/// "ost-test1_scnetsolutions_com").
pub fn breadcrumbs(site_url: &str) -> Value {
    let path: Vec<&str> = site_url
        .splitn(4, '/')
        .nth(3)
        .unwrap_or_default()
        .split('/')
        .filter(|p| !p.is_empty())
        .collect();
    let (team, channel) = match path.as_slice() {
        [.., a, b] => (*a, *b),
        [a] => (*a, ""),
        [] => ("", ""),
    };
    json!({ "sourceChannelName": channel, "sourceTeamName": team })
}

/// The `properties.files` entry Teams sends: `share` is the invite's link
/// and its id (empty in a channel), `channel` a channel post.
pub fn record(f: &CloudFile, share: (&str, &str), channel: bool) -> Value {
    let mut r = json!({
        "itemid": f.unique_id,
        "fileName": f.name,
        "fileType": f.kind,
        "fileInfo": {
            "itemId": f.item_id,
            "fileUrl": f.object_url,
            "siteUrl": f.site_url,
            "serverRelativeUrl": "",
            "shareUrl": share.0,
            "shareId": share.1
        },
        "fileChicletState": { "serviceName": if channel { "teams" } else { "p2p" }, "state": "reference" },
        "@type": "http://schema.skype.com/File",
        "version": 2,
        "id": f.unique_id,
        "baseUrl": f.site_url,
        "objectUrl": f.object_url,
        "openUrl": null,
        "type": f.kind,
        "title": f.name,
        "state": "reference",
        "altText": null,
        "chicletBreadcrumbs": breadcrumbs(&f.site_url),
        "providerData": "",
        "botFileProperties": {},
        "isUploadError": false,
        "progressComplete": null,
        "permissionScope": f.scope,
        "filePreview": { "previewUrl": "", "previewHeight": null, "previewWidth": null },
        "sharepointIds": {
            "driveId": f.drive_id,
            "listId": f.list_id,
            "listItemUniqueId": f.unique_id,
            "siteId": f.site_id,
            "siteUrl": f.site_url,
            "webId": f.web_id
        },
        "publication": { "level": null, "versionId": null },
        "site": { "dataLocationCode": null, "template": { "id": null } }
    });
    if f.drive_id.is_empty() {
        r["sharepointIds"]
            .as_object_mut()
            .map(|o| o.remove("driveId"));
    }
    r
}

/// On send: in a chat, share the file with the other members as Teams
/// does and return the record; in a channel, the record alone.
pub async fn send_record(client: &TeamsClient, chat_id: &str, f: &CloudFile) -> Result<Value> {
    if client.is_personal() {
        return super::personal_files::cloud_record(client, &f.drive_id, &f.item_id).await;
    }
    let channel = chat_id.contains("@thread.tacv2");
    // A link chosen in Link settings goes as it is: no invite (Teams,
    // OST TEST 172).
    if !f.share_url.is_empty() {
        return Ok(record(f, (&f.share_url, &f.share_id), channel));
    }
    if channel {
        return Ok(record(f, ("", ""), true));
    }
    let emails = super::files::member_emails(client, chat_id)
        .await
        .unwrap_or_default();
    let mut share = (String::new(), String::new());
    if !emails.is_empty() && !f.site_url.is_empty() && !f.unique_id.is_empty() {
        // Teams' headers: getDefaultLink shares through the default link
        // (SharePoint refuses the bare body otherwise: "RequireSignIn and
        // SendInvitation cannot both be false").
        let json = [
            ("accept", "application/json"),
            ("content-type", "application/json"),
            ("prefer", "ReturnSpecificErrorCode,getDefaultLink"),
            ("scenario", "TeamsFiles"),
            ("application", "Teams_Maglev"),
        ];
        let reply = sharing::post_with(
            &format!("{}/invite", item_api(&f.site_url, &f.unique_id)),
            &invite_body(&emails, &f.role),
            &json,
        )
        .await
        .context("Sharing the file with the chat")?;
        share = invited_link(&reply);
    }
    Ok(record(f, (&share.0, &share.1), false))
}

/// The cloud file picker's "Create a folder" colours, in OneDrive's order
/// (their ColorHex is the index): Yellow is OneDrive's own folder.
pub const FOLDER_COLORS: [(&str, &str); 16] = [
    ("Yellow", "#FFCE3C"),
    ("Dark red", "#E73E29"),
    ("Dark orange", "#EE7110"),
    ("Dark green", "#3F9F4A"),
    ("Dark teal", "#27938E"),
    ("Dark blue", "#1E84D0"),
    ("Dark purple", "#9A61C7"),
    ("Dark pink", "#CC53B4"),
    ("Grey", "#B0B7BA"),
    ("Light red", "#FFBCB2"),
    ("Light orange", "#FFBF84"),
    ("Light green", "#8ED290"),
    ("Light teal", "#7AD1CD"),
    ("Light blue", "#86C8F7"),
    ("Light purple", "#D4AFF6"),
    ("Light pink", "#F7AAE7"),
];

/// A folder's site and server-relative path from its address
/// ("https://x-my.sharepoint.com/personal/a/Documents/F" is
/// "https://x-my.sharepoint.com/personal/a" and "/personal/a/Documents/F").
pub fn site_and_path(web_url: &str) -> (String, String) {
    let host = host(web_url);
    let raw = web_url[host.len().min(web_url.len())..].to_string();
    let path = crate::text::percent_decode(&raw);
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let site = match segs.as_slice() {
        [kind, name, ..] if ["personal", "sites", "teams"].contains(kind) => {
            format!("{host}/{kind}/{name}")
        }
        _ => host.clone(),
    };
    (site, path)
}

/// OneDrive's Create a folder with its colour (the picker's dialog, OST TEST
/// 174): `POST {site}/_api/foldercoloring/createfolder(DecodedUrl=@a1,
/// overwrite=@a2)` with the colour's index as ColorHex.
pub fn create_folder_request(parent_url: &str, name: &str, color: usize) -> (String, Value) {
    let (site, path) = site_and_path(parent_url);
    let full = format!("{}/{}", path.trim_end_matches('/'), name.trim());
    let quoted = format!("'{}'", full.replace('\'', "''"));
    let enc: String = url::form_urlencoded::byte_serialize(quoted.as_bytes())
        .collect::<String>()
        .replace('+', "%20");
    (
        format!(
            "{site}/_api/foldercoloring/createfolder(DecodedUrl=@a1,overwrite=@a2)?@a1={enc}&@a2=false&$Expand=ListItemAllFields/PermMask"
        ),
        json!({ "coloringInformation": { "__metadata": { "type": "SP.FolderColoringInformation" }, "ColorHex": color.min(15).to_string() } }),
    )
}

pub async fn create_folder(parent_url: &str, name: &str, color: usize) -> Result<()> {
    let (url, body) = create_folder_request(parent_url, name, color);
    let verbose = [
        ("accept", "application/json;odata=verbose"),
        ("content-type", "application/json;odata=verbose"),
    ];
    sharing::post_with(&url, &body, &verbose)
        .await
        .context("Creating the folder")?;
    Ok(())
}

/// A file on the picker's Home (OneDrive's recent files) or in the Attach
/// popover's suggestions.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct RecentFile {
    pub name: String,
    /// The name Home shows (without the extension); empty elsewhere.
    pub title: String,
    pub kind: String,
    pub web_url: String,
    /// Where it is: its site's title ("OST Test Team").
    pub location: String,
    /// Opened: when you last opened it ("Mon at 11:38 PM").
    pub opened: String,
    pub opened_title: String,
    pub owner: String,
    /// The Activity column: "You edited this", or "{0} edited this" with
    /// `activity_user` for {0}; and when ("Nov 6").
    pub activity: String,
    pub activity_user: String,
    pub activity_time: String,
    /// The Activity column's icon ("edit", "share", …; `recent_files`).
    pub activity_kind: String,
    /// The Attach popover's line: "Opened 4 days ago" (Teams'
    /// files_lastAccessedTimeLabel with date-fns' strict distance).
    pub opened_ago: String,
}

/// date-fns' `formatDistanceStrict` in English, as Teams' file suggestions
/// word how long ago you opened a file ("4 days", "1 hour").
pub fn distance_strict(then: jiff::Timestamp, now: jiff::Timestamp) -> String {
    let ms = ((now - then).as_millis() as i64).unsigned_abs() as f64;
    let mins = ms / 60_000.0;
    let (n, unit) = if ms < 60_000.0 {
        ((ms / 1000.0).round(), "second")
    } else if mins < 60.0 {
        (mins.round(), "minute")
    } else if mins < 1440.0 {
        ((mins / 60.0).round(), "hour")
    } else if mins < 43_200.0 {
        ((mins / 1440.0).round(), "day")
    } else if mins < 525_600.0 {
        ((mins / 43_200.0).round(), "month")
    } else {
        ((mins / 525_600.0).round(), "year")
    };
    let n = n as i64;
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

fn local(t: &str) -> Option<jiff::ZonedDateTime> {
    crate::clock::parse_instant(t).map(crate::clock::local)
}

/// Home's rows from `sp.RecentFileCollection.DeltaSync` (the picker's own
/// call): the files you opened, newest first, as OneDrive lists them
/// (`recent_files`).
pub fn parse_recent(reply: &Value, personal: &str, now: &jiff::ZonedDateTime) -> Vec<RecentFile> {
    use super::recent_files;
    recent_files::listed(reply, personal)
        .into_iter()
        .filter_map(|r| {
            let t = local(&r.opened)?;
            let a = r.activity.clone().unwrap_or_default();
            Some(RecentFile {
                opened: super::list_rows::activity_time(&t, now),
                opened_title: crate::clock::format(&t, "%-m/%-d/%Y %-I:%M %p"),
                activity: a.format,
                activity_user: a.user,
                activity_time: local(&a.time)
                    .map(|t| recent_files::activity_day(&t, now))
                    .unwrap_or_default(),
                activity_kind: a.kind,
                opened_ago: String::new(),
                name: r.name,
                title: r.title,
                kind: r.kind,
                web_url: r.web_url,
                location: r.location,
                owner: r.owner,
            })
        })
        .collect()
}

/// Home's files, as the picker reads them from your OneDrive.
pub async fn recent(client: &TeamsClient) -> Result<Vec<RecentFile>> {
    let (reply, personal) = super::recent_files::fetch_reply(client).await?;
    Ok(parse_recent(&reply, &personal, &crate::clock::local_now()))
}

/// Meetings: the files shared in your meetings, as the picker asks
/// OneDrive (`GetSmartCacheData`, "calendarevents" and
/// "sharedmeetingfiles"; each answer is JSON text, empty when there are
/// none).
pub fn parse_meeting_files(reply: &Value) -> Vec<RecentFile> {
    let shared = reply["value"]
        .get(1)
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    let v: Value = serde_json::from_str(shared).unwrap_or_default();
    let list = v
        .as_array()
        .cloned()
        .or_else(|| v["files"].as_array().cloned())
        .or_else(|| v["value"].as_array().cloned())
        .unwrap_or_default();
    parse_suggestions(&json!({ "Groups": [{ "Suggestions": list }] }))
}

pub async fn meeting_files(client: &TeamsClient) -> Result<Vec<RecentFile>> {
    let personal = super::quick_access::personal_site(client).await?;
    let json = [
        ("accept", "application/json"),
        ("content-type", "application/json"),
    ];
    let reply = sharing::post_with(
        &format!("{personal}/_api/sp.OneDriveItemCollection.GetSmartCacheData"),
        &json!({ "names": ["calendarevents", "sharedmeetingfiles"] }),
        &json,
    )
    .await?;
    Ok(parse_meeting_files(&reply))
}

/// The first string among `keys` in `v`.
fn first(v: &Value, keys: &[&str]) -> String {
    keys.iter()
        .map(|k| s(&v[*k]))
        .find(|x| !x.is_empty())
        .unwrap_or_default()
}

/// Files in a substrate reply: suggestions' `Groups[].Suggestions[]` or
/// recommendations' `EntitySets[].ResultSets[].Results[]` (each maybe
/// under `Source` or `Resource`).
pub fn parse_suggestions(reply: &Value) -> Vec<RecentFile> {
    let mut hits: Vec<&Value> = Vec::new();
    for g in reply["Groups"].as_array().into_iter().flatten() {
        hits.extend(g["Suggestions"].as_array().into_iter().flatten());
    }
    for e in reply["EntitySets"].as_array().into_iter().flatten() {
        for r in e["ResultSets"].as_array().into_iter().flatten() {
            hits.extend(r["Results"].as_array().into_iter().flatten());
        }
    }
    hits.into_iter()
        .map(|h| {
            if h["Source"].is_object() {
                &h["Source"]
            } else if h["Resource"].is_object() {
                &h["Resource"]
            } else {
                h
            }
        })
        .filter_map(|h| {
            // The file's own address (a recommendation's Url; WebUrl is its
            // Doc.aspx page).
            let url = first(
                h,
                &[
                    "AccessUrl",
                    "FileUrl",
                    "Url",
                    "DocumentLink",
                    "WebUrl",
                    "Path",
                ],
            );
            let accessed = first(&h["UserRelationship"], &["LastAccessDateTime"]);
            let opened_ago = crate::clock::parse_instant(&accessed)
                .map(|t| format!("Opened {} ago", distance_strict(t, jiff::Timestamp::now())))
                .unwrap_or_default();
            let name = first(h, &["FileName", "Name", "Title", "Text", "DisplayName"]);
            if url.is_empty() || name.is_empty() {
                return None;
            }
            let kind = first(h, &["FileExtension", "FileType", "Extension"])
                .trim_start_matches('.')
                .to_ascii_lowercase();
            Some(RecentFile {
                kind: if kind.is_empty() {
                    name.rsplit_once('.')
                        .map(|(_, e)| e.to_ascii_lowercase())
                        .unwrap_or_default()
                } else {
                    kind
                },
                location: first(h, &["ContainerTitle", "SiteTitle", "ContainerName"]),
                owner: first(h, &["Author", "FileOwner", "CreatedBy"]),
                web_url: url,
                name,
                opened_ago,
                ..Default::default()
            })
        })
        .collect()
}

/// The Attach popover's files: with a query, Teams' search
/// (`suggestions`, slimpicker.compose); without, its recent-file
/// suggestions (`recommendations`, teamsDesktop.AttachFile) given the
/// conversation's last messages.
pub async fn suggest(query: &str, context: &Value) -> Result<Vec<RecentFile>> {
    let token =
        crate::auth::oauth::access_token_for("https://substrate.office.com/.default").await?;
    let id = uuid::Uuid::new_v4().to_string();
    let (url, body) = if query.trim().is_empty() {
        (
            "https://substrate.office.com/search/api/v1/recommendations?setflight=recDisableExchangeAttachments%2CrecDisableReceivedExchangeAttachments%2CrecEnable6ResultsInResponse%2CrecSaDocumentRankingThreshold4Compose%2CrecEnableIsTeamsMessage%2CrecDisableLocaleCheck",
            json!({ "EntityRequests": [{ "Context": { "EntityContext": context.as_array().cloned().unwrap_or_default() } }],
                    "Scenario": { "Name": "teamsDesktop.AttachFile" }, "AppName": "Microsoft Teams", "LogicalId": id }),
        )
    } else {
        (
            "https://substrate.office.com/search/api/v1/suggestions?scenario=slimpicker.compose&setflight=TurnOffMPLSuppressionTeams&domain=File",
            json!({ "EntityRequests": [{ "Query": { "QueryString": query, "NormalizedQueryString": query.trim().to_lowercase() }, "EntityType": "File", "Size": 25 }],
                    "Scenario": { "Name": "slimpicker.compose" }, "Cvid": uuid::Uuid::new_v4().to_string(), "AppName": "Microsoft Teams", "LogicalId": id }),
        )
    };
    let resp = crate::auth::token_hosts::http_client()
        .post(url)
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .context("File suggestions")?;
    let status = resp.status();
    let v: Value = resp.json().await.unwrap_or_default();
    if !status.is_success() {
        anyhow::bail!("File suggestions: {status}");
    }
    Ok(parse_suggestions(&v))
}

/// The recommendations' context: a message as Teams describes it.
pub fn context_message(id: &str, text: &str, sender: &str, time: &str, to: &[String]) -> Value {
    json!({
        "@odata.type": "Microsoft.OutlookServices.Message",
        "Id": id,
        "Body": { "ContentType": 0, "Content": text },
        "Sender": { "EmailAddress": { "ExternalId": sender } },
        "ReceivedDateTime": time,
        "SentDateTime": time,
        "ToRecipients": to.iter().map(|o| json!({ "EmailAddress": { "ExternalId": o } })).collect::<Vec<_>>()
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_linked_file_is_flagged_when_someone_cant_open_it() {
        let a = access_of(&[("b@x.com".into(), true)], 1);
        assert_eq!(
            a,
            ChatAccess {
                no_access: false,
                group: false
            }
        );
        let a = access_of(&[("b@x.com".into(), true), ("c@x.com".into(), false)], 2);
        assert_eq!(
            a,
            ChatAccess {
                no_access: true,
                group: true
            }
        );
        assert!(access_of(&[("b@x.com".into(), false)], 1).no_access);
    }

    #[test]
    fn home_lists_the_files_you_opened() {
        // Two files from ost-test1's DeltaSync reply (2026-11-13), cut: a
        // Loop paragraph Randy edited, opened Nov 6, and a shared file
        // never opened (Teams' Home leaves it out).
        let files = json!({ "files": [
            { "file": { "FileName": "ost-share-test.txt", "FileExtension": "txt", "SharePointItem": { "FileUrl": "https://x/ost-share-test.txt",
                          "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
                          "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": "d9840407-cd62-416f-b275-829111b2ccd7" },
                        "Visualization": { "Title": "ost-share-test", "Type": "Text", "ContainerTitle": "OST Test 1" }, "Document": { "Author": "OST Test 1" } },
              "activity": { "message_format": "You shared this", "users": [], "timestamp": "2026-11-13T20:00:35Z" } },
            { "file": { "FileName": "Loop paragraph.loop", "FileExtension": "loop", "SharePointItem": { "FileUrl": "https://x/Loop paragraph.loop",
                          "SiteId": "86beb970-8c88-4ae2-acce-d51c851ec061", "WebId": "a3305c60-5edd-4721-8f56-1352f4b64bcf",
                          "ListId": "c300f6d2-5ee5-4f38-a11c-6a78cbe2bf1d", "UniqueId": "e9840407-cd62-416f-b275-829111b2ccd7" },
                        "UserRelationship": { "LastAccessDateTime": "2026-11-06T18:06:35Z" },
                        "Visualization": { "Title": "Loop paragraph", "Type": "Fluid", "ContainerTitle": "Secure Coast Network Solutions" }, "Document": { "Author": "Randy Northrup" } },
              "activity": { "message_format": "{0} edited this", "type": 16, "users": [{ "display_name": "Randy Northrup" }], "timestamp": "2026-11-06T06:42:01Z" } }
        ] });
        let now = local("2026-11-13T20:30:00Z").unwrap();
        let rows = parse_recent(
            &json!({ "value": files.to_string() }),
            "https://x/personal/me",
            &now,
        );
        assert_eq!(rows.len(), 1);
        let r = &rows[0];
        assert_eq!(
            (
                r.name.as_str(),
                r.location.as_str(),
                r.owner.as_str(),
                r.activity.as_str(),
                r.activity_user.as_str()
            ),
            (
                "Loop paragraph.loop",
                "Secure Coast Network Solutions",
                "Randy Northrup",
                "{0} edited this",
                "Randy Northrup"
            )
        );
        assert_eq!(
            r.opened,
            super::super::list_rows::activity_time(&local("2026-11-06T18:06:35Z").unwrap(), &now)
        );
        // As Teams' picker words the row: no extension, the edit glyph.
        assert_eq!(
            (r.title.as_str(), r.activity_kind.as_str()),
            ("Loop paragraph", "edit")
        );
    }

    #[test]
    fn suggestions_word_when_you_opened_them() {
        // ost-test1's recommendation (2026-11-16): opened Nov 12, shown as
        // "Opened 4 days ago".
        let r = parse_suggestions(
            &json!({"EntitySets":[{"ResultSets":[{"Results":[{"Source":{"FileExtension":"docx","FileName":"ost-open-test.docx","SiteTitle":"OST Test 1",
            "Url":"https://x/Documents/ost-open-test.docx","WebUrl":"https://x/_layouts/15/Doc.aspx?sourcedoc=%7BA867%7D","UserRelationship":{"LastAccessDateTime":"2026-11-12T17:50:21Z"}}}]}]}]}),
        );
        assert_eq!(
            (r[0].web_url.as_str(), r[0].kind.as_str()),
            ("https://x/Documents/ost-open-test.docx", "docx")
        );
        assert!(r[0].opened_ago.starts_with("Opened ") && r[0].opened_ago.ends_with(" ago"));
        let t = |s: &str| crate::clock::parse_instant(s).unwrap();
        let now = t("2026-11-16T15:20:00Z");
        assert_eq!(distance_strict(t("2026-11-12T17:50:21Z"), now), "4 days");
        assert_eq!(
            distance_strict(t("2026-11-16T15:19:30Z"), now),
            "30 seconds"
        );
        assert_eq!(distance_strict(t("2026-11-16T14:20:00Z"), now), "1 hour");
        assert_eq!(
            distance_strict(t("2026-11-16T15:05:00Z"), now),
            "15 minutes"
        );
        assert_eq!(distance_strict(t("2026-09-16T15:20:00Z"), now), "2 months");
    }

    #[test]
    fn folders_are_made_as_onedrive_makes_them() {
        let (url, body) = create_folder_request(
            "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com/Documents",
            "OST TEST 174 folder color",
            5,
        );
        assert_eq!(
            url,
            "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com/_api/foldercoloring/createfolder(DecodedUrl=@a1,overwrite=@a2)?@a1=%27%2Fpersonal%2Fost-test1_scnetsolutions_com%2FDocuments%2FOST%20TEST%20174%20folder%20color%27&@a2=false&$Expand=ListItemAllFields/PermMask"
        );
        assert_eq!(
            body,
            json!({"coloringInformation":{"__metadata":{"type":"SP.FolderColoringInformation"},"ColorHex":"5"}})
        );
        assert_eq!(
            site_and_path("https://x.sharepoint.com/sites/OSTTestTeam/Shared%20Documents/General"),
            (
                "https://x.sharepoint.com/sites/OSTTestTeam".to_string(),
                "/sites/OSTTestTeam/Shared Documents/General".to_string()
            )
        );
    }

    #[test]
    fn meetings_read_onedrives_cache() {
        // ost-test1's answer (2026-11-13): no meetings' files.
        assert!(parse_meeting_files(&json!({"value":["[]",""]})).is_empty());
        let f = parse_meeting_files(
            &json!({"value":["[]","[{\"FileName\":\"Deck.pptx\",\"FileUrl\":\"https://x/Deck.pptx\"}]"]}),
        );
        assert_eq!(
            (f[0].name.as_str(), f[0].kind.as_str()),
            ("Deck.pptx", "pptx")
        );
    }

    #[test]
    fn suggestions_read_either_reply() {
        assert!(
            parse_suggestions(&json!({"Groups":[],"LayoutHints":{"BestMatchSuggestions":[]}}))
                .is_empty()
        );
        let s = parse_suggestions(
            &json!({"Groups":[{"Suggestions":[{"Text":"Plan","FileName":"Plan.docx","AccessUrl":"https://x/Plan.docx","FileType":"Docx"}]}]}),
        );
        assert_eq!(
            (
                s[0].name.as_str(),
                s[0].kind.as_str(),
                s[0].web_url.as_str()
            ),
            ("Plan.docx", "docx", "https://x/Plan.docx")
        );
        let r = parse_suggestions(
            &json!({"EntitySets":[{"ResultSets":[{"Results":[{"Source":{"Title":"Notes.txt","WebUrl":"https://x/Notes.txt"}}]}]}]}),
        );
        assert_eq!(
            (r[0].name.as_str(), r[0].kind.as_str()),
            ("Notes.txt", "txt")
        );
    }

    const SITE: &str =
        "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com";
    const FILE: &str = "https://scnetsolutions-my.sharepoint.com/personal/ost-test1_scnetsolutions_com/Documents/ost-share-test.txt";

    fn picked() -> CloudFile {
        // The shares and commands replies for ost-share-test.txt
        // (2026-11-13), cut to what OST reads.
        let shares = json!({ "driveItem": {
            "id": "01BV7C2BEOKDJR3USBWZHYGWGVLZ3V2CHL",
            "sharepointIds": { "listId": "0e0a18f3-101b-4090-a53e-1e24c4d98efd", "listItemId": "34",
                "listItemUniqueId": "1dd3508e-41d2-4fb6-8358-d55e775d08eb", "siteId": "fa160c33-a34a-4705-87b6-1f62802d97df",
                "siteUrl": SITE, "webId": "21b0d3cf-2b9e-45f6-a12e-fcf782c99233" },
            "viewpoint": { "sharing": { "defaultSharingLink": { "defaultToExistingAccess": false, "role": "Edit", "scope": "Anyone" } } } } });
        let commands = json!({ "invite": { "defaultLinkDescription": "Anyone with the link can edit", "defaultScope": "anonymous", "defaultType": "edit" } });
        let item = DriveItem {
            id: "01BV7C2BEOKDJR3USBWZHYGWGVLZ3V2CHL".into(),
            drive_id: "b!MwwW-kqjBUeHth9igC2X38_TsCGeK_ZFoS7894LJkjPzGAoOGxCQQKU-HiTE2Y79".into(),
            name: "ost-share-test.txt".into(),
            web_url: FILE.into(),
            ..Default::default()
        };
        parse(&item, &shares, &commands)
    }

    #[test]
    fn picked_files_read_as_teams_reads_them() {
        assert_eq!(
            shares_url(FILE),
            "https://scnetsolutions-my.sharepoint.com/_api/v2.0/shares/u!aHR0cHM6Ly9zY25ldHNvbHV0aW9ucy1teS5zaGFyZXBvaW50LmNvbS9wZXJzb25hbC9vc3QtdGVzdDFfc2NuZXRzb2x1dGlvbnNfY29tL0RvY3VtZW50cy9vc3Qtc2hhcmUtdGVzdC50eHQ/?expand=site,driveItem(select=@microsoft.graph.downloadUrl,file,id,webDavUrl,sharepointIds,eTag,publication,viewpoint/sharing,mainlink)"
        );
        let f = picked();
        assert_eq!(
            (
                f.link_description.as_str(),
                f.scope.as_str(),
                f.role.as_str(),
                f.kind.as_str()
            ),
            ("Anyone with the link can edit", "Anyone", "write", "txt")
        );
        assert_eq!(
            item_api(&f.site_url, &f.unique_id),
            format!(
                "{SITE}/_api/v2.0/sites/root/items/1dd3508e-41d2-4fb6-8358-d55e775d08eb/driveItem"
            )
        );
    }

    #[test]
    fn chat_records_are_teams_own() {
        // "OST TEST 117": the record Teams sent after inviting Randy.
        assert_eq!(
            invite_body(&["Randy@scnetsolutions.com".into()], "write"),
            json!({"recipients":[{"email":"Randy@scnetsolutions.com"}],"roles":["write"]})
        );
        let share = "https://scnetsolutions-my.sharepoint.com/:t:/p/ost-test1/IQCOUNMd0kG2T4NY1V53XQjrAZeu6_xTBRHxjxCSb09jm7Y";
        let r = record(
            &picked(),
            (share, "67083923-f796-4541-805a-e20842b2727f"),
            false,
        );
        let teams = json!({"itemid":"1dd3508e-41d2-4fb6-8358-d55e775d08eb","fileName":"ost-share-test.txt","fileType":"txt","fileInfo":{"itemId":"01BV7C2BEOKDJR3USBWZHYGWGVLZ3V2CHL","fileUrl":FILE,"siteUrl":SITE,"serverRelativeUrl":"","shareUrl":share,"shareId":"67083923-f796-4541-805a-e20842b2727f"},"fileChicletState":{"serviceName":"p2p","state":"reference"},"@type":"http://schema.skype.com/File","version":2,"id":"1dd3508e-41d2-4fb6-8358-d55e775d08eb","baseUrl":SITE,"objectUrl":FILE,"openUrl":null,"type":"txt","title":"ost-share-test.txt","state":"reference","altText":null,"chicletBreadcrumbs":{"sourceChannelName":"ost-test1_scnetsolutions_com","sourceTeamName":"personal"},"providerData":"","botFileProperties":{},"isUploadError":false,"progressComplete":null,"permissionScope":"Anyone","filePreview":{"previewUrl":"","previewHeight":null,"previewWidth":null},"sharepointIds":{"driveId":"b!MwwW-kqjBUeHth9igC2X38_TsCGeK_ZFoS7894LJkjPzGAoOGxCQQKU-HiTE2Y79","listId":"0e0a18f3-101b-4090-a53e-1e24c4d98efd","listItemUniqueId":"1dd3508e-41d2-4fb6-8358-d55e775d08eb","siteId":"fa160c33-a34a-4705-87b6-1f62802d97df","siteUrl":SITE,"webId":"21b0d3cf-2b9e-45f6-a12e-fcf782c99233"},"publication":{"level":null,"versionId":null},"site":{"dataLocationCode":null,"template":{"id":null}}});
        assert_eq!(r, teams);
    }

    #[test]
    fn chosen_links_go_as_they_are() {
        // "OST TEST 172": People currently in this chat, applied in the
        // card's Link settings.
        let f = CloudFile {
            share_url: "https://x/:w:/p/ost-test1/IQD0".into(),
            share_id: "00fa6784-76be-4a28-bcfc-d84d0eb245e0".into(),
            scope: permission_scope(4).into(),
            ..picked()
        };
        let r = record(&f, (&f.share_url, &f.share_id), false);
        assert_eq!(
            (
                r["fileInfo"]["shareUrl"].as_str(),
                r["permissionScope"].as_str()
            ),
            (
                Some("https://x/:w:/p/ost-test1/IQD0"),
                Some("specificPeople")
            )
        );
        let b = super::sharing::compose_link_body(
            4,
            true,
            "",
            "",
            &[super::sharing::picker_entry(
                "ost-test2@scnetsolutions.com",
                "OST Test 2",
                "9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5",
            )],
        );
        assert_eq!(
            b["request"]["settings"],
            json!({"linkKind":6,"expiration":null,"role":2,"restrictShareMembership":true,"updatePassword":false,"password":"","scope":2,"nav":""})
        );
        let people: Value =
            serde_json::from_str(b["request"]["peoplePickerInput"].as_str().unwrap()).unwrap();
        assert_eq!(
            (
                people[0]["Key"].as_str(),
                people[0]["EntityData"]["ObjectId"].as_str()
            ),
            (
                Some("i:0#.f|membership|ost-test2@scnetsolutions.com"),
                Some("9edcc62f-2f4b-4f55-bbf9-02c7cbaadbb5")
            )
        );
    }

    #[test]
    fn channel_records_carry_no_link() {
        // "OST TEST 118": no invite, no link, the "teams" service.
        let r = record(&picked(), ("", ""), true);
        assert_eq!(
            (
                r["fileInfo"]["shareUrl"].as_str(),
                r["fileInfo"]["shareId"].as_str()
            ),
            (Some(""), Some(""))
        );
        assert_eq!(
            r["fileChicletState"],
            json!({"serviceName":"teams","state":"reference"})
        );
    }

    #[test]
    fn invite_replies_give_the_link() {
        let reply = json!({"value":[{"id":"67083923-f796-4541-805a-e20842b2727f","roles":["write"],"link":{"scope":"anonymous","type":"edit","webUrl":"https://x/:t:/p/a/IQ"}}]});
        assert_eq!(
            invited_link(&reply),
            (
                "https://x/:t:/p/a/IQ".to_string(),
                "67083923-f796-4541-805a-e20842b2727f".to_string()
            )
        );
        assert_eq!(invited_link(&json!({})), (String::new(), String::new()));
        assert_eq!(
            breadcrumbs("https://x.sharepoint.com/sites/OSTTestTeam"),
            json!({"sourceChannelName":"OSTTestTeam","sourceTeamName":"sites"})
        );
    }
}

#[cfg(test)]
#[path = "cloud_attach_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "cloud_attach_access_tests.rs"]
mod access_tests;
