//! Teams' recording notice and its explicit recording consent
//! (ExplicitRecordingConsentMixin and the composed recording alerts of
//! Teams' current web build, as served to Teams desktop 26304/26334;
//! measured on testpc1/testpc2 2026-12-03, TASK-0513):
//!
//! - The meeting says whether it needs your agreement in
//!   `meetingDetails.recordingConsentDetails`: `explicitRecordingConsentEnabled`
//!   (the organizer's meeting policy ExplicitRecordingConsent, "Require
//!   participant agreement for recording, transcription, and Copilot") and
//!   `consentActivelyRequired` (true while a recording or transcript runs).
//! - Your agreement is a published state about yourself (`publishState`,
//!   level "user", content `{}`): "consentToRecording" for Yes,
//!   "denyConsentToRecording" for No. You have agreed when your
//!   participant carries a consentToRecording state (isSelfConsented).
//! - While consent is actively required and you haven't agreed, Teams stops
//!   your camera and sharing and mutes you (the meeting server-mutes you
//!   too); unmuting, the camera or sharing first asks "Do you agree to the
//!   use of your audio and video?" (Yes / No). Yes publishes your
//!   agreement, waits for the meeting to lift its mute, then does what you
//!   asked; No publishes the refusal and leaves you view-only. Whoever
//!   starts the recording is asked "First we'll need everyone to agree"
//!   and is consented by the service.
//! - The recording notice (a dismissable warning with the record glyph)
//!   joins Teams' parts (the composed text helper): who started it, the AI
//!   sentence when the meeting has intelligent recap
//!   (`meetingCapability.isRecapEnabled`), your agreement (implied, asked
//!   for, given; or for the starter what everyone is told) and the privacy
//!   policy link. Its title adds "and AI" with recap on.

use serde_json::Value;

use super::roster::Processing;

/// Your agreement's published state type.
pub const CONSENT_STATE: &str = "consentToRecording";
/// Your refusal's published state type.
pub const DENY_STATE: &str = "denyConsentToRecording";
/// The meeting license Teams' AI archive text needs (ECS copilotLicenseName).
const COPILOT_LICENSE: &str = "M365CopilotTeams";
/// The recording privacy link when the tenant has no privacy statement
/// (Teams' default, 18250 `P1`).
pub const DEFAULT_PRIVACY_URL: &str = "https://aka.ms/teamsprivacy";

/// What the meeting says of recording consent and its AI.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Details {
    /// The meeting asks participants to agree (explicitRecordingConsentEnabled).
    pub enabled: bool,
    /// A recording or transcript runs, so agreement is needed now
    /// (consentActivelyRequired).
    pub actively_required: bool,
    /// Intelligent recap is on (`meetingCapability.isRecapEnabled` not
    /// false): the notice says AI uses the meeting's data.
    pub recap: bool,
    /// AI keeps the meeting (`allowMeetingKnowledgeGeneration` with the
    /// Copilot meeting license): "…and will create meeting memory".
    pub ai_archive: bool,
}

impl Details {
    /// Teams' consentRequiredAndNotGiven.
    pub fn required(self, consent: Consent) -> bool {
        self.enabled && self.actively_required && consent != Consent::Agreed
    }
}

/// Where you stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Consent {
    /// Not asked yet, or not answered.
    #[default]
    None,
    Agreed,
    Declined,
}

fn as_bool(v: Option<&Value>) -> Option<bool> {
    match v {
        Some(Value::Bool(b)) => Some(*b),
        Some(Value::String(s)) => Some(s.eq_ignore_ascii_case("true")),
        _ => None,
    }
}

fn meeting_details(json: &Value) -> Option<&Value> {
    const AT: [&str; 7] = [
        "/meetingDetails",
        "/conversationResponse/meetingDetails",
        "/conversation/meetingDetails",
        "/conversationUpdate/meetingDetails",
        "/body/meetingDetails",
        "/body/conversationUpdate/meetingDetails",
        "/body/conversation/meetingDetails",
    ];
    AT.iter().find_map(|p| json.pointer(p))
}

