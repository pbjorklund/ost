//! What a meeting asks of us before it lets us in, as Teams' pre-join
//! handles it (TASK-0625): a CAPTCHA (Teams' join shield "HIP" challenge),
//! the pre-meeting consent ("consent to join"), and who an email one-time
//! passcode identified (`otpIdentity`).
//!
//! The conversation service says so on our own participant in its answer
//! to the (preheated) join (calling-pluginless: `selfParticipant.
//! enableCaptcha`, `enforceConsentToJoin`, `preMeetingConsentInfo`; the
//! roster's `details.otpIdentity`). Teams' pre-join then stops Join now
//! until each is answered (calling-app: the pre-meeting consent dialog
//! first, then the CAPTCHA), and joins with the answers: the CAPTCHA's in
//! `conversationRequest.captchaContent`, the consent as a `consentToJoin`
//! published state. A join the service still refuses ends with one of
//! [`JoinDenial`]'s codes.

use anyhow::{Context, Result};
use serde_json::Value;

/// What the meeting asks before we may join.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JoinChecks {
    /// Solve a CAPTCHA (`selfParticipant.enableCaptcha`).
    pub captcha: bool,
    /// Accept the pre-meeting consent (`selfParticipant.
    /// enforceConsentToJoin`).
    pub consent: bool,
    /// The consent's text, when the service sent it
    /// (`selfParticipant.preMeetingConsentInfo`).
    pub consent_info: Option<ConsentInfo>,
    /// Who an email one-time passcode identified us as
    /// (`details.otpIdentity`), if one did.
    pub otp_identity: Option<String>,
}

/// The pre-meeting consent's text (Teams' preMeetingConsentInfo:
/// `{languageId, timestamp, consentContent, consentTitle, isDefault}`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsentInfo {
    pub language: String,
    pub timestamp: String,
    pub title: String,
    pub content: String,
    pub is_default: bool,
}

impl JoinChecks {
    /// Anything to answer before Join now goes ahead.
    pub fn any(&self) -> bool {
        self.captcha || self.consent
    }

    /// Take what a later update (`other`) says, as Teams merges them: a
    /// check it sets stays set, and its consent text or passcode identity
    /// replaces ours. Whether anything changed.
    pub fn merge(&mut self, other: &JoinChecks) -> bool {
        let before = self.clone();
        self.captcha |= other.captcha;
        self.consent |= other.consent;
        if other.consent_info.is_some() {
            self.consent_info.clone_from(&other.consent_info);
        }
        if other.otp_identity.is_some() {
            self.otp_identity.clone_from(&other.otp_identity);
        }
        *self != before
    }

    /// The pre-join's view of them: `{captcha, consent, consentTitle,
    /// consentContent, otpIdentity}`.
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "captcha": self.captcha,
            "consent": self.consent,
            "consentTitle": self.consent_info.as_ref().map(|i| i.title.as_str()).unwrap_or_default(),
            "consentContent": self.consent_info.as_ref().map(|i| i.content.as_str()).unwrap_or_default(),
            "otpIdentity": self.otp_identity.as_deref().unwrap_or_default(),
        })
    }

    /// The pre-join's view back (the inverse of [`Self::to_json`]).
    pub fn from_json(v: &Value) -> JoinChecks {
        let s = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let (title, content) = (s("consentTitle"), s("consentContent"));
        JoinChecks {
            captcha: v["captcha"].as_bool().unwrap_or(false),
            consent: v["consent"].as_bool().unwrap_or(false),
            consent_info: (!title.is_empty() || !content.is_empty()).then(|| ConsentInfo {
                title,
                content,
                ..ConsentInfo::default()
            }),
            otp_identity: Some(s("otpIdentity")).filter(|o| !o.is_empty()),
        }
    }
}

