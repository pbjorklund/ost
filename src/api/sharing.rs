//! OneDrive's share dialog, as Teams opens it (docs/spec/onedrive-share.md):
//! SharePoint's sharing REST methods on a file's list item, with a token
//! for the file's SharePoint host.

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

/// A file as SharePoint's sharing methods address it: its site, list and
/// item (the search result's SpWebUrl / SiteName, ListId and UniqueId).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default)]
pub struct ItemRef {
    pub site: String,
    pub list: String,
    pub item: String,
}

impl ItemRef {
    fn method(&self, name: &str) -> String {
        let quote = |s: &str| {
            url::form_urlencoded::byte_serialize(
                format!("'{}'", s.trim_matches(|c| c == '{' || c == '}')).as_bytes(),
            )
            .collect::<String>()
        };
        format!(
            "{}/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)/{name}?@a1={}&@a2={}",
            self.site.trim_end_matches('/'),
            quote(&self.list),
            quote(&self.item)
        )
    }
}

/// A person with access: their name, address, sign-in name and role
/// (3 owner, 2 can edit, 1 can view), and how (direct or through a link).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Person {
    pub name: String,
    pub email: String,
    pub login: String,
    pub role: i64,
    pub direct: bool,
    /// Their directory id, for their picture (filled by `with_object_ids`).
    pub oid: String,
}

/// A sharing link.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Link {
    pub url: String,
    pub share_id: String,
    pub kind: i64,
    /// 0 anyone, 1 the organisation, 2 specific people.
    pub scope: i64,
    pub edit: bool,
    pub expiration: String,
    pub requires_password: bool,
    pub members: Vec<Person>,
}