/// Note what a join response or conversation update says (its
/// recordingConsentDetails and meetingCapability); false when it says
/// nothing of either.
pub fn apply(d: &mut Details, json: &Value) -> bool {
    let Some(md) = meeting_details(json) else {
        return false;
    };
    let mut seen = false;
    if let Some(c) = md.get("recordingConsentDetails").filter(|c| c.is_object()) {
        d.enabled = as_bool(c.get("explicitRecordingConsentEnabled")).unwrap_or(false);
        d.actively_required = as_bool(c.get("consentActivelyRequired")).unwrap_or(false);
        seen = true;
    }
    if let Some(cap) = md.get("meetingCapability").filter(|c| c.is_object()) {
        d.recap = as_bool(cap.get("isRecapEnabled")) != Some(false);
        d.ai_archive = as_bool(cap.get("allowMeetingKnowledgeGeneration")) == Some(true)
            && cap
                .get("meetingLicenses")
                .and_then(|l| l.as_array())
                .is_some_and(|l| l.iter().any(|x| x.as_str() == Some(COPILOT_LICENSE)));
        seen = true;
    }
    seen
}

/// The details a join response or update carries on their own.
pub fn details(json: &Value) -> Option<Details> {
    let mut d = Details::default();
    apply(&mut d, json).then_some(d)
}

fn consent_of_states(states: &Value) -> Option<Consent> {
    let states = states.as_array()?;
    let has = |t: &str| {
        states
            .iter()
            .any(|s| s.get("stateType").and_then(|x| x.as_str()) == Some(t))
    };
    if has(CONSENT_STATE) {
        Some(Consent::Agreed)
    } else if has(DENY_STATE) {
        Some(Consent::Declined)
    } else {
        Some(Consent::None)
    }
}

/// Your agreement as a roster update (or a join response's roster) shows
/// it: your participant's published states. `None` when it doesn't name
/// you with your states.
pub fn own_consent(json: &Value, me: &str) -> Option<Consent> {
    let participants = json
        .pointer("/body/participants")
        .or_else(|| json.pointer("/roster/participants"))
        .or_else(|| json.pointer("/conversationResponse/roster/participants"))?
        .as_object()?;
    let p = participants
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(me))
        .map(|(_, p)| p)?;
    consent_of_states(p.get("publishedStates")?)
}

/// The publishState body for Yes (`agree`) or No.
pub fn publish_body(from: &Value, agree: bool, seq: u64) -> Value {
    serde_json::json!({
        "from": from,
        "publishedState": {
            "content": {},
            "level": "user",
            "stateType": if agree { CONSENT_STATE } else { DENY_STATE },
            "sequenceNumber": seq,
        },
    })
}

