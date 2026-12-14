//! Create or upload's new files, as Teams' Files apps make them
//! (TASK-0638, docs/spec/file-actions.md "Create or upload"). Measured in
//! Teams 26304 on testpc1 (2026-12-09):
//! - Word, Excel, PowerPoint, OneNote and Visio: SharePoint's
//!   `CreateDocumentAndGetEditLink(fileName, folderPath,
//!   documentTemplateType, templateUrl)` on the folder's library (types 1,
//!   2, 3, 4 and 8). OneDrive sends the name typed in its dialog; a
//!   channel's library sends no name and SharePoint names it
//!   (Document.docx, Book.xlsx). The answer is the file's edit address,
//!   which Teams opens as its "open in" setting says.
//! - Text and Markdown documents: an empty file added with
//!   `Files/AddUsingPath` (a channel's library does this; OneDrive's own
//!   Create sends type 9/10 to CreateDocumentAndGetEditLink, which
//!   SharePoint refuses, so OST adds the file the library's way there too).
//! - Link: an Internet shortcut (`<name>.url`, "[InternetShortcut]" and
//!   the address) added with `Files/AddUsingPath`.
//!
//! The calls go to the folder's site with a token for its host, as the
//! share dialog's do.

use anyhow::{Context, Result, bail};
use serde_json::Value;

use super::client::TeamsClient;
use super::drive::DriveItem;

/// The document types Teams' Create or upload makes with SharePoint's
/// CreateDocumentAndGetEditLink (SharePoint's own list: "1 - Word, 2 -
/// Excel, 3 - PowerPoint, 4 - OneNote, 5 - Excel Survey, 7 - ExcelForm, 8
/// - Visio").
pub fn template_type(kind: &str) -> Option<i64> {
    Some(match kind {
        "word" => 1,
        "excel" => 2,
        "powerpoint" => 3,
        "onenote" => 4,
        "visio" => 8,
        _ => return None,
    })
}

/// The extension Create or upload's name box shows after the name (none
/// for a OneNote notebook, which is a folder).
pub fn extension(kind: &str) -> &'static str {
    match kind {
        "word" => ".docx",
        "excel" => ".xlsx",
        "powerpoint" => ".pptx",
        "visio" => ".vsdx",
        "markdown" => ".md",
        "text" => ".txt",
        "link" => ".url",
        _ => "",
    }
}

/// Where new files go: the folder's library (site and list) and the
/// folder in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Folder {
    /// The site's address, without a trailing slash.
    pub site: String,
    /// The library's list id (no braces).
    pub list: String,
    /// The folder's own unique id; empty for the library's top folder.
    pub unique_id: String,
    /// The folder's path in the library ("" at the top, "A/B" below).
    pub path: String,
}

impl Folder {
    /// SharePoint's address for the folder itself.
    fn api(&self) -> String {
        if self.unique_id.is_empty() {
            format!(
                "{}/_api/web/lists(guid'{}')/RootFolder",
                self.site, self.list
            )
        } else {
            format!("{}/_api/web/GetFolderById('{}')", self.site, self.unique_id)
        }
    }
}

/// A Graph folder item (with `parentReference`, `root` and
/// `sharepointIds`) as a [`Folder`].
pub fn folder_of(v: &Value) -> Result<Folder> {
    let s = |p: &str| v.pointer(p).and_then(Value::as_str).unwrap_or_default();
    let site = s("/sharepointIds/siteUrl")
        .trim_end_matches('/')
        .to_string();
    let list = s("/sharepointIds/listId")
        .trim_matches(|c| c == '{' || c == '}')
        .to_string();
    if !site.starts_with("https://") || list.is_empty() {
        bail!("This folder's library wasn't found");
    }
    let top = v.get("root").is_some();
    let path = if top {
        String::new()
    } else {
        // "/drives/{id}/root:/A/B" (encoded) is the folder's parent.
        let parent = s("/parentReference/path");
        let under = parent
            .split_once("root:")
            .map(|(_, p)| p)
            .unwrap_or_default();
        let under = percent_decode(under);
        [under.trim_matches('/'), s("/name")]
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("/")
    };
    Ok(Folder {
        site,
        list,
        unique_id: if top {
            String::new()
        } else {
            s("/sharepointIds/listItemUniqueId")
                .trim_matches(|c| c == '{' || c == '}')
                .to_string()
        },
        path,
    })
}

/// `%XX` escapes decoded (a Graph path's; `+` stays as it is).
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// The folder a view shows (`item_id` empty: the drive's top; both
/// empty: your OneDrive's top).
pub async fn folder(client: &TeamsClient, drive_id: &str, item_id: &str) -> Result<Folder> {
    folder_of(&super::drive::folder_json(client, drive_id, item_id).await?)
}

/// A SharePoint parameter alias's value: quoted (inner quotes doubled)
/// and encoded for the query.
fn alias(s: &str) -> String {
    url::form_urlencoded::byte_serialize(format!("'{}'", s.replace('\'', "''")).as_bytes())
        .collect()
}

