//! Your voicemails, as Teams 26304's voicemail service reads them for the
//! Calls history (precompiled-shared-worker module 90316 and its REST
//! client; TASK-0630): Outlook's REST API on your mailbox
//! (`https://outlook.office.com/api/v2.0/me/messages`).
//!
//! - **The message.** A call log's voicemail names its mail item by
//!   `voicemailInternetMessageId` (the call history service's
//!   `properties.voicemail`); Teams asks for it with
//!   `$filter=InternetMessageId eq '<id>'`, `$top=1`, `$select` of From,
//!   Body, IsRead, Id, ReceivedDateTime, InternetMessageHeaders and
//!   InternetMessageId, and three extended properties expanded: the
//!   duration (`Integer {00020328-0000-0000-c000-000000000046} Id 0x6801`,
//!   seconds), the transcription and its confidence
//!   (`X-VoiceMessageTranscription`, `X-VoiceMessageConfidenceLevel` in
//!   the `{00020386-0000-0000-c000-000000000046}` property set).
//! - **The audio.** `me/messages/<Id>/attachments`: one attachment, its
//!   `ContentBytes` (base64) and `ContentType`.

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use serde_json::Value;

use super::client::TeamsClient;

const BASE: &str = "https://outlook.office.com/api/v2.0/";
const DURATION: &str = "Integer {00020328-0000-0000-c000-000000000046} Id 0x6801";
const TRANSCRIPTION: &str =
    "String {00020386-0000-0000-c000-000000000046} Name X-VoiceMessageTranscription";
const CONFIDENCE: &str =
    "String {00020386-0000-0000-c000-000000000046} Name X-VoiceMessageConfidenceLevel";
const SELECT: &str =
    "From,Body,IsRead,Id,ReceivedDateTime,InternetMessageHeaders,InternetMessageId";

/// One voicemail as the Calls history's Details shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Voicemail {
    /// The mail item's id (for its audio).
    pub id: String,
    pub is_read: bool,
    pub received: String,
    /// Its length in seconds (0 when the mailbox doesn't say).
    pub duration_s: u64,
    /// The transcription, when the mailbox has one.
    pub transcript: String,
    /// The transcription's confidence ("high", …).
    pub confidence: String,
    pub from_name: String,
    pub from_address: String,
}

/// The voicemail query for a call log's `voicemailInternetMessageId`
/// (Teams' getVoicemailByInternetMessageIdRest).
pub fn by_internet_message_id_url(internet_message_id: &str) -> String {
    let expand = format!(
        "SingleValueExtendedProperties($filter=PropertyId eq '{DURATION}' or PropertyId eq '{CONFIDENCE}' or PropertyId eq '{TRANSCRIPTION}')"
    );
    // OData quotes a quote by doubling it.
    let filter = format!(
        "InternetMessageId eq '{}'",
        internet_message_id.replace('\'', "''")
    );
    let enc = |s: &str| -> String { url::form_urlencoded::byte_serialize(s.as_bytes()).collect() };
    format!(
        "{BASE}me/messages?$expand={}&$top=1&$select={}&$filter={}",
        enc(&expand),
        enc(SELECT),
        enc(&filter)
    )
}

/// A message of the reply as a [`Voicemail`].
pub fn parse_message(m: &Value) -> Voicemail {
    let s = |p: &str| {
        m.pointer(p)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let prop = |id: &str| -> String {
        m.get("SingleValueExtendedProperties")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|p| {
                p.get("PropertyId")
                    .and_then(Value::as_str)
                    .is_some_and(|x| x.eq_ignore_ascii_case(id))
            })
            .and_then(|p| p.get("Value").and_then(Value::as_str))
            .unwrap_or_default()
            .to_string()
    };
    Voicemail {
        id: s("/Id"),
        is_read: m.get("IsRead").and_then(Value::as_bool).unwrap_or(false),
        received: s("/ReceivedDateTime"),
        duration_s: prop(DURATION).trim().parse().unwrap_or(0),
        transcript: prop(TRANSCRIPTION),
        confidence: prop(CONFIDENCE),
        from_name: s("/From/EmailAddress/Name"),
        from_address: s("/From/EmailAddress/Address"),
    }
}

async fn token() -> Result<String> {
    crate::auth::oauth::access_token_for("https://outlook.office.com/.default").await
}