/// The checks a conversation answer (or update) sets on our own
/// participant. Teams merges them as they come: a later answer that
/// doesn't name one keeps it.
pub fn join_checks(answer: &Value, me: &str) -> JoinChecks {
    let mut c = JoinChecks::default();
    let selves = [
        "/selfParticipant",
        "/conversationResponse/selfParticipant",
        "/body/selfParticipant",
        "/body/conversationUpdate/selfParticipant",
    ];
    for p in selves {
        if let Some(s) = answer.pointer(p) {
            c.captcha |= s.get("enableCaptcha").and_then(Value::as_bool) == Some(true);
            c.consent |= s.get("enforceConsentToJoin").and_then(Value::as_bool) == Some(true);
            if let Some(i) = s.get("preMeetingConsentInfo").and_then(consent_info) {
                c.consent_info = Some(i);
            }
        }
    }
    // Our roster entry: the same flags (the roster carries them too) and
    // the one-time passcode's identity.
    let roster = [
        "/roster/participants",
        "/conversationResponse/roster/participants",
        "/body/participants",
        "/participants",
    ];
    for p in roster {
        if let Some(entry) = answer.pointer(p).and_then(Value::as_object).and_then(|m| {
            m.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(me))
                .map(|(_, v)| v)
        }) {
            c.captcha |= entry.get("enableCaptcha").and_then(Value::as_bool) == Some(true);
            c.consent |= entry.get("enforceConsentToJoin").and_then(Value::as_bool) == Some(true);
            if c.consent_info.is_none() {
                c.consent_info = entry.get("preMeetingConsentInfo").and_then(consent_info);
            }
            if let Some(otp) = entry
                .pointer("/details/otpIdentity")
                .and_then(|o| {
                    o.as_str()
                        .map(str::to_string)
                        .or_else(|| (!o.is_null()).then(|| o.to_string()))
                })
                .filter(|o| !o.is_empty())
            {
                c.otp_identity = Some(otp);
            }
        }
    }
    c
}

fn consent_info(v: &Value) -> Option<ConsentInfo> {
    // Teams' aH: no content, title or language, no consent text.
    let s = |k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let info = ConsentInfo {
        language: s("languageId"),
        timestamp: v
            .get("timestamp")
            .map(|t| {
                t.as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| t.to_string())
            })
            .unwrap_or_default(),
        title: s("consentTitle"),
        content: s("consentContent"),
        is_default: v.get("isDefault").and_then(Value::as_bool).unwrap_or(false),
    };
    (!info.content.is_empty() && !info.title.is_empty() && !info.language.is_empty())
        .then_some(info)
}

/// A CAPTCHA's kind (Teams' CaptchaChallengeType: a picture to read, or a
/// recording to listen to).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptchaKind {
    Visual,
    Audio,
}

impl CaptchaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CaptchaKind::Visual => "Visual",
            CaptchaKind::Audio => "Audio",
        }
    }
}

/// Teams' CAPTCHA challenge service (392648 `getChallenge`): the
/// conversation service's address with `epconv/` turned into `ep/`, then
/// `api.conv.skype.com/captcha/getChallenge`.
pub fn captcha_challenge_url(conversation_service: &str) -> String {
    let base = if conversation_service.ends_with('/') {
        conversation_service.to_string()
    } else {
        format!("{conversation_service}/")
    };
    format!(
        "{}api.conv.skype.com/captcha/getChallenge",
        base.replace("epconv/", "ep/")
    )
}

/// The challenge request's body.
pub fn captcha_challenge_body(kind: CaptchaKind) -> Value {
    serde_json::json!({ "type": "HIP", "content": { "challengeType": kind.as_str() } })
}

/// A CAPTCHA to show: its picture (or recording), and what the answer
/// must name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptchaChallenge {
    pub id: String,
    pub azure_region: String,
    pub kind: CaptchaKind,
    pub content_type: String,
    pub content: Vec<u8>,
}

impl CaptchaChallenge {
    /// The picture (or recording) as a `data:` URL for the dialog.
    pub fn data_url(&self) -> String {
        use base64::Engine as _;
        let ct = if self.content_type.is_empty() {
            "application/octet-stream"
        } else {
            self.content_type.as_str()
        };
        format!(
            "data:{ct};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(&self.content)
        )
    }
}

/// The challenge from the service's reply: the body is the picture (or
/// recording), the `challenge-id` and `azureregion` headers name it.
pub fn captcha_challenge_from(
    status: u16,
    headers: &reqwest::header::HeaderMap,
    body: Vec<u8>,
    kind: CaptchaKind,
) -> Result<CaptchaChallenge> {
    anyhow::ensure!(status == 200, "Failed to get Captcha Challenge: {status}");
    let h = |k: &str| {
        headers
            .get(k)
            .and_then(|v| v.to_str().ok())
            .unwrap_or_default()
            .to_string()
    };
    let id = h("challenge-id");
    anyhow::ensure!(!id.is_empty(), "The CAPTCHA came without its id");
    Ok(CaptchaChallenge {
        id,
        azure_region: h("azureregion"),
        kind,
        content_type: h("content-type"),
        content: body,
    })
}