/// A name Create or upload takes: not blank, none of the characters
/// OneDrive refuses, and not starting or ending with a dot or space.
pub fn bad_name(name: &str) -> bool {
    super::drive::bad_name(name) || name.trim() != name || name.starts_with('.')
}

/// A file just made: its address to open (an Office file's edit address)
/// and its name.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Created {
    pub url: String,
    pub name: String,
}

/// The `sourcedoc` id in an Office edit address.
pub fn source_doc(url: &str) -> Option<String> {
    let q = url.split_once('?')?.1;
    url::form_urlencoded::parse(q.as_bytes())
        .find(|(k, _)| k.eq_ignore_ascii_case("sourcedoc"))
        .map(|(_, v)| v.trim_matches(|c| c == '{' || c == '}').to_string())
        .filter(|v| !v.is_empty())
}

/// Make an Office file (`kind`: word, excel, powerpoint, onenote, visio)
/// in the folder. `name` is the name typed (without its extension); empty
/// lets SharePoint name it, as a channel's library does.
pub async fn create_document(f: &Folder, kind: &str, name: &str) -> Result<Created> {
    let ty = template_type(kind).context("Not a document type")?;
    let file_name = if name.is_empty() {
        String::new()
    } else {
        if bad_name(name) {
            bail!("That file name isn't allowed");
        }
        format!("{name}{}", extension(kind))
    };
    let reply = super::sharing::post(
        &format!(
            "{}/_api/web/lists(guid'{}')/CreateDocumentAndGetEditLink(fileName=@a2,folderPath=@a3,documentTemplateType=@a4,templateUrl=@a5)?@a2={}&@a3={}&@a4={ty}&@a5=%27%27",
            f.site,
            f.list,
            alias(&file_name),
            alias(&f.path)
        ),
        &serde_json::json!({}),
    )
    .await
    .map_err(sp_message)?;
    let url = reply
        .pointer("/d/CreateDocumentAndGetEditLink")
        .or_else(|| reply.get("value"))
        .and_then(Value::as_str)
        .filter(|u| u.starts_with("https://"))
        .context("The new file's address didn't come back")?
        .to_string();
    // The name SharePoint gave it (a channel's "Document.docx").
    let mut name = file_name.clone();
    if let Some(id) = source_doc(&url)
        && let Ok(v) = super::sharing::get(&format!(
            "{}/_api/web/lists(guid'{}')/GetItemByUniqueId('{id}')?$select=FileLeafRef",
            f.site, f.list
        ))
        .await
        && let Some(n) = v.pointer("/d/FileLeafRef").and_then(Value::as_str)
    {
        name = n.to_string();
    }
    if name.is_empty() {
        name = format!("Document{}", extension(kind));
    }
    Ok(Created { url, name })
}

/// Add a file with `body` to the folder (a taken name fails with
/// SharePoint's own message, as in Teams); its address.
pub async fn add_file(f: &Folder, name: &str, body: Vec<u8>) -> Result<String> {
    if bad_name(name) {
        bail!("That file name isn't allowed");
    }
    let url = format!(
        "{}/Files/AddUsingPath(DecodedUrl=@a1,overwrite=@a2)?@a1={}&@a2=false",
        f.api(),
        alias(name)
    );
    let host = crate::auth::token_hosts::ensure_sharepoint(&url)?;
    let token = crate::auth::oauth::access_token_for(&format!("{host}/.default")).await?;
    let resp = crate::auth::token_hosts::http_client()
        .post(&url)
        .bearer_auth(token)
        .header("accept", "application/json;odata=verbose")
        .header("content-type", "application/octet-stream")
        .body(body)
        .send()
        .await
        .context("SharePoint didn't answer")?;
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    if !status.is_success() {
        let msg = v
            .pointer("/error/message/value")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| format!("The file wasn't created (HTTP {})", status.as_u16()));
        bail!(msg);
    }
    let rel = v
        .pointer("/d/ServerRelativeUrl")
        .and_then(Value::as_str)
        .unwrap_or_default();
    Ok(format!("{}{rel}", origin(&f.site)))
}

/// An Internet shortcut's text, as SharePoint's Add shortcut writes it.
pub fn internet_shortcut(address: &str) -> String {
    // The address as the URL standard writes it (percent-encoded, one
    // line), so nothing in it can start another line of the file.
    let url = url::Url::parse(address.trim())
        .map(|u| u.to_string())
        .unwrap_or_else(|_| address.chars().filter(|c| !c.is_control()).collect());
    format!("[InternetShortcut]\r\nURL={url}\r\n")
}

/// Add shortcut's Name before one is typed: the address's host
/// ("example.com"), as Teams fills it in.
pub fn link_name(address: &str) -> String {
    url::Url::parse(address.trim())
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default()
}

/// An address Add shortcut takes: http or https with a host, on one line
/// (no control characters, which the URL parser would quietly drop).
pub fn good_link(address: &str) -> bool {
    let a = address.trim();
    !a.chars().any(char::is_control)
        && url::Url::parse(a)
            .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some())
}