/// The recording notice: its title and its text (HTML, ending in the
/// privacy policy link).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Notice {
    pub title: String,
    pub text: String,
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The notice for what the recorder does (`None` while nothing runs):
/// `me` is your MRI, `name` an MRI to a display name ("" if unknown),
/// `privacy` the privacy policy link.
pub fn notice(
    p: &Processing,
    details: Details,
    consent: Consent,
    me: &str,
    name: impl Fn(&str) -> String,
    privacy: &str,
) -> Option<Notice> {
    use crate::i18n::{fill, tr_id};
    let (rec, tr) = (p.recording.as_deref(), p.transcript.as_deref());
    if rec.is_none() && tr.is_none() {
        return None;
    }
    let mine = |id: Option<&str>| id.is_some_and(|i| i.eq_ignore_ascii_case(me));
    // Teams names the recording's starter, else the transcript's.
    let by_self = if rec.is_some() { mine(rec) } else { mine(tr) };
    let title = match (rec.is_some(), tr.is_some()) {
        (true, true) if details.recap => {
            tr_id("Recording, transcription, and AI", "calling:kdabc70w5")
        }
        (true, false) if details.recap => tr_id("Recording and AI", "calling:km795ahq"),
        (false, _) if details.recap => tr_id("Transcription and AI", "calling:k3q9w28lj"),
        (true, true) if by_self => tr_id("Recording and transcription", "calling:k20cabjwc"),
        (true, true) => tr_id("Recording and transcription", "calling:k77tbtbl8"),
        (true, false) if by_self => tr_id("Recording has started", "calling:k1ouri2fc"),
        (true, false) => tr_id("Recording has started.", "calling:ksr0zfl1"),
        (false, _) if by_self => tr_id("Transcription has started", "calling:k6owb15yq"),
        (false, _) => tr_id("Transcription has started", "calling:ktx4uogy"),
    };
    // Who started it (Teams' getInitiatorText; you are "You").
    let you = tr_id("You", "calling:k5yshbohq");
    let who = |id: Option<&str>| match id {
        Some(i) if i.eq_ignore_ascii_case(me) => you.clone(),
        Some(i) => name(i),
        None => String::new(),
    };
    let (rec_name, tr_name) = if by_self {
        (you.clone(), you.clone())
    } else {
        (who(rec), who(tr))
    };
    let started_by = |n: &str| fill(&tr_id("Started by %1.", "calling:khkhym28"), &[&escape(n)]);
    let initiator = match (rec.is_some(), tr.is_some()) {
        (true, true) if rec_name.is_empty() || tr_name.is_empty() => String::new(),
        (true, true) if rec_name == tr_name => started_by(&rec_name),
        (true, true) => fill(
            &tr_id(
                "%1 started recording. %2 started transcription.",
                "calling:k70nqusd9",
            ),
            &[&escape(&rec_name), &escape(&tr_name)],
        ),
        (true, false) if !rec_name.is_empty() => started_by(&rec_name),
        (false, true) if !tr_name.is_empty() => started_by(&tr_name),
        _ => String::new(),
    };
    // Teams' AI sentence (intelligent recap, or the archive of a
    // transcribed meeting).
    let ai = if details.recap {
        if details.ai_archive {
            tr_id(
                "AI uses meeting data to generate content and will create meeting memory.",
                "calling:k59i43jis",
            )
        } else {
            tr_id(
                "AI uses meeting data to generate content.",
                "calling:kdzubbgcr",
            )
        }
    } else if details.ai_archive && tr.is_some() {
        tr_id(
            "AI uses meeting data to generate content and will create an archive of the meeting.",
            "calling:k32q13qbv",
        )
    } else {
        String::new()
    };
    let agreement = match (details.enabled, by_self, consent == Consent::Agreed) {
        (false, true, _) => tr_id(
            "Let everyone know they're being included.",
            "calling:kde5z3fd2",
        ),
        (false, false, _) => tr_id(
            "By attending this meeting, you agree to being included.",
            "calling:k98mteyaq",
        ),
        (true, true, _) => tr_id(
            "We've asked everyone if they'll agree to be included.",
            "calling:k6yy1xzpn",
        ),
        (true, false, true) => tr_id("You've agreed to be included.", "calling:kbifzo7sn"),
        (true, false, false) => tr_id(
            "You must agree to be included. To continue, unmute, turn on your camera, or share your screen.",
            "calling:k5j9vepib",
        ),
    };
    let link = fill(
        &tr_id(
            "<a href=\"%1\" target=\"_blank\">Privacy policy</a>.",
            "calling:kc15fw72t",
        ),
        &[&escape(privacy)],
    );
    let text = [initiator, ai, agreement, link]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Some(Notice { title, text })
}