/// Fetch a CAPTCHA to show (POST with our Skype token and the UI
/// language, as Teams' postServiceCaptchaChallenge).
pub async fn fetch_captcha(
    http: &reqwest::Client,
    conversation_service: &str,
    skype_token: &str,
    language: &str,
    kind: CaptchaKind,
) -> Result<CaptchaChallenge> {
    let url = captcha_challenge_url(conversation_service);
    let resp = http
        .post(&url)
        .header("X-Skypetoken", skype_token)
        .header("X-Client-UI-Language", language)
        .json(&captcha_challenge_body(kind))
        .send()
        .await
        .context("CAPTCHA challenge request")?;
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let body = resp
        .bytes()
        .await
        .context("CAPTCHA challenge body")?
        .to_vec();
    captcha_challenge_from(status, &headers, body, kind)
}

/// [`fetch_captcha`] for the signed-in account: its conversation service
/// and Skype token, the app's language.
pub async fn fetch_captcha_signed_in(
    kind: CaptchaKind,
    language: &str,
) -> Result<CaptchaChallenge> {
    let config = crate::config::Config::load()?;
    let service =
        super::consumer::conversation_service_url(&config, config.get_region_gtms().as_ref())
            .context("No conversation service URL")?;
    let token = config
        .get_skype_token()
        .filter(|t| !t.is_expired())
        .context("No Skype token")?
        .token;
    let http = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()?;
    fetch_captcha(&http, &service, &token, language, kind).await
}

/// The CAPTCHA answer Teams joins with (calling-app: `{type: "HIP",
/// content: {inputSolution, challengeId, challengeType, azureRegion}}`).
pub fn captcha_answer(challenge: &CaptchaChallenge, solution: &str) -> Value {
    serde_json::json!({
        "type": "HIP",
        "content": {
            "inputSolution": solution,
            "challengeId": challenge.id,
            "challengeType": challenge.kind.as_str(),
            "azureRegion": challenge.azure_region,
        }
    })
}

/// The answers a join carries.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct JoinAnswers {
    /// [`captcha_answer`]'s JSON.
    pub captcha: Option<Value>,
    /// The pre-meeting consent was accepted.
    pub consent: bool,
}

/// Put the answers in a join request: the CAPTCHA in
/// `conversationRequest.captchaContent`, the consent as a `consentToJoin`
/// published state (`{stateType, level: "user", content: {},
/// sequenceNumber}`), as Teams' createConversationRequest does.
pub fn apply_join_answers(payload: &mut Value, answers: &JoinAnswers, sequence: u64) {
    if let Some(c) = &answers.captcha
        && let Some(req) = payload
            .get_mut("conversationRequest")
            .and_then(Value::as_object_mut)
    {
        req.insert("captchaContent".into(), c.clone());
    }
    if answers.consent {
        let state = serde_json::json!({
            "stateType": "consentToJoin",
            "level": "user",
            "content": {},
            "sequenceNumber": sequence,
        });
        match payload
            .get_mut("publishedStates")
            .and_then(Value::as_array_mut)
        {
            Some(list) => list.push(state),
            None => {
                if let Some(o) = payload.as_object_mut() {
                    o.insert("publishedStates".into(), Value::Array(vec![state]));
                }
            }
        }
    }
}

/// Put the answers in the preheated call's Join now (updateEndpointState):
/// Teams sends the CAPTCHA as the request's `captchaContent` and the
/// consent among its `publishedStates` (calling-pluginless uG).
pub fn apply_endpoint_state_answers(payload: &mut Value, answers: &JoinAnswers, sequence: u64) {
    if let Some(c) = &answers.captcha
        && let Some(o) = payload.as_object_mut()
    {
        o.insert("captchaContent".into(), c.clone());
    }
    if answers.consent {
        let mut wrapped = serde_json::json!({ "conversationRequest": {} });
        apply_join_answers(
            &mut wrapped,
            &JoinAnswers {
                captcha: None,
                consent: true,
            },
            sequence,
        );
        if let Some(o) = payload.as_object_mut() {
            o.insert("publishedStates".into(), wrapped["publishedStates"].clone());
        }
    }
}