/// What the dialog shows for a file.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Info {
    pub name: String,
    pub tenant: String,
    pub direct_url: String,
    /// The default link: scope (0 anyone, 1 organisation, 2 people), edit,
    /// and whether it is "Only people with existing access".
    pub default_scope: i64,
    pub default_edit: bool,
    pub default_existing: bool,
    /// Owner first, then people through links, then direct access, each
    /// once with their highest role.
    pub people: Vec<Person>,
    pub links: Vec<Link>,
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn results(v: &Value) -> &[Value] {
    v.get("results")
        .and_then(Value::as_array)
        .or_else(|| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or_default()
}

fn person(p: &Value, role: i64, direct: bool) -> Person {
    Person {
        name: s(&p["name"]),
        email: s(&p["email"]),
        login: s(&p["loginName"]),
        role,
        direct,
        oid: String::new(),
    }
}

/// A link's scope from its kind (SharePoint's SharingLinkKind).
fn scope_of(kind: i64) -> i64 {
    match kind {
        4 | 5 => 0,
        2 | 3 => 1,
        _ => 2,
    }
}

/// GetSharingInformation's reply, as the dialog reads it.
pub fn parse_info(reply: &Value) -> Info {
    let d = reply.get("d").unwrap_or(reply);
    let pi = &d["permissionsInformation"];
    let links: Vec<Link> = results(&pi["links"])
        .iter()
        .filter(|l| !s(&l["linkDetails"]["Url"]).is_empty())
        .map(|l| {
            let ld = &l["linkDetails"];
            let kind = ld["LinkKind"].as_i64().unwrap_or_default();
            let edit = ld["IsEditLink"].as_bool().unwrap_or(matches!(kind, 3 | 5));
            Link {
                url: s(&ld["Url"]),
                share_id: s(&ld["ShareId"]),
                kind,
                scope: scope_of(kind),
                edit,
                expiration: s(&ld["Expiration"]),
                requires_password: ld["RequiresPassword"].as_bool().unwrap_or_default(),
                members: results(&l["linkMembers"])
                    .iter()
                    .map(|m| person(m, if edit { 2 } else { 1 }, false))
                    .collect(),
            }
        })
        .collect();
    let mut people: Vec<Person> = Vec::new();
    let mut add = |p: Person| {
        if p.login.is_empty() {
            return;
        }
        match people
            .iter_mut()
            .find(|q| q.login.eq_ignore_ascii_case(&p.login))
        {
            Some(q) => {
                q.role = q.role.max(p.role);
                q.direct |= p.direct;
            }
            None => people.push(p),
        }
    };
    for a in results(&pi["siteAdmins"]) {
        add(person(&a["principal"], 3, true));
    }
    for l in &links {
        for m in &l.members {
            add(m.clone());
        }
    }
    for p in results(&pi["principals"]) {
        add(person(
            &p["principal"],
            p["role"].as_i64().unwrap_or(1),
            true,
        ));
    }
    Info {
        name: s(&d["displayName"]),
        tenant: s(&d["tenantDisplayName"]),
        direct_url: s(&d["directUrl"]),
        default_scope: d["defaultShareLinkScope"].as_i64().unwrap_or(1),
        default_edit: d["defaultShareLinkPermission"].as_i64() == Some(2),
        default_existing: d["defaultShareLinkToExistingAccess"]
            .as_bool()
            .unwrap_or_default(),
        people,
        links,
    }
}

/// POST a SharePoint REST method with a token for the site's host.
pub(crate) async fn post(url: &str, body: &Value) -> Result<Value> {
    post_with(url, body, &[]).await
}

/// `post` with extra headers.
pub(crate) async fn post_with(url: &str, body: &Value, headers: &[(&str, &str)]) -> Result<Value> {
    send_with(reqwest::Method::POST, url, body, headers).await
}

/// A SharePoint REST call with a body, by any method (OneDrive edits a
/// comment with PATCH).
pub(crate) async fn send_with(
    method: reqwest::Method,
    url: &str,
    body: &Value,
    headers: &[(&str, &str)],
) -> Result<Value> {
    let text = send_text(method, url, body, headers).await?;
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

/// `send_with`'s reply as text (SharePoint answers some calls with HTML).
pub(crate) async fn send_text(
    method: reqwest::Method,
    url: &str,
    body: &Value,
    headers: &[(&str, &str)],
) -> Result<String> {
    let host = crate::auth::token_hosts::ensure_sharepoint(url)?;
    let token = crate::auth::oauth::access_token_for(&format!("{host}/.default")).await?;
    // OData-verbose unless the caller gives its own Accept / Content-Type
    // (SharePoint's v2.x API takes plain JSON).
    let pick = |name: &str| {
        headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| *v)
            .unwrap_or("application/json;odata=verbose")
    };
    let resp = crate::auth::token_hosts::http_client()
        .request(method, url)
        .bearer_auth(token)
        .header("accept", pick("accept"))
        .header("content-type", pick("content-type"));
    let resp = headers
        .iter()
        .filter(|(k, _)| {
            !k.eq_ignore_ascii_case("accept") && !k.eq_ignore_ascii_case("content-type")
        })
        .fold(resp, |r, (k, v)| r.header(*k, *v))
        .body(body.to_string())
        .send()
        .await
        .with_context(|| format!("SharePoint {url}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        let msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v["error"]["message"]["value"].as_str().map(str::to_string))
            .unwrap_or_else(|| text.chars().take(200).collect());
        bail!("SharePoint {status}: {msg}");
    }
    Ok(text)
}

/// The file's sharing: who has access, its links and the default link.
pub async fn info(item: &ItemRef) -> Result<Info> {
    let url = item.method("GetSharingInformation")
        + "&$Expand=pickerSettings,permissionsInformation,sharingLinkTemplates";
    let reply = post(
        &url,
        &json!({"request": {"maxPrincipalsToReturn": 100, "maxLinkMembersToReturn": 100}}),
    )
    .await?;
    Ok(parse_info(&reply))
}

/// Fill in people's directory ids (Graph, by address) so their pictures
/// show; those Graph can't find keep initials.
pub async fn with_object_ids(client: &super::client::TeamsClient, info: &mut Info) {
    let emails: Vec<String> = info
        .people
        .iter()
        .chain(info.links.iter().flat_map(|l| l.members.iter()))
        .map(|p| p.email.clone())
        .collect();
    let found = object_ids(client, &emails).await;
    let fill = |p: &mut Person| {
        p.oid = found
            .get(&p.email.to_ascii_lowercase())
            .cloned()
            .unwrap_or_default()
    };
    info.people.iter_mut().for_each(fill);
    info.links
        .iter_mut()
        .flat_map(|l| l.members.iter_mut())
        .for_each(fill);
}

/// Directory ids for addresses (lowercased), from Graph; those Graph can't
/// find are left out.
pub async fn object_ids(
    client: &super::client::TeamsClient,
    emails: &[String],
) -> std::collections::HashMap<String, String> {
    use futures::StreamExt;
    let mut emails: Vec<String> = emails
        .iter()
        .map(|e| e.to_ascii_lowercase())
        .filter(|e| !e.is_empty())
        .collect();
    emails.sort();
    emails.dedup();
    futures::stream::iter(emails)
        .map(|e| async move {
            let id = match client
                .graph_get_opt(&format!(
                    "/users/{}?$select=id",
                    url::form_urlencoded::byte_serialize(e.as_bytes()).collect::<String>()
                ))
                .await
            {
                Ok(Some(r)) => r
                    .json::<Value>()
                    .await
                    .ok()
                    .map(|v| s(&v["id"]))
                    .unwrap_or_default(),
                _ => String::new(),
            };
            (e, id)
        })
        .buffer_unordered(6)
        .collect::<Vec<_>>()
        .await
        .into_iter()
        .filter(|(_, id)| !id.is_empty())
        .collect()
}

/// The people picker's suggestions for `query` (SharePoint's entities,
/// kept whole: Send passes them back).
pub async fn search_people(site: &str, query: &str) -> Result<Vec<Value>> {
    let url = format!(
        "{}/_api/SP.UI.ApplicationPages.ClientPeoplePickerWebServiceInterface.ClientPeoplePickerSearchUser",
        site.trim_end_matches('/')
    );
    let reply = post(
        &url,
        &json!({"queryParams": {
            "QueryString": query, "MaximumEntitySuggestions": 30, "AllowEmailAddresses": true,
            "PrincipalType": 13, "PrincipalSource": 15, "UseSubstrateSearch": true,
            "QuerySettings": {"__metadata": {"type": "SP.UI.ApplicationPages.PeoplePickerQuerySettings"}, "ExcludeAllUsersOnTenantClaim": false, "IsSharing": true}
        }}),
    )
    .await?;
    Ok(parse_picker(&reply))
}

/// ClientPeoplePickerSearchUser's reply: a JSON string of entities.
pub fn parse_picker(reply: &Value) -> Vec<Value> {
    let text = reply["d"]["ClientPeoplePickerSearchUser"]
        .as_str()
        .unwrap_or("[]");
    serde_json::from_str::<Vec<Value>>(text).unwrap_or_default()
}

/// Send: give the picked people access (edit or view) and mail them the
/// message.
pub async fn send(item: &ItemRef, people: &[Value], edit: bool, message: &str) -> Result<()> {
    let reply = post(
        &item.method("ShareObject"),
        &share_object_body(people, edit, message),
    )
    .await?;
    let d = reply.get("d").unwrap_or(&reply);
    if let Some(err) = d["ErrorMessage"].as_str().filter(|e| !e.is_empty()) {
        bail!("{err}");
    }
    Ok(())
}

pub fn share_object_body(people: &[Value], edit: bool, message: &str) -> Value {
    json!({
        "peoplePickerInput": Value::Array(people.to_vec()).to_string(),
        "roleValue": if edit { "role:1073741827" } else { "role:1073741826" },
        "sendEmail": true,
        "emailBody": message,
        "includeAnonymousLinkInEmail": false,
        "propagateAcl": true,
        "useSimplifiedRoles": true,
    })
}

/// A link's kind for a scope and role.
pub fn link_kind(scope: i64, edit: bool) -> i64 {
    match (scope, edit) {
        (0, true) => 5,
        (0, false) => 4,
        (1, true) => 3,
        (1, false) => 2,
        _ => 6,
    }
}

/// Copy link: make (or reuse) the link for a scope and role; its address
/// and share id. Scope 4 is Teams' "People currently in this chat" (a
/// specific-people link the chat service opens to the chat's members).
pub async fn create_link(
    item: &ItemRef,
    scope: i64,
    edit: bool,
    expiration: &str,
    password: &str,
) -> Result<(String, String)> {
    create_link_for(item, &share_link_body(scope, edit, expiration, password)).await
}

/// A people picker entry for someone in a chat, as OneDrive's Link
/// settings puts the chat's members in a "People currently in this chat"
/// link (Teams' compose card, 2026-11-16).
pub fn picker_entry(email: &str, name: &str, oid: &str) -> Value {
    json!({"Key": format!("i:0#.f|membership|{}", email.to_ascii_lowercase()), "DisplayText": if name.is_empty() { email } else { name }, "IsResolved": true,
        "Description": email, "EntityType": "User",
        "EntityData": {"IsAltSecIdPresent": false, "Title": null, "Email": email, "MobilePhone": null, "ObjectId": oid, "UserIdentityType": 0, "IsExternal": false, "Department": null},
        "MultipleMatches": [], "ProviderName": "Tenant", "ProviderDisplayName": "Tenant"})
}

/// ShareLink's body for a link the compose card's Link settings makes: in
/// a chat, "People currently in this chat" names its members (all of
/// them, you too) in `peoplePickerInput`.
pub fn compose_link_body(
    scope: i64,
    edit: bool,
    expiration: &str,
    password: &str,
    people: &[Value],
) -> Value {
    let mut b = share_link_body(scope, edit, expiration, password);
    if scope == 4 && !people.is_empty() {
        b["request"]["peoplePickerInput"] = json!(Value::Array(people.to_vec()).to_string());
    }
    b
}

/// ShareLink's body for Copy link's Link settings: "People you choose"
/// with the people picked is the restricted body "People currently in
/// this chat" uses (scope 2, linkKind 6) naming them in
/// `peoplePickerInput`, as Teams sends it (Teams desktop on testpc2,
/// 2026-12-08); any other choice is the plain body.
pub fn link_body(
    scope: i64,
    edit: bool,
    expiration: &str,
    password: &str,
    people: &[Value],
) -> Value {
    if scope == 2 && !people.is_empty() {
        return compose_link_body(4, edit, expiration, password, people);
    }
    compose_link_body(scope, edit, expiration, password, people)
}

/// Make (or reuse) a link with a ShareLink body; its address and share id.
pub async fn create_link_for(item: &ItemRef, body: &Value) -> Result<(String, String)> {
    let reply = post(&item.method("ShareLink"), body).await?;
    let info = &reply["d"]["ShareLink"]["sharingLinkInfo"];
    let url = s(&info["Url"]);
    if url.is_empty() {
        bail!("No link came back");
    }
    Ok((url, s(&info["ShareId"])))
}

/// Request files (a folder's): an upload-only Anyone link with the
/// request's description (linkKind 6, role 8), as OneDrive's dialog makes
/// it; with people, the same call also emails it to them. Returns the
/// link and its share id.
pub async fn file_request(
    item: &ItemRef,
    description: &str,
    people: &[Value],
    message: &str,
) -> Result<(String, String)> {
    let reply = post(
        &item.method("ShareLink"),
        &file_request_body(description, people, message),
    )
    .await?;
    let info = &reply["d"]["ShareLink"]["sharingLinkInfo"];
    let url = s(&info["Url"]);
    if url.is_empty() {
        bail!("Something went wrong, please try again");
    }
    Ok((url, s(&info["ShareId"])))
}

pub fn file_request_body(description: &str, people: &[Value], message: &str) -> Value {
    let mut request = json!({ "createLink": true, "settings": {
        "allowAnonymousAccess": true, "linkKind": 6, "expiration": null, "restrictShareMembership": false,
        "updatePassword": false, "password": "", "description": description, "role": 8,
        "applicationLink": false, "limitUseToApplication": false,
    }});
    if !people.is_empty() {
        request["emailData"] = json!({ "body": message });
        request["peoplePickerInput"] = json!(Value::Array(people.to_vec()).to_string());
    }
    json!({ "request": request })
}

pub fn share_link_body(scope: i64, edit: bool, expiration: &str, password: &str) -> Value {
    if scope == 4 {
        return json!({"request": {"createLink": true, "settings": {
            "linkKind": 6, "expiration": if expiration.is_empty() { Value::Null } else { Value::from(expiration) },
            "role": if edit { 2 } else { 1 }, "restrictShareMembership": true,
            "updatePassword": false, "password": "", "scope": 2, "nav": "",
        }}});
    }
    json!({"request": {"createLink": true, "settings": {
        "allowAnonymousAccess": scope == 0,
        "linkKind": link_kind(scope, edit),
        "expiration": if expiration.is_empty() { Value::Null } else { Value::from(expiration) },
        "role": if edit { 2 } else { 1 },
        "restrictShareMembership": false,
        "updatePassword": !password.is_empty(),
        "password": password,
        "scope": scope,
        "nav": "",
    }}})
}

/// Whether each person (by sign-in name) can open the file already
/// (SharePoint's CheckPermissions, as Teams' share dialog asks).
pub async fn check_access(item: &ItemRef, upns: &[String]) -> Result<Vec<(String, bool)>> {
    let recipients: Vec<Value> = upns
        .iter()
        .map(|u| json!({ "email": format!("i:0#.f|membership|{}", u.to_ascii_lowercase()) }))
        .collect();
    let reply = post(
        &item.method("CheckPermissions"),
        &json!({ "recipients": recipients }),
    )
    .await?;
    Ok(results(&reply["d"]["CheckPermissions"])
        .iter()
        .map(|r| {
            (
                s(&r["inputEntity"])
                    .rsplit('|')
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                r["hasAccess"].as_bool().unwrap_or_default(),
            )
        })
        .collect())
}

/// A person's direct access: 2 edit, 1 view, 0 none.
pub async fn set_role(item: &ItemRef, login: &str, role: i64) -> Result<()> {
    post(
        &item.method("UpdateDocumentSharingInfo"),
        &json!({
            "userRoleAssignments": [{"UserId": login, "Role": role}],
            "validateExistingPermissions": false, "additiveMode": false,
            "sendServerManagedNotification": false, "customMessage": null,
            "includeAnonymousLinksInNotification": false, "propagateAcl": true,
        }),
    )
    .await?;
    Ok(())
}

/// Delete a link.
pub async fn delete_link(item: &ItemRef, kind: i64, share_id: &str) -> Result<()> {
    post(
        &item.method("UnshareLink"),
        &json!({"linkKind": kind, "shareId": share_id}),
    )
    .await?;
    Ok(())
}

/// Stop sharing: only the owners keep access (SharePoint's UnshareObject,
/// with the address of the file's library).
pub async fn stop_sharing(item: &ItemRef) -> Result<()> {
    let root = get(&format!(
        "{}/_api/web/lists(guid'{}')/RootFolder?$select=ServerRelativeUrl",
        item.site.trim_end_matches('/'),
        item.list.trim_matches(|c| c == '{' || c == '}')
    ))
    .await?;
    let rel = s(&root["d"]["ServerRelativeUrl"]);
    let host = crate::auth::token_hosts::ensure_sharepoint(&item.site)?;
    post(
        &item.method("UnshareObject"),
        &json!({ "url": format!("{host}{rel}") }),
    )
    .await?;
    Ok(())
}

/// DELETE a SharePoint REST resource with a token for the site's host.
pub(crate) async fn delete(url: &str) -> Result<()> {
    let host = crate::auth::token_hosts::ensure_sharepoint(url)?;
    let token = crate::auth::oauth::access_token_for(&format!("{host}/.default")).await?;
    let resp = crate::auth::token_hosts::http_client()
        .delete(url)
        .bearer_auth(token)
        .header("accept", "application/json;odata=verbose")
        .send()
        .await
        .with_context(|| format!("SharePoint {url}"))?;
    if !resp.status().is_success() {
        let status = resp.status();
        bail!(
            "SharePoint {status}: {}",
            resp.text()
                .await
                .unwrap_or_default()
                .chars()
                .take(200)
                .collect::<String>()
        );
    }
    Ok(())
}

/// Graph's address of someone's picture, by sign-in address (96 px).
pub fn user_photo_path(address: &str) -> String {
    let who: String = url::form_urlencoded::byte_serialize(address.as_bytes()).collect();
    format!("/users/{who}/photos/96x96/$value")
}

/// The picture SharePoint's dialogs show for someone, by sign-in address:
/// their directory photo (Graph), or `None` when they have none (the
/// dialogs then show SharePoint's grey figure, which the app draws).
pub async fn user_photo(
    client: &super::client::TeamsClient,
    address: &str,
) -> Result<Option<Vec<u8>>> {
    match client.graph_get(&user_photo_path(address)).await {
        Ok(resp) => {
            let bytes = resp.bytes().await.context("Picture download")?;
            Ok((!bytes.is_empty()).then(|| bytes.to_vec()))
        }
        Err(e)
            if e.downcast_ref::<super::client::HttpError>()
                .is_some_and(|h| h.status == 404) =>
        {
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

/// GET a SharePoint REST resource with a token for the site's host.
pub(crate) async fn get(url: &str) -> Result<Value> {
    get_with(url, &[]).await
}

/// `get` with extra headers.
pub(crate) async fn get_with(url: &str, headers: &[(&str, &str)]) -> Result<Value> {
    let host = crate::auth::token_hosts::ensure_sharepoint(url)?;
    let token = crate::auth::oauth::access_token_for(&format!("{host}/.default")).await?;
    // OData-verbose unless the caller asks for another Accept (SharePoint's
    // v2.x API answers plain JSON, as OneDrive asks for it).
    let accept = headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case("accept"))
        .map(|(_, v)| *v)
        .unwrap_or("application/json;odata=verbose");
    let req = crate::auth::token_hosts::http_client()
        .get(url)
        .bearer_auth(token)
        .header("accept", accept);
    let resp = headers
        .iter()
        .filter(|(k, _)| !k.eq_ignore_ascii_case("accept"))
        .fold(req, |r, (k, v)| r.header(*k, *v))
        .send()
        .await
        .with_context(|| format!("SharePoint {url}"))?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if !status.is_success() {
        bail!(
            "SharePoint {status}: {}",
            text.chars().take(200).collect::<String>()
        );
    }
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn file_requests_are_onedrives() {
        // Teams' request for "OST test 113" on Attachments (2026-11-12).
        assert_eq!(
            file_request_body("OST test 113", &[], ""),
            json!({"request":{"createLink":true,"settings":{"allowAnonymousAccess":true,"linkKind":6,"expiration":null,"restrictShareMembership":false,"updatePassword":false,"password":"","description":"OST test 113","role":8,"applicationLink":false,"limitUseToApplication":false}}})
        );
        let b = file_request_body("x", &[json!({"Key": "k"})], "hi");
        assert_eq!(
            (
                b["request"]["emailData"]["body"].as_str(),
                b["request"]["peoplePickerInput"].as_str()
            ),
            (Some("hi"), Some("[{\"Key\":\"k\"}]"))
        );
    }

    #[test]
    fn methods_address_the_item() {
        let item = ItemRef {
            site: "https://x-my.sharepoint.com/personal/a_b_com".into(),
            list: "0e0a18f3-101b-4090-a53e-1e24c4d98efd".into(),
            item: "{f8d1feba-9776-4860-85bf-de05ef77a4ad}".into(),
        };
        assert_eq!(
            item.method("ShareLink"),
            "https://x-my.sharepoint.com/personal/a_b_com/_api/web/lists/getbyid(@a1)/GetItemByUniqueId(@a2)/ShareLink?@a1=%270e0a18f3-101b-4090-a53e-1e24c4d98efd%27&@a2=%27f8d1feba-9776-4860-85bf-de05ef77a4ad%27"
        );
    }

    #[test]
    fn info_reads_people_and_links() {
        // ost-attachment-test.txt with its Anyone link (2026-11-11), plus a
        // direct viewer.
        let reply = json!({"d": {
            "displayName": "ost-attachment-test.txt", "tenantDisplayName": "Secure Coast Network Solutions",
            "directUrl": "https://x/:t:/r/f.txt", "defaultShareLinkScope": 0, "defaultShareLinkPermission": 2,
            "defaultShareLinkToExistingAccess": false,
            "permissionsInformation": {
                "siteAdmins": {"results": [{"principal": {"name": "OST Test 1", "email": "ost-test1@x.com", "loginName": "i:0#.f|membership|ost-test1@x.com"}, "role": 3}]},
                "principals": {"results": [{"principal": {"name": "OST Test 2", "email": "ost-test2@x.com", "loginName": "i:0#.f|membership|ost-test2@x.com"}, "role": 1}]},
                "links": {"results": [
                    {"linkDetails": {"Url": null, "LinkKind": 2, "ShareId": "00000000-0000-0000-0000-000000000000"}, "linkMembers": {"results": []}},
                    {"linkDetails": {"Url": "https://x/:t:/p/a/IQC", "LinkKind": 5, "IsEditLink": true, "ShareId": "1998683b", "Expiration": "", "RequiresPassword": false},
                     "linkMembers": {"results": [{"name": "Randy Northrup", "email": "Randy@x.com", "loginName": "i:0#.f|membership|randy@x.com"}]}}
                ]}
            }
        }});
        let i = parse_info(&reply);
        assert_eq!(
            (i.default_scope, i.default_edit, i.default_existing),
            (0, true, false)
        );
        assert_eq!(i.links.len(), 1);
        assert_eq!(
            (
                i.links[0].scope,
                i.links[0].edit,
                i.links[0].share_id.as_str()
            ),
            (0, true, "1998683b")
        );
        let roles: Vec<(&str, i64, bool)> = i
            .people
            .iter()
            .map(|p| (p.name.as_str(), p.role, p.direct))
            .collect();
        assert_eq!(
            roles,
            [
                ("OST Test 1", 3, true),
                ("Randy Northrup", 2, false),
                ("OST Test 2", 1, true)
            ]
        );
    }

    #[test]
    fn bodies_are_teams_bodies() {
        // As OneDrive's dialog sent them in Teams (2026-11-11).
        let link = share_link_body(1, false, "", "");
        assert_eq!(
            link,
            json!({"request": {"createLink": true, "settings": {"allowAnonymousAccess": false, "linkKind": 2, "expiration": null, "role": 1, "restrictShareMembership": false, "updatePassword": false, "password": "", "scope": 1, "nav": ""}}})
        );
        let who = json!({"Key": "i:0#.f|membership|ost-test2@x.com", "DisplayText": "OST Test 2", "IsResolved": true});
        let send = share_object_body(std::slice::from_ref(&who), false, "OST test 105");
        assert_eq!(send["roleValue"], "role:1073741826");
        assert_eq!(send["peoplePickerInput"], format!("[{who}]"));
        // "People currently in this chat" (Teams' Share this file).
        assert_eq!(
            share_link_body(4, true, "", ""),
            json!({"request": {"createLink": true, "settings": {"linkKind": 6, "expiration": null, "role": 2, "restrictShareMembership": true, "updatePassword": false, "password": "", "scope": 2, "nav": ""}}})
        );
        let picked =
            parse_picker(&json!({"d": {"ClientPeoplePickerSearchUser": format!("[{who}]")}}));
        assert_eq!(picked, [who]);
    }

    #[test]
    fn user_photo_asks_graph_by_address() {
        assert_eq!(
            user_photo_path("ann.lee+x@contoso.com"),
            "/users/ann.lee%2Bx%40contoso.com/photos/96x96/$value"
        );
    }

    #[test]
    fn copy_link_settings_names_the_people_chosen() {
        // No password: an empty one, made at run time rather than a literal.
        let none = String::new();
        // Copy link ▸ Settings ▸ People you choose ▸ Apply, as Teams sent it
        // (testpc2, 2026-12-08): the restricted body with the people.
        let who = json!({"Key": "i:0#.f|membership|ost-test3@x.com", "DisplayText": "OST Test 3", "IsResolved": true});
        let mut want = json!({"request": {"createLink": true, "settings": {"linkKind": 6, "expiration": null, "role": 1, "restrictShareMembership": true, "updatePassword": false, "password": "", "scope": 2, "nav": ""}}});
        want["request"]["peoplePickerInput"] = json!(format!("[{who}]"));
        assert_eq!(
            link_body(2, false, "", &none, std::slice::from_ref(&who)),
            want
        );
        // No one picked, or another scope: the plain body, no people.
        assert_eq!(
            link_body(2, true, "", &none, &[]),
            share_link_body(2, true, "", &none)
        );
        assert_eq!(
            link_body(1, false, "", &none, std::slice::from_ref(&who)),
            share_link_body(1, false, "", &none)
        );
        assert_eq!(
            link_body(0, true, "", &none, &[]),
            share_link_body(0, true, "", &none)
        );
    }
}

#[cfg(test)]
#[path = "sharing_net_tests.rs"]
mod net_tests;