/// Create or upload ▸ Forms survey: Microsoft Forms' new form for the
/// library (it opens in the browser, as Teams opens it).
pub fn forms_url(library_url: &str) -> String {
    let lib: String = url::form_urlencoded::byte_serialize(library_url.as_bytes()).collect();
    format!(
        "https://forms.office.com/Pages/DesignPageV2.aspx?Action=Create&host=OneDrive&docLibUrl={lib}&driveId=me"
    )
}

/// "https://host" of an address.
fn origin(url: &str) -> String {
    url.split('/').take(3).collect::<Vec<_>>().join("/")
}

/// SharePoint's own message, as Teams shows it under the name (without
/// OST's "SharePoint 409:" prefix).
fn sp_message(e: anyhow::Error) -> anyhow::Error {
    let t = e.to_string();
    match t
        .strip_prefix("SharePoint ")
        .and_then(|r| r.split_once(": "))
    {
        Some((code, msg)) if code.chars().next().is_some_and(|c| c.is_ascii_digit()) => {
            anyhow::anyhow!(msg.to_string())
        }
        _ => e,
    }
}

/// The new item as the Files apps list it, for opening (Graph, by its
/// name in the folder).
pub async fn created_item(
    client: &TeamsClient,
    drive_id: &str,
    folder_id: &str,
    name: &str,
) -> Result<DriveItem> {
    super::drive::child(client, drive_id, folder_id, name).await
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn types_and_extensions_are_teams() {
        assert_eq!(template_type("word"), Some(1));
        assert_eq!(template_type("excel"), Some(2));
        assert_eq!(template_type("powerpoint"), Some(3));
        assert_eq!(template_type("onenote"), Some(4));
        assert_eq!(template_type("visio"), Some(8));
        assert_eq!(template_type("text"), None);
        assert_eq!(extension("visio"), ".vsdx");
        assert_eq!(extension("onenote"), "");
        assert_eq!(extension("markdown"), ".md");
    }

    #[test]
    fn folders_come_from_graph_items() {
        let top = json!({"root": {}, "name": "root", "sharepointIds": {"siteUrl": "https://x-my.sharepoint.com/personal/a/", "listId": "{0E0A}"}});
        assert_eq!(
            folder_of(&top).unwrap(),
            Folder {
                site: "https://x-my.sharepoint.com/personal/a".into(),
                list: "0E0A".into(),
                unique_id: String::new(),
                path: String::new()
            }
        );
        let sub = json!({"name": "OST test channel", "parentReference": {"path": "/drives/b!x/root:"},
            "sharepointIds": {"siteUrl": "https://x.sharepoint.com/sites/T", "listId": "L", "listItemUniqueId": "{U1}"}});
        assert_eq!(folder_of(&sub).unwrap().path, "OST test channel");
        assert_eq!(folder_of(&sub).unwrap().unique_id, "U1");
        let deep = json!({"name": "C", "parentReference": {"path": "/drives/b!x/root:/A%20b/B"},
            "sharepointIds": {"siteUrl": "https://x.sharepoint.com/sites/T", "listId": "L", "listItemUniqueId": "U2"}});
        assert_eq!(folder_of(&deep).unwrap().path, "A b/B/C");
        assert!(folder_of(&json!({"name": "x"})).is_err());
    }

    #[test]
    fn names_links_and_addresses() {
        assert!(bad_name(""));
        assert!(bad_name("a/b"));
        assert!(bad_name(" a"));
        assert!(bad_name(".a"));
        assert!(!bad_name("OST files test"));
        assert_eq!(link_name("https://example.com/a?b"), "example.com");
        assert_eq!(link_name("nope"), "");
        assert!(good_link("https://example.com"));
        assert!(!good_link("javascript:alert(1)"));
        assert!(!good_link("file:///etc/passwd"));
        assert!(!good_link(
            "https://example.com/\r\nIconFile=\\\\host\\x.ico"
        ));
        assert!(!good_link("https://exa\tmple.com"));
        assert_eq!(
            internet_shortcut("https://example.com"),
            "[InternetShortcut]\r\nURL=https://example.com/\r\n"
        );
        assert_eq!(
            internet_shortcut("https://example.com/\r\nIconFile=x"),
            "[InternetShortcut]\r\nURL=https://example.com/IconFile=x\r\n"
        );
        assert_eq!(
            source_doc(
                "https://x/_layouts/15/Doc.aspx?action=editNew&sourcedoc=%7B93d28948-6963%7D&web=1"
            )
            .as_deref(),
            Some("93d28948-6963")
        );
        assert_eq!(source_doc("https://x/a"), None);
        assert_eq!(alias("Bob's"), "%27Bob%27%27s%27");
        assert!(
            forms_url("https://x-my.sharepoint.com/personal/a/Documents").contains(
                "docLibUrl=https%3A%2F%2Fx-my.sharepoint.com%2Fpersonal%2Fa%2FDocuments&driveId=me"
            )
        );
    }
}

#[cfg(test)]
#[path = "create_files_net_tests.rs"]
mod net_tests;
