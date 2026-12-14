//! Files from this device sent in a channel, as Teams desktop sends them
//! (captured on winpc 2026-12-01, TASK-0421: "OST TEST 421" post and reply
//! in OST Test Team > OST test channel 2; Teams' services-file-upload
//! bundle). The file goes to the channel's folder in its team's (or
//! private channel's) SharePoint library, not to the sender's OneDrive:
//!
//! - the folder is the channel thread's `channelDocsFolderRelativeUrl`
//!   ("/sites/OSTTestTeam/Shared Documents/OST test channel 2") on the site
//!   it names;
//! - `POST {site}/_api/web/GetFolderByServerRelativeUrl(@v)/Files/addStub(@fn)`
//!   makes the file (a taken name answers 400 "already exists" and Teams
//!   tries "{name} 1.{ext}", "{name} 2.{ext}"…; a missing folder is made
//!   with `folders/AddUsingPath` and the stub tried again);
//! - `GetFileById('{id}')/StartUpload(uploadId=guid'{new}')` carries the
//!   first chunk, `ContinueUpload(…,fileOffset=n)` the others, and
//!   `FinishUpload(…,fileOffset=size)` (no body) closes it;
//! - the message's `properties.files` record names the file by its
//!   SharePoint address, with no sharing link: the channel's members can
//!   open it through the team (Teams invites no one).

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use super::client::TeamsClient;

/// How many numbered names Teams tries for a taken one
/// (FILE_NAME_CONFLICT_MAX_RETRIES).
const NAME_TRIES: u32 = 50;
/// The bytes sent per StartUpload / ContinueUpload call.
const CHUNK: usize = 16 * 320 * 1024;

/// The channel a conversation id names (`19:…@thread.tacv2`, or an older
/// team's `@thread.skype`), without a post's `;messageid=`.
pub fn channel_of(conversation: &str) -> Option<&str> {
    let c = conversation.split(';').next()?;
    (c.starts_with("19:")
        && (c.ends_with("@thread.tacv2") || c.ends_with("@thread.skype"))
        && !c.starts_with("19:meeting_"))
    .then_some(c)
}

/// SharePoint's encoding of a quoted parameter value (Teams' `p`:
/// `encodeURIComponent` of the text with `'` doubled).
fn quoted(s: &str) -> String {
    super::tabs::encode_uri_component(&s.replace('\'', "''"))
}

/// The name Teams tries after `n` taken ones: "{stem} {n}.{ext}".
pub fn numbered_name(name: &str, n: u32) -> String {
    if n == 0 {
        return name.to_string();
    }
    match name.rfind('.').filter(|&i| i > 0) {
        Some(i) => format!("{} {n}{}", &name[..i], &name[i..]),
        None => format!("{name} {n}"),
    }
}

/// Where a channel's files go: its site and the folder's server-relative
/// address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub site_url: String,
    pub folder: String,
}

impl Target {
    fn add_stub(&self, name: &str) -> String {
        format!(
            "{}/_api/web/GetFolderByServerRelativeUrl(@v)/Files/addStub(@fn)?@v='{}'&@fn='{}'",
            self.site_url,
            quoted(&self.folder),
            quoted(name)
        )
    }

    fn add_folder(&self) -> String {
        format!(
            "{}/_api/web/folders/AddUsingPath(DecodedUrl=@a1,overwrite=@a2)?@a1='{}'&@a2=false",
            self.site_url,
            quoted(&self.folder)
        )
    }

    /// StartUpload / ContinueUpload / FinishUpload (`offset` for the last
    /// two) of upload `upload` into file `id`.
    fn step(&self, id: &str, name: &str, op: &str, upload: &str, offset: Option<usize>) -> String {
        let at = offset
            .map(|o| format!(",fileOffset={o}"))
            .unwrap_or_default();
        format!(
            "{}/_api/web/GetFileById('{id}')/{op}(uploadId=guid'{upload}'{at})?@folder='{}'&@file='{}'",
            self.site_url,
            quoted(&self.folder),
            quoted(name)
        )
    }

    fn file(&self, id: &str) -> String {
        format!("{}/_api/web/GetFileById('{id}')", self.site_url)
    }
}

