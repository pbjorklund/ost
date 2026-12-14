//! The chat list's sections, as Teams keeps them on the server
//! (conversation folders): which sections there are, their order, whether
//! each is expanded, and the chats in your own sections and Favorites.
//!
//! `{csa}/api/v1/teams/users/me/conversationFolders` with an AAD token for
//! chatsvcagg. Every change carries the last `folderHierarchyVersion`.
//! Spec: docs/spec/chat-list-and-header.md §3.

use anyhow::{Context, Result};
use serde::Serialize;

use super::client::TeamsClient;

const CSA_SCOPE: &str = "https://chatsvcagg.teams.microsoft.com/.default";
const QUERY: &str = "supportsAdditionalSystemGeneratedFolders=true&supportsSliceItems=true";

/// A section of the chat list.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Folder {
    pub id: String,
    /// Teams' folder type: QuickViews, Favorites, RecentChats,
    /// TeamsAndChannels, EngageCommunities, MeetingChats, MutedChats,
    /// HiddenChannels, or UserCreated for your own sections.
    pub kind: String,
    /// The section's title as Teams shows it.
    pub title: String,
    /// MostRecent, UserDefinedCustomOrder or NameAlphabetical.
    pub sort: String,
    pub expanded: bool,
    /// Conversations (or Quick views' slices) in the section, in order.
    pub items: Vec<String>,
    /// The section's View: "All" or "UnreadOnly" (Teams'
    /// conversationFolderViewType; "All" when the server says nothing).
    pub view: String,
    /// Teams and channels' Display: teams with their channels (true, the
    /// default) or channels only.
    pub hierarchical: bool,
    /// Quick views' slices: how each shows (Teams' selectedGesture:
    /// AlwaysShowWhenNonEmpty, ShowIfUnread or Hide) and when it was first
    /// seen (`firstSeenAt`, ms; 0 unknown), by slice id.
    pub slices: Vec<SliceItem>,
    /// Your section's icon: a Teams emoticon's client id ("heart"), from
    /// Teams' `emojiMetadataId` (the service key, as reactions'); "" none.
    pub emoji: String,
}

/// A Quick views slice's settings (see Folder::slices).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SliceItem {
    pub id: String,
    pub gesture: String,
    pub first_seen: i64,
    /// When you first opened it (`firstNavAt`, ms; 0 never): Teams' "New"
    /// badge stays until then.
    pub first_nav: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Folders {
    /// The hierarchy version changes must carry.
    pub version: i64,
    /// The sections Teams shows, in the server's order.
    pub folders: Vec<Folder>,
    /// Every folder in the server's order (`conversationFolderOrder`),
    /// those not shown too: a new order must list them all.
    pub order: Vec<String>,
}

/// A section's name: Teams' own sections (named by the server in English)
/// in the app language, yours as you named them.
fn title_of(kind: &str, name: &str) -> String {
    use crate::i18n::tr_id;
    match kind {
        "QuickViews" => tr_id("Quick views", "simpleCollab:k19o1krqn"),
        "Favorites" => tr_id("Favorites", "simpleCollab:ka8q200ui"),
        "RecentChats" => tr_id("Chats", "simpleCollab:k5swxlvro"),
        "TeamsAndChannels" => tr_id("Teams and channels", "simpleCollab:keudj7lf"),
        "EngageCommunities" => tr_id("Communities", "simpleCollab:kyr2wxvu"),
        "MeetingChats" => tr_id("Meeting chats", "simpleCollab:k7mu02oak"),
        "MutedChats" => "Muted chats".into(),
        "HiddenChannels" => tr_id("Hidden channels", "simpleCollab:kaqad9yse"),
        _ => name.into(),
    }
}

/// Whether Teams lists a folder as a section. Meeting chats and Muted
/// chats need their settings (off by default: enableMeetingChatsFolder and
/// enableMutedChatsFolder are false in production); hidden channels live
/// under their team; deleted folders go.
fn shown(kind: &str, deleted: bool) -> bool {
    !deleted
        && !matches!(
            kind,
            "MeetingChats" | "MutedChats" | "HiddenChannels" | "Unknown"
        )
}