/// What the recorder runs, as a key that changes when a recording or
/// transcript starts (the notice shows again then, as Teams' alert does).
pub fn started_key(p: &Processing) -> String {
    match (p.recording.is_some(), p.transcript.is_some()) {
        (false, false) => String::new(),
        (r, t) => format!("{}{}", if r { "r" } else { "" }, if t { "t" } else { "" }),
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const ME: &str = "8:orgid:me";
    const ANN: &str = "8:orgid:ann";
    const PRIV: &str = "https://privacy.example/";
    const LINK: &str = "<a href=\"https://privacy.example/\" target=\"_blank\">Privacy policy</a>.";

    fn name(id: &str) -> String {
        match id {
            ANN => "Ann".into(),
            "8:orgid:bob" => "Bob <B>".into(),
            _ => String::new(),
        }
    }

    fn proc(rec: Option<&str>, tr: Option<&str>) -> Processing {
        Processing {
            recording: rec.map(str::to_string),
            transcript: tr.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn reads_the_meetings_consent_details() {
        // As the test tenant's meeting reported it (2026-12-03).
        let v = serde_json::json!({"meetingDetails": {"recordingConsentDetails": {"consentActivelyRequired": false, "explicitRecordingConsentEnabled": true}}});
        assert_eq!(
            details(&v),
            Some(Details {
                enabled: true,
                ..Default::default()
            })
        );
        let v = serde_json::json!({"body": {"meetingDetails": {"recordingConsentDetails": {"explicitRecordingConsentEnabled": "True", "consentActivelyRequired": true}}}});
        let d = details(&v).unwrap();
        assert!(d.enabled && d.actively_required);
        assert!(d.required(Consent::None) && d.required(Consent::Declined));
        assert!(!d.required(Consent::Agreed));
        assert_eq!(details(&serde_json::json!({"meetingDetails": {}})), None);
        // Policy off: nothing is ever required.
        let off = Details {
            actively_required: true,
            ..Default::default()
        };
        assert!(!off.required(Consent::None));
    }

    #[test]
    fn a_capability_update_keeps_the_consent_details() {
        let mut d = Details::default();
        let join = serde_json::json!({"meetingDetails": {"recordingConsentDetails": {"explicitRecordingConsentEnabled": true, "consentActivelyRequired": true}, "meetingCapability": {"isRecapEnabled": true}}});
        assert!(apply(&mut d, &join));
        assert!(d.enabled && d.actively_required && d.recap && !d.ai_archive);
        let cap = serde_json::json!({"body": {"meetingDetails": {"meetingCapability": {"allowMeetingKnowledgeGeneration": true, "meetingLicenses": ["M365CopilotTeams"]}}}});
        assert!(apply(&mut d, &cap));
        assert!(d.enabled && d.actively_required, "consent details kept");
        assert!(d.recap, "isRecapEnabled missing counts as on");
        assert!(d.ai_archive);
        let off =
            serde_json::json!({"meetingDetails": {"meetingCapability": {"isRecapEnabled": false}}});
        assert!(apply(&mut d, &off));
        assert!(!d.recap && !d.ai_archive);
        assert!(!apply(&mut d, &serde_json::json!({"body": {}})));
    }

    #[test]
    fn reads_your_agreement_from_the_roster() {
        let v = serde_json::json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": {
            "8:orgid:ME": {"publishedStates": [{"stateType": "raiseHands"}, {"stateType": "consentToRecording", "stateId": "1"}]},
            ANN: {"publishedStates": [{"stateType": "denyConsentToRecording"}]}
        }}});
        assert_eq!(own_consent(&v, ME), Some(Consent::Agreed));
        assert_eq!(own_consent(&v, ANN), Some(Consent::Declined));
        assert_eq!(own_consent(&v, "8:orgid:x"), None);
        let none = serde_json::json!({"roster": {"participants": {ME: {"publishedStates": []}}}});
        assert_eq!(own_consent(&none, ME), Some(Consent::None));
        let unnamed = serde_json::json!({"roster": {"participants": {ME: {"state": "active"}}}});
        assert_eq!(own_consent(&unnamed, ME), None);
    }

    #[test]
    fn publishes_yes_and_no_as_teams() {
        let from = serde_json::json!({"id": ME});
        let yes = publish_body(&from, true, 4);
        assert_eq!(yes["publishedState"]["stateType"], "consentToRecording");
        assert_eq!(yes["publishedState"]["level"], "user");
        assert_eq!(yes["publishedState"]["content"], serde_json::json!({}));
        assert_eq!(yes["publishedState"]["sequenceNumber"], 4);
        assert_eq!(yes["from"]["id"], ME);
        let no = publish_body(&from, false, 5);
        assert_eq!(no["publishedState"]["stateType"], "denyConsentToRecording");
    }

    #[test]
    fn the_notice_reads_as_teams_measured_it() {
        // Teams on testpc2 (OST Test 2), OST Test 1 recording with consent
        // on and recap on (2026-12-03).
        let on = Details {
            enabled: true,
            actively_required: true,
            recap: true,
            ai_archive: false,
        };
        let p = proc(Some(ANN), Some(ANN));
        assert_eq!(
            notice(&proc(None, None), on, Consent::None, ME, name, PRIV),
            None
        );
        let n = notice(&p, on, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording, transcription, and AI");
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. AI uses meeting data to generate content. You must agree to be included. To continue, unmute, turn on your camera, or share your screen. {LINK}"
            )
        );
        // No counts as not agreed: still asked.
        assert_eq!(
            notice(&p, on, Consent::Declined, ME, name, PRIV)
                .unwrap()
                .text,
            n.text
        );
        let n = notice(&p, on, Consent::Agreed, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. AI uses meeting data to generate content. You've agreed to be included. {LINK}"
            )
        );
        // The starter's own (Teams on testpc1).
        let mine = proc(Some(ME), Some(ME));
        let n = notice(&mine, on, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!(
                "Started by You. AI uses meeting data to generate content. We've asked everyone if they'll agree to be included. {LINK}"
            )
        );
    }

    #[test]
    fn the_notice_without_consent_or_recap() {
        let off = Details::default();
        let p = proc(Some(ANN), Some(ANN));
        let n = notice(&p, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording and transcription");
        assert_eq!(
            n.text,
            format!(
                "Started by Ann. By attending this meeting, you agree to being included. {LINK}"
            )
        );
        let mine = proc(Some(ME), Some(ME));
        let n = notice(&mine, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(
            n.text,
            format!("Started by You. Let everyone know they're being included. {LINK}")
        );
        // Different starters, names escaped.
        let two = proc(Some(ANN), Some("8:orgid:bob"));
        let n = notice(&two, off, Consent::None, ME, name, PRIV).unwrap();
        assert!(n.text.starts_with(
            "Ann started recording. Bob &lt;B&gt; started transcription. By attending"
        ));
        // Nobody named.
        let anon = proc(Some("28:x"), None);
        let n = notice(&anon, off, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Recording has started.");
        assert_eq!(
            n.text,
            format!("By attending this meeting, you agree to being included. {LINK}")
        );
        // Only the transcript, with recap on.
        let recap = Details {
            recap: true,
            ..Default::default()
        };
        let n = notice(&proc(None, Some(ANN)), recap, Consent::None, ME, name, PRIV).unwrap();
        assert_eq!(n.title, "Transcription and AI");
        assert!(
            n.text
                .starts_with("Started by Ann. AI uses meeting data to generate content.")
        );
    }

    #[test]
    fn a_new_start_changes_the_key() {
        assert_eq!(started_key(&proc(None, None)), "");
        assert_eq!(started_key(&proc(Some(ANN), None)), "r");
        assert_eq!(started_key(&proc(Some(ANN), Some(ANN))), "rt");
        assert_eq!(started_key(&proc(None, Some(ANN))), "t");
    }
}

#[cfg(test)]
#[path = "recording_consent_notice_tests.rs"]
mod notice_tests;