/// The channel's folder, from its thread (`channelDocsFolderRelativeUrl`)
/// and the tenant's SharePoint host.
pub async fn target(client: &TeamsClient, channel_id: &str) -> Result<Target> {
    let props = super::tab_add::thread_properties(client, channel_id).await?;
    let folder = props
        .get("channelDocsFolderRelativeUrl")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string();
    if !folder.starts_with('/') {
        bail!("The channel has no files folder yet");
    }
    let site_path =
        super::loop_page::site_path_of(&folder).context("The channel's files folder")?;
    let host = super::app_host::sharepoint_host(client).await;
    if !host.ends_with(".sharepoint.com") {
        bail!("The tenant's SharePoint is unknown");
    }
    Ok(Target {
        site_url: format!("https://{host}{site_path}"),
        folder,
    })
}

/// A SharePoint error's code and text (`odata.error`, or the verbose
/// `error`).
fn error_of(v: &Value) -> (String, String) {
    let e = v.get("odata.error").or_else(|| v.get("error"));
    let s = |p: &str| {
        e.and_then(|e| e.pointer(p))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    (s("/code"), s("/message/value"))
}

/// A stub refused because the name is taken (SPException
/// -2130575257, "A file with the name … already exists").
fn name_taken(status: u16, v: &Value) -> bool {
    let (code, text) = error_of(v);
    status == 400 && (code.starts_with("-2130575257") || text.contains("already exists"))
}

/// A stub refused because the folder isn't there.
fn folder_missing(status: u16, v: &Value) -> bool {
    let (code, _) = error_of(v);
    status == 404
        || code.contains("DirectoryNotFoundException")
        || code.contains("FileNotFoundException")
}

/// One upload's connection to the site: one HTTP client for all its calls,
/// each taking the site's token from the token cache (TASK-0470: each
/// 5 MiB chunk minted a token and built a client of its own).
struct Session {
    http: reqwest::Client,
    /// The site's token scope: each call takes its token from the token
    /// cache, which renews it before it runs out (a slow 250 MB upload can
    /// outlast one token).
    scope: String,
}

impl Session {
    async fn open(target: &Target) -> Result<Self> {
        // Only a SharePoint site gets its token (#193).
        let host = crate::auth::token_hosts::ensure_sharepoint(&target.site_url)?;
        Ok(Self {
            http: crate::auth::token_hosts::transfer_client(),
            scope: format!("{host}/.default"),
        })
    }

    /// One call of the upload: POST (or DELETE), answering the status and
    /// the JSON reply.
    async fn call(
        &self,
        method: reqwest::Method,
        url: &str,
        body: Vec<u8>,
        extra: &[(&str, &str)],
    ) -> Result<(u16, Value)> {
        crate::auth::token_hosts::ensure_sharepoint(url)?;
        let token = crate::auth::oauth::access_token_for(&self.scope).await?;
        let mut req = self
            .http
            .request(method, url)
            .bearer_auth(token)
            .header("accept", "application/json")
            .header("scenario", "ShareUploadFile")
            .header("scenariotype", "AUO");
        if !body.is_empty() {
            req = req.header("content-type", "application/octet-stream");
        }
        for (k, v) in extra {
            req = req.header(*k, *v);
        }
        let resp = req.body(body).send().await.context("SharePoint upload")?;
        let status = resp.status().as_u16();
        let v = resp.json::<Value>().await.unwrap_or_default();
        Ok((status, v))
    }
}

fn ok_or_bail(status: u16, v: Value, what: &str) -> Result<Value> {
    if (200..300).contains(&status) {
        return Ok(v);
    }
    let (_, text) = error_of(&v);
    bail!(
        "{what}: SharePoint {status}{}",
        if text.is_empty() {
            String::new()
        } else {
            format!(": {text}")
        }
    )
}

/// The file SharePoint made, as its replies name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uploaded {
    pub unique_id: String,
    pub name: String,
    pub server_relative_url: String,
}

fn uploaded(v: &Value) -> Option<Uploaded> {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default();
    let id = s("UniqueId")
        .trim_matches(|c| c == '{' || c == '}')
        .to_ascii_lowercase();
    let ok = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-');
    (ok && s("ServerRelativeUrl").starts_with('/')).then(|| Uploaded {
        unique_id: id,
        name: s("Name").to_string(),
        server_relative_url: s("ServerRelativeUrl").to_string(),
    })
}