/// The voicemail a call log names, if the mailbox has it.
pub async fn by_internet_message_id(
    client: &TeamsClient,
    internet_message_id: &str,
) -> Result<Option<Voicemail>> {
    let v: Value = client
        .http()
        .get(by_internet_message_id_url(internet_message_id))
        .bearer_auth(token().await?)
        .header("Accept", "application/json;odata.metadata=none")
        .send()
        .await?
        .error_for_status()
        .context("Voicemail")?
        .json()
        .await
        .context("Voicemail reply")?;
    Ok(v.get("value")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .map(parse_message))
}

/// A voicemail's audio: its bytes and content type (Teams'
/// getVoicemailAudio: the message's one attachment).
pub async fn audio(client: &TeamsClient, message_id: &str) -> Result<(Vec<u8>, String)> {
    if message_id.is_empty() || message_id.contains(['/', '?', '#', ' ']) {
        bail!("Not a voicemail id");
    }
    let id: String = url::form_urlencoded::byte_serialize(message_id.as_bytes()).collect();
    let v: Value = client
        .http()
        .get(format!("{BASE}me/messages/{id}/attachments"))
        .bearer_auth(token().await?)
        .send()
        .await?
        .error_for_status()
        .context("Voicemail audio")?
        .json()
        .await
        .context("Voicemail audio reply")?;
    attachment_bytes(&v)
}

/// The one attachment of an attachments reply, decoded.
pub fn attachment_bytes(reply: &Value) -> Result<(Vec<u8>, String)> {
    let list = reply
        .get("value")
        .and_then(Value::as_array)
        .context("No attachments")?;
    if list.len() != 1 {
        bail!("{} attachments on a voicemail, one expected", list.len());
    }
    let a = &list[0];
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(
            a.get("ContentBytes")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        )
        .context("Voicemail audio isn't base64")?;
    let kind = a
        .get("ContentType")
        .and_then(Value::as_str)
        .unwrap_or("audio/mpeg")
        .to_string();
    Ok((bytes, kind))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_query_is_teams_by_internet_message_id() {
        let u = by_internet_message_id_url("<9VF.7O@ic3>");
        assert!(u.starts_with("https://outlook.office.com/api/v2.0/me/messages?$expand="));
        assert!(u.contains("&$top=1&"));
        let filter = u.split("&$filter=").nth(1).unwrap();
        let decoded: String = url::form_urlencoded::parse(format!("f={filter}").as_bytes())
            .next()
            .unwrap()
            .1
            .into_owned();
        assert_eq!(decoded, "InternetMessageId eq '<9VF.7O@ic3>'");
        assert!(by_internet_message_id_url("a'b").contains("a%27%27b"));
    }

    #[test]
    fn a_message_reads_back_with_its_transcript_and_length() {
        let m = json!({
            "Id": "AAMk1", "IsRead": false, "ReceivedDateTime": "2026-12-03T19:21:48Z",
            "From": {"EmailAddress": {"Name": "OST Test 1", "Address": "ost-test1@x"}},
            "SingleValueExtendedProperties": [
                {"PropertyId": "Integer {00020328-0000-0000-c000-000000000046} Id 0x6801", "Value": "45"},
                {"PropertyId": "String {00020386-0000-0000-C000-000000000046} Name X-VoiceMessageTranscription", "Value": "Hello there."},
                {"PropertyId": "String {00020386-0000-0000-c000-000000000046} Name X-VoiceMessageConfidenceLevel", "Value": "high"}
            ]
        });
        let v = parse_message(&m);
        assert_eq!(v.id, "AAMk1");
        assert_eq!(v.duration_s, 45);
        assert_eq!(v.transcript, "Hello there.");
        assert_eq!(v.confidence, "high");
        assert_eq!(v.from_name, "OST Test 1");
        assert!(!v.is_read);
    }

    #[test]
    fn the_audio_is_the_one_attachment() {
        let (b, t) = attachment_bytes(
            &json!({"value": [{"ContentBytes": "SUQz", "ContentType": "audio/mpeg"}]}),
        )
        .unwrap();
        assert_eq!(
            (b.as_slice(), t.as_str()),
            (b"ID3".as_slice(), "audio/mpeg")
        );
        assert!(attachment_bytes(&json!({"value": []})).is_err());
        assert!(attachment_bytes(&json!({"value": [{}, {}]})).is_err());
    }
}