/// Read the folders reply.
pub fn folders_from(v: &serde_json::Value) -> Folders {
    let s = |f: &serde_json::Value, k: &str| {
        f.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let all: Vec<&serde_json::Value> = v
        .get("conversationFolders")
        .and_then(|f| f.as_array())
        .into_iter()
        .flatten()
        .collect();
    let order: Vec<String> = v
        .get("conversationFolderOrder")
        .and_then(|o| o.as_array())
        .into_iter()
        .flatten()
        .filter_map(|i| i.as_str().map(str::to_string))
        .collect();
    let mut folders: Vec<Folder> = all
        .iter()
        .filter(|f| {
            shown(
                &s(f, "folderType"),
                f.get("isDeleted")
                    .and_then(|d| d.as_bool())
                    .unwrap_or(false),
            )
        })
        .map(|f| {
            let kind = s(f, "folderType");
            Folder {
                id: s(f, "id"),
                title: title_of(&kind, &s(f, "name")),
                sort: s(f, "sortType"),
                emoji: super::emoticons::client_key(&s(f, "emojiMetadataId")).to_string(),
                expanded: f
                    .get("isExpanded")
                    .and_then(|e| e.as_bool())
                    .unwrap_or(true),
                items: f
                    .get("conversationFolderItems")
                    .and_then(|i| i.as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|i| {
                        i.get("conversationId")
                            .and_then(|c| c.as_str())
                            .map(str::to_string)
                    })
                    .collect(),
                view: {
                    let v = s(f, "viewType");
                    let v = if v.is_empty() {
                        s(f, "conversationFolderViewType")
                    } else {
                        v
                    };
                    if v.is_empty() { "All".into() } else { v }
                },
                hierarchical: f
                    .get("isHierarchicalViewEnabled")
                    .and_then(|e| e.as_bool())
                    .unwrap_or(true),
                slices: f
                    .get("conversationFolderItems")
                    .and_then(|i| i.as_array())
                    .into_iter()
                    .flatten()
                    .filter(|i| i.get("itemType").and_then(|t| t.as_str()) == Some("Slice"))
                    .filter_map(|i| {
                        let id = i.get("conversationId")?.as_str()?.to_string();
                        let ms = |k: &str| match i.get(k) {
                            Some(serde_json::Value::Number(n)) => n.as_i64().unwrap_or(0),
                            Some(serde_json::Value::String(t)) => t
                                .parse::<i64>()
                                .ok()
                                .or_else(|| {
                                    crate::clock::parse_instant(t).map(crate::clock::millis)
                                })
                                .unwrap_or(0),
                            _ => 0,
                        };
                        Some(SliceItem {
                            id,
                            gesture: s(i, "selectedGesture"),
                            first_seen: ms("firstSeenAt"),
                            first_nav: ms("firstNavAt"),
                        })
                    })
                    .collect(),
                kind,
            }
        })
        .collect();
    // Sections not in the order (new on the server) go last, as Teams adds them.
    folders.sort_by_key(|f| order.iter().position(|o| *o == f.id).unwrap_or(usize::MAX));
    Folders {
        version: v
            .get("folderHierarchyVersion")
            .and_then(|x| x.as_i64())
            .unwrap_or(0),
        folders,
        order,
    }
}

fn base(client: &TeamsClient) -> String {
    // Teams free's CSA (teams.live.com/api/csa, no region), as its web
    // client reads the folders (captured 2026-11-28).
    if client.is_personal() {
        return "https://teams.live.com/api/csa/api/v1/teams/users/me/conversationFolders".into();
    }
    // Teams' CSA through the AFD front door, by region.
    let csa = client.csa_base();
    format!("{csa}/api/v1/teams/users/me/conversationFolders")
}

async fn token() -> Result<String> {
    crate::auth::oauth::access_token_for(CSA_SCOPE).await
}

/// A folders request's credentials: a work account's chatsvcagg token;
/// a personal account's Skype token (`x-skypetoken`, all Teams free's CSA
/// takes; its tokens can't have the chatsvcagg audience).
async fn authorized(
    client: &TeamsClient,
    req: reqwest::RequestBuilder,
) -> Result<reqwest::RequestBuilder> {
    if client.is_personal() {
        return Ok(req.header("x-skypetoken", client.skype_token_value()?));
    }
    Ok(req.bearer_auth(token().await?))
}

/// Your sections.
pub async fn folders(client: &TeamsClient) -> Result<Folders> {
    let req = client.http().get(format!("{}?{QUERY}", base(client)));
    let v: serde_json::Value = authorized(client, req)
        .await?
        .send()
        .await?
        .error_for_status()
        .context("Conversation folders")?
        .json()
        .await?;
    Ok(folders_from(&v))
}

async fn send(
    client: &TeamsClient,
    method: reqwest::Method,
    path: &str,
    body: serde_json::Value,
) -> Result<()> {
    let url = format!("{}{path}?{QUERY}", base(client));
    let req = client.http().request(method, url);
    let resp = authorized(client, req).await?.json(&body).send().await?;
    let status = resp.status();
    if !status.is_success() {
        // Keep the service's error code (MaxFolderThreshold, …): the list
        // shows Teams' message for a limit.
        let text = resp.text().await.unwrap_or_default();
        anyhow::bail!("Conversation folders: {status} {}", error_code(&text));
    }
    Ok(())
}

/// The error code of a conversation folders error reply (`errorCode`, or
/// `error.code`), else its first 200 characters.
pub fn error_code(text: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
    v["errorCode"]
        .as_str()
        .or_else(|| v.pointer("/error/errorCode").and_then(|c| c.as_str()))
        .or_else(|| v.pointer("/error/code").and_then(|c| c.as_str()))
        .map(str::to_string)
        .unwrap_or_else(|| text.chars().take(200).collect())
}

fn encode(id: &str) -> String {
    url::form_urlencoded::byte_serialize(id.as_bytes())
        .collect::<String>()
        .replace('+', "%20")
}

/// Expand or collapse one section (Teams' updateConversationFolder).
pub async fn set_expanded(
    client: &TeamsClient,
    version: i64,
    folder: &Folder,
    expanded: bool,
) -> Result<()> {
    send(
        client,
        reqwest::Method::PUT,
        &format!("/{}", encode(&folder.id)),
        serde_json::json!({"folderHierarchyVersion": version, "folderName": folder.title_for_server(), "isExpanded": expanded, "sortType": folder.sort}),
    )
    .await
}

/// Expand or collapse several sections at once (Collapse all sections).
pub async fn set_all_expanded(
    client: &TeamsClient,
    version: i64,
    ids: &[String],
    expanded: bool,
) -> Result<()> {
    send(
        client,
        reqwest::Method::PATCH,
        "/batchUpdateExpandedState",
        serde_json::json!({"folderHierarchyVersion": version, "folderIds": ids, "isExpanded": expanded}),
    )
    .await
}

/// Rename one of your sections.
pub async fn rename(
    client: &TeamsClient,
    version: i64,
    folder: &Folder,
    name: &str,
    emoji: Option<&str>,
) -> Result<()> {
    send(
        client,
        reqwest::Method::PUT,
        &format!("/{}", encode(&folder.id)),
        rename_body(version, folder, name, emoji),
    )
    .await
}

/// A section's rename (Teams' updateConversationFolder): its name and,
/// when the icon changed, `emojiMetadataId` (a service key as in
/// create_body; "" takes it off, as Teams sends).
pub fn rename_body(
    version: i64,
    folder: &Folder,
    name: &str,
    emoji: Option<&str>,
) -> serde_json::Value {
    let mut body = serde_json::json!({"folderHierarchyVersion": version, "folderName": name, "isExpanded": folder.expanded, "sortType": folder.sort});
    if let Some(e) = emoji {
        body["emojiMetadataId"] = super::emoticons::server_key(e).into();
    }
    body
}

/// Create a section, optionally moving a conversation into it (Move to
/// section ▸ New section), out of the section it was in.
pub async fn create(
    client: &TeamsClient,
    version: i64,
    name: &str,
    item: Option<&str>,
    from: Option<&str>,
    emoji: Option<&str>,
) -> Result<()> {
    send(
        client,
        reqwest::Method::POST,
        "",
        create_body(version, name, item, from, emoji),
    )
    .await
}

/// A new section's body (Teams 26304's createConversationFolder): its
/// name, Custom order, expanded, its icon when it has one, and the
/// conversation it starts with. The icon is `emojiMetadataId`, the
/// emoticon's service key (Teams' 35652 `a`: the client's `like` is
/// `likeWithFaceMSER`).
pub fn create_body(
    version: i64,
    name: &str,
    item: Option<&str>,
    from: Option<&str>,
    emoji: Option<&str>,
) -> serde_json::Value {
    let mut actions = vec![serde_json::json!({"action": "AddFolder", "itemId": item})];
    if let (Some(item), Some(from)) = (item, from) {
        actions.push(serde_json::json!({"action": "RemoveItem", "folderId": from, "itemId": item}));
    }
    let mut body = serde_json::json!({"folderHierarchyVersion": version, "folderName": name, "sortType": "UserDefinedCustomOrder", "isExpanded": true, "actions": actions});
    if let Some(e) = emoji.filter(|e| !e.is_empty()) {
        body["emojiMetadataId"] = super::emoticons::server_key(e).into();
    }
    body
}

/// Remove one of your sections (its chats stay in the list).
pub async fn delete(client: &TeamsClient, version: i64, folder_id: &str) -> Result<()> {
    send(
        client,
        reqwest::Method::DELETE,
        &format!("/{}", encode(folder_id)),
        serde_json::json!({"folderHierarchyVersion": version}),
    )
    .await
}

/// Put a conversation into a section (first), taking it out of `from`.
pub async fn move_item(
    client: &TeamsClient,
    version: i64,
    item: &str,
    to: &str,
    from: Option<&str>,
) -> Result<()> {
    move_item_at(client, version, item, to, from, 0).await
}

/// Put a conversation into a section at `index` (Teams' keyboard drag
/// drops it between two of the section's items), taking it out of `from`.
pub async fn move_item_at(
    client: &TeamsClient,
    version: i64,
    item: &str,
    to: &str,
    from: Option<&str>,
    index: i64,
) -> Result<()> {
    let mut actions = vec![
        serde_json::json!({"action": "AddItem", "folderId": to, "itemId": item, "itemIndex": index.max(0)}),
    ];
    if let Some(from) = from {
        actions.push(serde_json::json!({"action": "RemoveItem", "folderId": from, "itemId": item}));
    }
    send(
        client,
        reqwest::Method::POST,
        "",
        serde_json::json!({"folderHierarchyVersion": version, "actions": actions}),
    )
    .await
}

/// Put a conversation at the end of a section, out of the one it was in
/// (Teams desktop 26304's community Move to section, 2026-12-11: POST
/// `{folderHierarchyVersion, actions: [{action: "AddItem", folderId,
/// itemId}]}`, no index).
pub async fn add_item(
    client: &TeamsClient,
    version: i64,
    item: &str,
    to: &str,
    from: Option<&str>,
) -> Result<()> {
    send(
        client,
        reqwest::Method::POST,
        "",
        add_item_body(version, item, to, from),
    )
    .await
}

pub fn add_item_body(version: i64, item: &str, to: &str, from: Option<&str>) -> serde_json::Value {
    let mut actions =
        vec![serde_json::json!({"action": "AddItem", "folderId": to, "itemId": item})];
    if let Some(from) = from {
        actions.push(serde_json::json!({"action": "RemoveItem", "folderId": from, "itemId": item}));
    }
    serde_json::json!({"folderHierarchyVersion": version, "actions": actions})
}

/// Put a section's conversations in this order (Teams' drag and drop or
/// Start reordering in Favorites or one of your sections, measured on
/// winpc 2026-11-16: POST `{folderHierarchyVersion, actions: [{action:
/// "ReorderItems", folderId, newItemsOrder}]}`).
pub async fn reorder_items(
    client: &TeamsClient,
    version: i64,
    folder_id: &str,
    order: &[String],
) -> Result<()> {
    send(
        client,
        reqwest::Method::POST,
        "",
        reorder_items_body(version, folder_id, order),
    )
    .await
}

/// Put the sections in a new order (Teams 26304's
/// updateConversationFoldersOrder: the base request with
/// `actions: [{action: "ReorderFolders", newFoldersOrder}]`).
pub async fn reorder_folders(client: &TeamsClient, version: i64, order: &[String]) -> Result<()> {
    send(
        client,
        reqwest::Method::POST,
        "",
        reorder_folders_body(version, order),
    )
    .await
}

/// The service wants every folder in a new order, hidden ones too: the
/// shown sections' new order (`moved`) takes the places they had in
/// `all`, the rest stay where they are.
pub fn full_folder_order(all: &[String], moved: &[String]) -> Vec<String> {
    let mut next = moved.iter().filter(|m| all.contains(m));
    all.iter()
        .map(|id| {
            if moved.contains(id) {
                next.next().cloned().unwrap_or_else(|| id.clone())
            } else {
                id.clone()
            }
        })
        .collect()
}

pub fn reorder_folders_body(version: i64, order: &[String]) -> serde_json::Value {
    serde_json::json!({
        "folderHierarchyVersion": version,
        "supportsAdditionalSystemGeneratedFolders": true,
        "supportsSliceItems": true,
        "actions": [{"action": "ReorderFolders", "newFoldersOrder": order}],
    })
}

pub fn reorder_items_body(version: i64, folder_id: &str, order: &[String]) -> serde_json::Value {
    serde_json::json!({
        "folderHierarchyVersion": version,
        "supportsAdditionalSystemGeneratedFolders": true,
        "supportsSliceItems": true,
        "actions": [{"action": "ReorderItems", "folderId": folder_id, "newItemsOrder": order}],
    })
}

/// Change a section's Sort (`sortType`), View (`viewType`: All,
/// UnreadOnly) or, for Teams and channels, Display
/// (`isHierarchicalViewEnabled`): Teams' updateConversationFolder, which
/// sends only what changes (measured: Teams web's section menu,
/// 2026-12-09).
pub async fn update_folder(
    client: &TeamsClient,
    version: i64,
    folder: &Folder,
    sort: Option<&str>,
    view: Option<&str>,
    hierarchical: Option<bool>,
) -> Result<()> {
    // (As Teams' worker builds it: its base request, then only the fields
    // being changed; no folder name. With the name, a Display change to
    // Teams and channels came back 400 Bad Request, 2026-12-09.)
    let mut body = serde_json::json!({
        "folderHierarchyVersion": version,
        "supportsAdditionalSystemGeneratedFolders": true,
        "supportsSliceItems": true,
    });
    if let Some(s) = sort {
        body["sortType"] = s.into();
    }
    if let Some(v) = view {
        body["viewType"] = v.into();
    }
    if let Some(h) = hierarchical {
        body["isHierarchicalViewEnabled"] = h.into();
    }
    send(
        client,
        reqwest::Method::PUT,
        &format!("/{}", encode(&folder.id)),
        body,
    )
    .await
}

/// How a Quick views slice shows (Teams' UpdateItem with its
/// selectedGesture: AlwaysShowWhenNonEmpty, ShowIfUnread or Hide), and
/// (`first_nav`, ms) when you first opened it.
pub async fn set_slice_gesture(
    client: &TeamsClient,
    version: i64,
    folder_id: &str,
    slice: &str,
    gesture: &str,
    first_nav: Option<i64>,
) -> Result<()> {
    let mut action = serde_json::json!({"action": "UpdateItem", "folderId": folder_id, "itemId": slice, "selectedGesture": gesture});
    if let Some(t) = first_nav {
        action["firstNavAt"] = t.into();
    }
    send(
        client,
        reqwest::Method::POST,
        "",
        serde_json::json!({"folderHierarchyVersion": version, "actions": [action]}),
    )
    .await
}

/// Take a conversation out of a section.
pub async fn remove_item(client: &TeamsClient, version: i64, item: &str, from: &str) -> Result<()> {
    send(
        client,
        reqwest::Method::POST,
        "",
        serde_json::json!({"folderHierarchyVersion": version, "actions": [{"action": "RemoveItem", "folderId": from, "itemId": item}]}),
    )
    .await
}

impl Folder {
    /// One of your own sections (the server says UserCreated; older
    /// clients UserDefined).
    pub fn is_users(&self) -> bool {
        matches!(self.kind.as_str(), "UserCreated" | "UserDefined")
    }

    /// The name the server keeps (system sections keep their type name).
    fn title_for_server(&self) -> String {
        if self.is_users() {
            self.title.clone()
        } else {
            self.kind.clone()
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_new_section_order_keeps_the_hidden_folders_in_place() {
        let all: Vec<String> = ["q", "h1", "fav", "chats", "h2", "tc"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let moved: Vec<String> = ["q", "chats", "fav", "tc"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            full_folder_order(&all, &moved),
            ["q", "h1", "chats", "fav", "h2", "tc"]
        );
        assert_eq!(full_folder_order(&all, &[]), all);
    }

    #[test]
    fn sections_reorder_as_teams_reorder_folders() {
        let b = reorder_folders_body(7, &["a".to_string(), "b".to_string()]);
        assert_eq!(b["folderHierarchyVersion"], 7);
        assert_eq!(b["actions"][0]["action"], "ReorderFolders");
        assert_eq!(
            b["actions"][0]["newFoldersOrder"],
            serde_json::json!(["a", "b"])
        );
    }

    #[test]
    fn a_section_carries_its_icon_as_teams() {
        // As Teams 26304 sent them (2026-12-11): heart is heart, the
        // client's like is likeWithFaceMSER, and "" takes the icon off.
        let b = create_body(3, "Plans", None, None, Some("heart"));
        assert_eq!(b["emojiMetadataId"], "heart");
        let like = create_body(3, "Plans", None, None, Some("like"));
        assert_eq!(like["emojiMetadataId"], "likeWithFaceMSER");
        let none = create_body(3, "Plans", None, None, None);
        assert!(none.get("emojiMetadataId").is_none());
        let f = Folder {
            id: "f".into(),
            expanded: true,
            sort: "UserDefinedCustomOrder".into(),
            ..Default::default()
        };
        assert_eq!(rename_body(3, &f, "Plans", Some(""))["emojiMetadataId"], "");
        let like = rename_body(3, &f, "Plans", Some("like"));
        assert_eq!(like["emojiMetadataId"], "likeWithFaceMSER");
        assert!(
            rename_body(3, &f, "Plans", None)
                .get("emojiMetadataId")
                .is_none()
        );
        let v = serde_json::json!({"folderHierarchyVersion": 1, "conversationFolders": [
            {"id": "t~u~abc", "folderType": "UserCreated", "name": "Plans", "emojiMetadataId": "likeWithFaceMSER", "conversationFolderItems": []},
            {"id": "t~u~def", "folderType": "UserCreated", "name": "Later", "conversationFolderItems": []}
        ], "conversationFolderOrder": ["t~u~abc", "t~u~def"]});
        let got = folders_from(&v);
        assert_eq!(got.folders[0].emoji, "like");
        assert_eq!(got.folders[1].emoji, "");
    }

    #[test]
    fn a_community_goes_to_a_section_as_teams_sends_it() {
        // Teams desktop 26304, OST Test Community ▸ Move to section ▸
        // Favorites (2026-12-11).
        let id = "19:eyJfdHlwZSI6Ikdyb3VwIiwiaWQiOiIyMTA0Nzg1Mzg4MTU4OTc2In0@EngageCommunity";
        assert_eq!(
            add_item_body(7, id, "a~b~Favorites", None),
            serde_json::json!({"folderHierarchyVersion": 7, "actions": [
                {"action": "AddItem", "folderId": "a~b~Favorites", "itemId": id}
            ]})
        );
        let moved = add_item_body(7, id, "t~u~abc", Some("a~b~Favorites"));
        assert_eq!(moved["actions"][1]["action"], "RemoveItem");
        assert_eq!(moved["actions"][1]["folderId"], "a~b~Favorites");
    }

    #[test]
    fn a_refused_change_keeps_the_service_code() {
        assert_eq!(
            error_code(r#"{"errorCode":"MaxFolderThreshold","message":"x"}"#),
            "MaxFolderThreshold"
        );
        assert_eq!(
            error_code(r#"{"error":{"code":"MaxItemsPerFolderThreshold"}}"#),
            "MaxItemsPerFolderThreshold"
        );
        assert_eq!(error_code("plain"), "plain");
        assert_eq!(
            error_code(
                r#"{"conversationFolders":null,"error":{"errorCode":"InvalidReorderFolderList","httpCode":400}}"#
            ),
            "InvalidReorderFolderList"
        );
    }

    #[test]
    fn folders_read_in_server_order_without_hidden_sections() {
        // ost-test1's folders (2026-11-09), trimmed.
        let v = serde_json::json!({
            "folderHierarchyVersion": 1793898075182i64,
            "conversationFolders": [
                {"id": "t~u~Favorites", "sortType": "UserDefinedCustomOrder", "name": "Favorites", "folderType": "Favorites", "isExpanded": true, "isDeleted": false,
                 "conversationFolderItems": [{"conversationId": "48:notes"}]},
                {"id": "t~u~RecentChats", "sortType": "MostRecent", "name": "RecentChats", "folderType": "RecentChats", "isExpanded": true, "isDeleted": false},
                {"id": "t~u~TeamsAndChannels", "sortType": "NameAlphabetical", "name": "TeamsAndChannels", "folderType": "TeamsAndChannels", "isExpanded": false, "isDeleted": false},
                {"id": "t~u~MeetingChats", "sortType": "MostRecent", "name": "MeetingChats", "folderType": "MeetingChats", "isExpanded": true, "isDeleted": false},
                {"id": "t~u~QuickViews", "sortType": "UserDefinedCustomOrder", "name": "QuickViews", "folderType": "QuickViews", "isExpanded": true, "isDeleted": false,
                 "conversationFolderItems": [{"conversationId": "slice-activities-mentions", "itemType": "Slice"}]},
                {"id": "t~u~abc", "sortType": "UserDefinedCustomOrder", "name": "Projects", "folderType": "UserCreated", "isExpanded": true, "isDeleted": false,
                 "conversationFolderItems": [{"conversationId": "19:x@thread.v2"}]},
                {"id": "t~u~gone", "name": "Old", "folderType": "UserDefined", "isDeleted": true},
            ],
            "conversationFolderOrder": ["t~u~QuickViews", "t~u~Favorites", "t~u~abc", "t~u~RecentChats", "t~u~MeetingChats", "t~u~TeamsAndChannels"],
        });
        let f = folders_from(&v);
        assert_eq!(f.version, 1793898075182);
        // The whole order is kept, folders not shown (MeetingChats) too.
        assert_eq!(f.order.len(), 6);
        assert!(f.order.iter().any(|o| o == "t~u~MeetingChats"));
        let titles: Vec<&str> = f.folders.iter().map(|x| x.title.as_str()).collect();
        assert_eq!(
            titles,
            vec![
                "Quick views",
                "Favorites",
                "Projects",
                "Chats",
                "Teams and channels"
            ]
        );
        assert_eq!(f.folders[1].items, vec!["48:notes"]);
        assert!(!f.folders[4].expanded);
        assert_eq!(f.folders[2].title_for_server(), "Projects");
        assert_eq!(f.folders[3].title_for_server(), "RecentChats");
    }

    #[test]
    fn reorder_is_teams_reorder_items_action() {
        // As Teams sent it for "OST TEST section" (winpc, 2026-11-16).
        let b = reorder_items_body(
            1794849130186,
            "300e6272",
            &["19:b@thread.v2".into(), "19:a@thread.v2".into()],
        );
        assert_eq!(b["folderHierarchyVersion"], 1794849130186i64);
        assert_eq!(b["actions"][0]["action"], "ReorderItems");
        assert_eq!(b["actions"][0]["folderId"], "300e6272");
        assert_eq!(
            b["actions"][0]["newItemsOrder"],
            serde_json::json!(["19:b@thread.v2", "19:a@thread.v2"])
        );
    }
}

#[cfg(test)]
#[path = "folders_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "folders_reorder_tests.rs"]
mod reorder_tests;