/// Make the file's stub, under a free name ("{name} 1.{ext}"… when it is
/// taken), making the folder first when it isn't there.
async fn stub(session: &Session, target: &Target, name: &str) -> Result<Uploaded> {
    let mut made_folder = false;
    let mut n = 0;
    loop {
        let try_name = numbered_name(name, n);
        let (status, v) = session
            .call(
                reqwest::Method::POST,
                &target.add_stub(&try_name),
                Vec::new(),
                &[("prefer", "manualRedirect")],
            )
            .await?;
        if name_taken(status, &v) && n < NAME_TRIES {
            n += 1;
            continue;
        }
        if folder_missing(status, &v) && !made_folder {
            made_folder = true;
            let (s, r) = session
                .call(reqwest::Method::POST, &target.add_folder(), Vec::new(), &[])
                .await?;
            ok_or_bail(s, r, "Making the channel's folder")?;
            continue;
        }
        let v = ok_or_bail(status, v, "Making the file")?;
        return uploaded(&v).context("SharePoint didn't name the new file");
    }
}

/// Send the bytes into the stub and close it.
async fn fill(
    session: &Session,
    target: &Target,
    file: &Uploaded,
    bytes: &[u8],
) -> Result<Uploaded> {
    let upload = uuid::Uuid::new_v4().to_string();
    let id = &file.unique_id;
    let total = bytes.len();
    let first = &bytes[..CHUNK.min(total)];
    let (s, v) = session
        .call(
            reqwest::Method::POST,
            &target.step(id, &file.name, "StartUpload", &upload, None),
            first.to_vec(),
            &[],
        )
        .await?;
    ok_or_bail(s, v, "Uploading")?;
    let mut offset = first.len();
    while offset < total {
        let end = (offset + CHUNK).min(total);
        let (s, v) = session
            .call(
                reqwest::Method::POST,
                &target.step(id, &file.name, "ContinueUpload", &upload, Some(offset)),
                bytes[offset..end].to_vec(),
                &[],
            )
            .await?;
        ok_or_bail(s, v, "Uploading")?;
        offset = end;
    }
    let (s, v) = session
        .call(
            reqwest::Method::POST,
            &target.step(id, &file.name, "FinishUpload", &upload, Some(total)),
            Vec::new(),
            &[],
        )
        .await?;
    let v = ok_or_bail(s, v, "Finishing the upload")?;
    Ok(uploaded(&v).unwrap_or_else(|| file.clone()))
}

/// Upload `bytes` as `name` into the channel's folder.
pub async fn upload(target: &Target, name: &str, bytes: &[u8]) -> Result<Uploaded> {
    let started = std::time::Instant::now();
    let session = Session::open(target).await?;
    let file = stub(&session, target, name).await?;
    match fill(&session, target, &file, bytes).await {
        Ok(f) => {
            super::drive_speed::timing("channel_upload", started, bytes.len().div_ceil(CHUNK));
            Ok(f)
        }
        Err(e) => {
            // As Teams' cancel: the half-made file goes.
            let _ = session
                .call(
                    reqwest::Method::DELETE,
                    &target.file(&file.unique_id),
                    Vec::new(),
                    &[("if-match", "*")],
                )
                .await;
            Err(e)
        }
    }
}