/// Teams' client endpoint capability for the consent's second version
/// (ClientEndpointCapabilities.supportsConsentToJoinV2), sent when ECS
/// enableSupportForConsentToJoinV2 is on.
pub const SUPPORTS_CONSENT_TO_JOIN_V2: u64 = 67_108_864;

/// Why the meeting refused a join, as Teams' call end diagnostics read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinDenial {
    /// The CAPTCHA was answered wrong (403 / 6521): Teams joins again with
    /// a new one (isCaptchaEnabledOnRetry).
    CaptchaFailed,
    /// The CAPTCHA came without an answer (400 / 6500): asked again too.
    CaptchaMissing,
    /// The pre-meeting consent wasn't given (403 / 5859).
    ConsentRequired,
    /// An email-passcode user isn't on the invite list (403 / 5861).
    EmailNotInvited,
}

/// The denial a call end's code and subcode name, if one of these.
pub fn join_denial(code: i64, sub_code: i64) -> Option<JoinDenial> {
    match (code, sub_code) {
        (403, 6521) => Some(JoinDenial::CaptchaFailed),
        (400, 6500) => Some(JoinDenial::CaptchaMissing),
        (403, 5859) => Some(JoinDenial::ConsentRequired),
        (403, 5861) => Some(JoinDenial::EmailNotInvited),
        _ => None,
    }
}