/// The `properties.files` entry Teams posts for a file it uploaded to a
/// channel's folder.
pub fn record(host: &str, site_url: &str, file: &Uploaded) -> Value {
    let url = format!("https://{host}{}", file.server_relative_url);
    let ext = std::path::Path::new(&file.name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    json!({
        "itemid": file.unique_id,
        "fileName": file.name,
        "fileType": ext,
        "fileInfo": {
            "itemId": null,
            "fileUrl": url,
            "siteUrl": site_url,
            "serverRelativeUrl": "",
            "shareUrl": null,
            "shareId": null
        },
        "fileChicletState": { "serviceName": "teams", "state": "active" },
        "@type": "http://schema.skype.com/File",
        "version": 2,
        "id": file.unique_id,
        "baseUrl": site_url,
        "objectUrl": url,
        "openUrl": null,
        "type": ext,
        "title": file.name,
        "state": "active",
        "altText": null,
        "chicletBreadcrumbs": null,
        "providerData": "",
        "botFileProperties": {},
        "isUploadError": null,
        "progressComplete": null,
        "permissionScope": null,
        "filePreview": { "previewUrl": "", "previewHeight": 0, "previewWidth": 0 },
        "sharepointIds": null,
        "publication": null,
        "site": null
    })
}

/// Upload a file from this device to a channel's folder and answer the
/// message's `properties.files` entry for it.
pub async fn upload_for_channel(
    client: &TeamsClient,
    channel_id: &str,
    name: &str,
    bytes: &[u8],
) -> Result<Value> {
    let target = target(client, channel_id).await?;
    let file = upload(&target, name, bytes).await?;
    let host = target
        .site_url
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or_default()
        .to_string();
    Ok(record(&host, &target.site_url, &file))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn t() -> Target {
        Target {
            site_url: "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam".into(),
            folder: "/sites/OSTTestTeam/Shared Documents/OST test channel 2".into(),
        }
    }

    #[test]
    fn requests_are_teams() {
        // Teams' own requests for OST TEST 421 (winpc, 2026-12-01).
        assert_eq!(
            t().add_stub("OST-TEST-421-teams-post.txt"),
            "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/_api/web/GetFolderByServerRelativeUrl(@v)/Files/addStub(@fn)?@v=%27%2Fsites%2FOSTTestTeam%2FShared%20Documents%2FOST%20test%20channel%202%27&@fn=%27OST-TEST-421-teams-post.txt%27"
                .replace("%27", "'")
        );
        assert_eq!(
            t().step(
                "f1103e25-6bd9-4e37-a3c2-f805f0161e94",
                "OST-TEST-421-teams-post.txt",
                "FinishUpload",
                "a0fbfd55-f872-4a14-bd60-6d8dee410809",
                Some(63)
            ),
            "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/_api/web/GetFileById('f1103e25-6bd9-4e37-a3c2-f805f0161e94')/FinishUpload(uploadId=guid'a0fbfd55-f872-4a14-bd60-6d8dee410809',fileOffset=63)?@folder='%2Fsites%2FOSTTestTeam%2FShared%20Documents%2FOST%20test%20channel%202'&@file='OST-TEST-421-teams-post.txt'"
        );
        assert!(
            t().step("a", "b", "StartUpload", "c", None)
                .contains("/StartUpload(uploadId=guid'c')?")
        );
        assert_eq!(
            t().add_folder(),
            "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/_api/web/folders/AddUsingPath(DecodedUrl=@a1,overwrite=@a2)?@a1='%2Fsites%2FOSTTestTeam%2FShared%20Documents%2FOST%20test%20channel%202'&@a2=false"
        );
        // A quote in a name is doubled, then encoded as Teams does.
        assert!(t().add_stub("it's.txt").ends_with("@fn='it''s.txt'"));
        assert!(
            t().add_stub("a&b #1.txt")
                .ends_with("@fn='a%26b%20%231.txt'")
        );
    }

    #[test]
    fn taken_names_are_numbered() {
        assert_eq!(
            numbered_name("OST-TEST-421-teams-post.txt", 0),
            "OST-TEST-421-teams-post.txt"
        );
        assert_eq!(
            numbered_name("OST-TEST-421-teams-post.txt", 1),
            "OST-TEST-421-teams-post 1.txt"
        );
        assert_eq!(numbered_name("a.tar.gz", 2), "a.tar 2.gz");
        assert_eq!(numbered_name("README", 3), "README 3");
        assert_eq!(numbered_name(".env", 1), ".env 1");
    }

    #[test]
    fn errors_are_read() {
        let taken = json!({"odata.error":{"code":"-2130575257, Microsoft.SharePoint.SPException","message":{"lang":"en-US","value":"A file with the name Shared Documents/OST test channel 2/OST-TEST-421-teams-post.txt already exists."}}});
        assert!(name_taken(400, &taken));
        assert!(!name_taken(500, &taken));
        assert!(!folder_missing(400, &taken));
        let gone = json!({"odata.error":{"code":"-2147024894, System.IO.FileNotFoundException","message":{"value":"File Not Found."}}});
        assert!(folder_missing(500, &gone));
        assert!(folder_missing(404, &json!({})));
        assert!(!name_taken(400, &gone));
    }

    #[test]
    fn channels_are_told_apart() {
        assert_eq!(
            channel_of("19:e1974817d2fe48858ad1cb8f9df219bb@thread.tacv2;messageid=1796141208248"),
            Some("19:e1974817d2fe48858ad1cb8f9df219bb@thread.tacv2")
        );
        assert_eq!(
            channel_of("19:abc@thread.skype"),
            Some("19:abc@thread.skype")
        );
        assert_eq!(channel_of("19:abc@thread.v2"), None);
        assert_eq!(channel_of("19:meeting_abc@thread.v2"), None);
        assert_eq!(channel_of("19:a_b@unq.gbl.spaces"), None);
        assert_eq!(channel_of("48:notes"), None);
    }

    #[test]
    fn the_record_is_teams() {
        // The record Teams posted with OST TEST 421 (its reply's file).
        let file = uploaded(&json!({
            "Name": "OST-TEST-421-teams-reply.txt",
            "ServerRelativeUrl": "/sites/OSTTestTeam/Shared Documents/OST test channel 2/OST-TEST-421-teams-reply.txt",
            "UniqueId": "36491915-1657-4DFD-A287-93966547014C"
        }))
        .unwrap();
        let teams: Value = serde_json::from_str(r#"{"itemid":"36491915-1657-4dfd-a287-93966547014c","fileName":"OST-TEST-421-teams-reply.txt","fileType":"txt","fileInfo":{"itemId":null,"fileUrl":"https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/Shared Documents/OST test channel 2/OST-TEST-421-teams-reply.txt","siteUrl":"https://scnetsolutions.sharepoint.com/sites/OSTTestTeam","serverRelativeUrl":"","shareUrl":null,"shareId":null},"fileChicletState":{"serviceName":"teams","state":"active"},"@type":"http://schema.skype.com/File","version":2,"id":"36491915-1657-4dfd-a287-93966547014c","baseUrl":"https://scnetsolutions.sharepoint.com/sites/OSTTestTeam","objectUrl":"https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/Shared Documents/OST test channel 2/OST-TEST-421-teams-reply.txt","openUrl":null,"type":"txt","title":"OST-TEST-421-teams-reply.txt","state":"active","altText":null,"chicletBreadcrumbs":null,"providerData":"","botFileProperties":{},"isUploadError":null,"progressComplete":null,"permissionScope":null,"filePreview":{"previewUrl":"","previewHeight":0,"previewWidth":0},"sharepointIds":null,"publication":null,"site":null}"#).unwrap();
        assert_eq!(
            record(
                "scnetsolutions.sharepoint.com",
                "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam",
                &file
            ),
            teams
        );
        // OST reads it back as the card's file.
        let got = super::super::files::parse_files(&json!([teams]));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "OST-TEST-421-teams-reply.txt");
        // (Its address as a browser takes it.)
        assert_eq!(
            got[0].object_url,
            "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/Shared%20Documents/OST%20test%20channel%202/OST-TEST-421-teams-reply.txt"
        );
        // A `#` (or `%`) in the name stays part of it; an encoded address
        // is kept.
        assert_eq!(
            super::super::files::web_address(
                "https://h/sites/T/Shared Documents/C/notes#1 100%.txt"
            ),
            "https://h/sites/T/Shared%20Documents/C/notes%231%20100%25.txt"
        );
        assert_eq!(
            super::super::files::web_address("https://h/personal/a/Documents/x%20y.txt"),
            "https://h/personal/a/Documents/x%20y.txt"
        );
        assert_eq!(
            got[0].site_url,
            "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam"
        );
        assert!(uploaded(&json!({"UniqueId": "x/../y", "ServerRelativeUrl": "/a"})).is_none());
        // Its preview: the share token Teams asks for (winpc capture).
        assert_eq!(
            super::super::files::thumbnail_path(
                "https://scnetsolutions.sharepoint.com/sites/OSTTestTeam/Shared Documents/OST test channel 2/OST-TEST-421-teams-post.txt"
            ),
            "/shares/u!aHR0cHM6Ly9zY25ldHNvbHV0aW9ucy5zaGFyZXBvaW50LmNvbS9zaXRlcy9PU1RUZXN0VGVhbS9TaGFyZWQlMjBEb2N1bWVudHMvT1NUJTIwdGVzdCUyMGNoYW5uZWwlMjAyL09TVC1URVNULTQyMS10ZWFtcy1wb3N0LnR4dA/driveItem/thumbnails/0/c960x540/content"
        );
    }

    #[tokio::test]
    async fn an_upload_session_is_only_for_https_sites() {
        // (Refused before any token is minted.)
        let t = Target {
            site_url: "http://example.sharepoint.com/sites/x".into(),
            folder: "/sites/x/Shared Documents".into(),
        };
        assert!(Session::open(&t).await.is_err());
    }
}

#[cfg(test)]
#[path = "channel_upload_net_tests.rs"]
mod net_tests;