impl JoinDenial {
    /// Join again with a new CAPTCHA (Teams' retry).
    pub fn retry_with_captcha(self) -> bool {
        matches!(self, JoinDenial::CaptchaFailed | JoinDenial::CaptchaMissing)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_later_update_adds_checks_and_replaces_their_text() {
        let mut c = JoinChecks {
            captcha: true,
            ..JoinChecks::default()
        };
        // Nothing new: no change.
        assert!(!c.merge(&JoinChecks::default()));
        assert!(c.captcha);
        let later = JoinChecks {
            consent: true,
            consent_info: Some(ConsentInfo {
                title: "T".into(),
                content: "**C**".into(),
                ..ConsentInfo::default()
            }),
            ..JoinChecks::default()
        };
        assert!(c.merge(&later));
        assert!(c.captcha && c.consent);
        assert_eq!(c.consent_info.as_ref().unwrap().title, "T");
        // The pre-join's JSON round-trips what it shows.
        let back = JoinChecks::from_json(&c.to_json());
        assert_eq!((back.captcha, back.consent), (true, true));
        assert_eq!(back.consent_info.unwrap().content, "**C**");
        assert_eq!(
            JoinChecks::from_json(&serde_json::json!({})),
            JoinChecks::default()
        );
    }

    const ME: &str = "8:orgid:me";

    #[test]
    fn the_answer_says_what_the_meeting_asks() {
        let answer = serde_json::json!({
            "selfParticipant": {
                "enableCaptcha": true,
                "enforceConsentToJoin": true,
                "preMeetingConsentInfo": { "languageId": "en-US", "timestamp": 1733700000000_u64,
                    "consentTitle": "Before you join", "consentContent": "**Recording** is on.", "isDefault": true }
            }
        });
        let c = join_checks(&answer, ME);
        assert!(c.captcha && c.consent && c.any());
        let info = c.consent_info.unwrap();
        assert_eq!(
            (info.title.as_str(), info.language.as_str()),
            ("Before you join", "en-US")
        );
        assert_eq!(info.timestamp, "1733700000000");
        assert!(info.is_default);
        // Nothing asked: nothing to answer; consent text without a title
        // is no text (Teams' aH).
        assert!(!join_checks(&serde_json::json!({ "selfParticipant": {} }), ME).any());
        let partial = serde_json::json!({ "selfParticipant": { "enforceConsentToJoin": true,
            "preMeetingConsentInfo": { "languageId": "en-US", "consentContent": "x" } } });
        assert_eq!(join_checks(&partial, ME).consent_info, None);
    }

    #[test]
    fn our_roster_entry_names_the_passcode_identity() {
        let ev = serde_json::json!({ "body": { "participants": {
            "8:orgid:ME": { "details": { "otpIdentity": "ann@contoso.com" }, "enableCaptcha": true },
            "8:orgid:other": { "details": { "otpIdentity": "bob@contoso.com" } }
        } } });
        let c = join_checks(&ev, ME);
        assert_eq!(c.otp_identity.as_deref(), Some("ann@contoso.com"));
        assert!(c.captcha);
        // The join answer's own roster (conversationResponse) too.
        let join = serde_json::json!({ "conversationResponse": { "roster": { "participants": {
            "8:orgid:ME": { "enforceConsentToJoin": true,
                "preMeetingConsentInfo": { "languageId": "en-US", "consentTitle": "T", "consentContent": "x" } }
        } } } });
        let c = join_checks(&join, ME);
        assert!(c.consent);
        assert_eq!(c.consent_info.map(|i| i.content).as_deref(), Some("x"));
    }

    #[test]
    fn the_challenge_comes_from_the_conversation_services_ep_path() {
        assert_eq!(
            captcha_challenge_url("https://api.flightproxy.teams.microsoft.com/api/v2/epconv"),
            "https://api.flightproxy.teams.microsoft.com/api/v2/ep/api.conv.skype.com/captcha/getChallenge"
        );
        assert_eq!(
            captcha_challenge_body(CaptchaKind::Audio)["content"]["challengeType"],
            "Audio"
        );
        let mut h = reqwest::header::HeaderMap::new();
        h.insert("challenge-id", "c-1".parse().unwrap());
        h.insert("azureregion", "westus".parse().unwrap());
        h.insert("content-type", "image/jpeg".parse().unwrap());
        let ch = captcha_challenge_from(200, &h, vec![1, 2, 3], CaptchaKind::Visual).unwrap();
        assert_eq!(
            (ch.id.as_str(), ch.azure_region.as_str(), ch.content.len()),
            ("c-1", "westus", 3)
        );
        assert!(captcha_challenge_from(500, &h, vec![], CaptchaKind::Visual).is_err());
        assert!(
            captcha_challenge_from(
                200,
                &reqwest::header::HeaderMap::new(),
                vec![1],
                CaptchaKind::Visual
            )
            .is_err()
        );
        assert_eq!(
            captcha_answer(&ch, "x7k2"),
            serde_json::json!({ "type": "HIP", "content": { "inputSolution": "x7k2",
                "challengeId": "c-1", "challengeType": "Visual", "azureRegion": "westus" } })
        );
    }

    #[test]
    fn a_join_carries_the_answers_as_teams_does() {
        let ch = CaptchaChallenge {
            id: "c".into(),
            azure_region: "r".into(),
            kind: CaptchaKind::Visual,
            content_type: String::new(),
            content: Vec::new(),
        };
        let answers = JoinAnswers {
            captcha: Some(captcha_answer(&ch, "abc")),
            consent: true,
        };
        let mut p = serde_json::json!({ "conversationRequest": { "subject": null } });
        apply_join_answers(&mut p, &answers, 3);
        assert_eq!(
            p["conversationRequest"]["captchaContent"]["content"]["inputSolution"],
            "abc"
        );
        assert_eq!(
            p["publishedStates"],
            serde_json::json!([{ "stateType": "consentToJoin", "level": "user", "content": {}, "sequenceNumber": 3 }])
        );
        // Nothing answered: the request is as it was.
        let mut q = serde_json::json!({ "conversationRequest": {} });
        apply_join_answers(&mut q, &JoinAnswers::default(), 1);
        assert_eq!(q, serde_json::json!({ "conversationRequest": {} }));
    }

    #[test]
    fn the_preheated_join_carries_them_at_its_top() {
        let answers = JoinAnswers {
            captcha: Some(serde_json::json!({ "type": "HIP" })),
            consent: true,
        };
        let mut p = serde_json::json!({ "from": {}, "endpointState": {} });
        apply_endpoint_state_answers(&mut p, &answers, 2);
        assert_eq!(p["captchaContent"]["type"], "HIP");
        assert_eq!(p["publishedStates"][0]["stateType"], "consentToJoin");
        assert_eq!(p["publishedStates"][0]["sequenceNumber"], 2);
    }

    #[test]
    fn denials_read_as_teams_reads_them() {
        assert_eq!(join_denial(403, 6521), Some(JoinDenial::CaptchaFailed));
        assert!(JoinDenial::CaptchaFailed.retry_with_captcha());
        assert_eq!(join_denial(400, 6500), Some(JoinDenial::CaptchaMissing));
        assert_eq!(join_denial(403, 5859), Some(JoinDenial::ConsentRequired));
        assert!(!JoinDenial::ConsentRequired.retry_with_captcha());
        assert_eq!(join_denial(403, 5861), Some(JoinDenial::EmailNotInvited));
        assert_eq!(join_denial(403, 5000), None);
    }
}
