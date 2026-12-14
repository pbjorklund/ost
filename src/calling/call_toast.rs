//! What Teams' incoming-call toast says about a call besides who calls:
//! the header above the caller ("Forwarded by", "Call for", "Transferred
//! by", "On behalf of"), the line under the caller ("is calling you", "is
//! calling you from a group", "Incoming call to your private line", "Spam
//! suspected", the call's topic, "to your line: …") and the ringtone it
//! rings with.
//!
//! Read from Teams 26304's code: the call push's fields as its pluginless
//! stack takes them (calling-pluginless `buildNGCCallPayload`,
//! `processIncomingCallPayload`, `onAttachOffer`), the toast's header and
//! texts (527114 `getHeaderType`, `getHeaderTitle`, `getTitle`,
//! `getSubTitle`, `getInitialIncomingToastDisplayInfo`,
//! `getRingtoneCallType`) and the layout (notifications-app's calling
//! notification: the header's 36 px picture over "<title>" and the
//! person's name in semibold; the toast 36 taller with it, 50 in the
//! compact one).

use serde_json::Value;

use crate::i18n::{fill, tr_id};

/// Teams' CallNotificationHeaderType: why someone else is named above the
/// caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderKind {
    /// A call for someone you're a delegate of ("Call for").
    DelegatorForward,
    /// A call someone forwarded to you, or to their call group ("Forwarded
    /// by").
    Forward,
    /// A call someone transferred to you ("Transferred by"; "Sent by" when
    /// intelligent call delegation sent it).
    Transfer { personal_attendant: bool },
    /// A delegate calling for their delegator ("On behalf of").
    OnBehalfOf,
    /// A call queue's call ("Call for" the queue).
    CallQueue,
}

/// The header: its kind, and who it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub kind: HeaderKind,
    pub mri: String,
    /// The name the push gives (empty when it gives none: Teams looks the
    /// person up, as the desktop does).
    pub name: String,
}

/// Teams' ringtone kinds (Settings ▸ Calls: "Choose a ringtone for you",
/// "… for forwarded calls", "… for delegated calls").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingtoneKind {
    Regular,
    CallGroup,
    Delegate,
    CallQueue,
}

impl RingtoneKind {
    /// The kind's name in Teams' ringtone assignments.
    pub fn key(self) -> &'static str {
        match self {
            RingtoneKind::Regular => "Regular",
            RingtoneKind::CallGroup => "CallGroup",
            RingtoneKind::Delegate => "Delegate",
            RingtoneKind::CallQueue => "CallQueue",
        }
    }
}

/// What an invitation tells the toast.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ToastContext {
    /// `callNotification.callType`: "forward", "transfer", "replaces"…
    pub call_type: String,
    pub transferor_mri: String,
    pub transferor_name: String,
    /// "delegator", "groupMember", "teamMember"…
    pub transferor_type: String,
    /// The transferor's endpoint type ("personalAttendant" for intelligent
    /// call delegation).
    pub transferor_endpoint: String,
    pub on_behalf_of_mri: String,
    pub on_behalf_of_name: String,
    /// The call queue (`applicationContent.details`) and the caller it's
    /// calling for (`applicationContent.onBehalfOf`).
    pub queue_mri: String,
    pub queue_name: String,
    pub queue_caller_mri: String,
    pub queue_caller_name: String,
    /// `callPhoneLineType` "private": your private line.
    pub private_line: bool,
    /// `to.alternateId`: which of your numbers was called.
    pub callee_alternate_id: String,
    /// The attached invitation's `spamProperties.riskLevel` is "high".
    pub spam: bool,
    /// `customContext.callDetails.callTopic` (a transfer's or a call's own).
    pub call_topic: String,
}

fn s(v: &Value, ptr: &str) -> String {
    v.pointer(ptr)
        .and_then(Value::as_str)
        .map(str::trim)
        .unwrap_or_default()
        .to_string()
}

/// A JSON object, or a string holding one (transfer contexts come either
/// way).
fn object(v: Option<&Value>) -> Option<Value> {
    match v? {
        Value::String(t) => serde_json::from_str::<Value>(t)
            .ok()
            .filter(Value::is_object),
        o @ Value::Object(_) => Some(o.clone()),
        _ => None,
    }
}

fn topic_of(context: Option<&Value>) -> String {
    object(context)
        .map(|c| s(&c, "/callDetails/callTopic"))
        .unwrap_or_default()
}

impl ToastContext {
    /// From a call push: a forked `callNotification` (its fields as
    /// Teams' `buildNGCCallPayload` reads them) or a legacy
    /// `callInvitation` (the same fields there).
    pub fn from_push(v: &Value) -> Self {
        let body = if v.get("callNotification").is_some() || v.get("callInvitation").is_some() {
            v
        } else {
            v.get("body").filter(|b| b.is_object()).unwrap_or(v)
        };
        let n = body
            .get("callNotification")
            .or_else(|| body.get("callInvitation"))
            .unwrap_or(&Value::Null);
        let mut c = ToastContext {
            call_type: s(n, "/callType"),
            transferor_mri: s(n, "/transferor/details/id"),
            transferor_name: s(n, "/transferor/details/displayName"),
            transferor_type: s(n, "/transferor/transferorType"),
            transferor_endpoint: s(n, "/transferor/details/endpointType"),
            on_behalf_of_mri: s(n, "/onBehalfOf/id"),
            on_behalf_of_name: s(n, "/onBehalfOf/displayName"),
            queue_mri: s(n, "/applicationContent/details/id"),
            queue_name: s(n, "/applicationContent/details/displayName"),
            queue_caller_mri: s(n, "/applicationContent/onBehalfOf/id"),
            queue_caller_name: s(n, "/applicationContent/onBehalfOf/displayName"),
            private_line: s(n, "/callPhoneLineType").eq_ignore_ascii_case("private"),
            callee_alternate_id: s(n, "/to/alternateId"),
            ..Default::default()
        };
        // A legacy invitation names the callee in its participants.
        if c.callee_alternate_id.is_empty() {
            c.callee_alternate_id = s(body, "/participants/to/alternateId");
        }
        // A transfer's context is `{customContext: {callDetails: {callTopic,
        // callContext}}}` (Teams' transferCall `M`, read as
        // clientTransferContext.customContext).
        c.call_topic = object(n.get("transferContext"))
            .map(|t| topic_of(t.get("customContext")))
            .unwrap_or_default();
        if c.call_topic.is_empty() {
            c.call_topic = topic_of(n.get("customContext"));
        }
        c.merge_invitation(n);
        c
    }

    /// The full invitation (a forked call's, once attached): its spam
    /// verdict and its topic.
    pub fn merge_invitation(&mut self, invitation: &Value) {
        if s(invitation, "/spamProperties/riskLevel").eq_ignore_ascii_case("high") {
            self.spam = true;
        }
        if self.call_topic.is_empty() {
            self.call_topic = topic_of(invitation.get("customContext"));
        }
        if self.transferor_mri.is_empty() {
            self.transferor_mri = s(invitation, "/transferor/details/id");
            self.transferor_name = s(invitation, "/transferor/details/displayName");
            self.transferor_type = s(invitation, "/transferor/transferorType");
            self.transferor_endpoint = s(invitation, "/transferor/details/endpointType");
        }
    }

    /// A call queue's call (Teams' isCallQueue: the queue has an id).
    pub fn is_call_queue(&self) -> bool {
        !self.queue_mri.is_empty()
    }

    fn forwarded(&self) -> bool {
        self.call_type.eq_ignore_ascii_case("forward")
    }

    /// Teams' getHeaderType and header MRI / name
    /// (getInitialIncomingToastDisplayInfo): the queue, else whoever
    /// forwarded or transferred it, else the delegator a delegate calls
    /// for.
    pub fn header(&self) -> Option<Header> {
        let kind = if self.is_call_queue() {
            HeaderKind::CallQueue
        } else if self.forwarded() {
            if self.transferor_type.eq_ignore_ascii_case("delegator") {
                HeaderKind::DelegatorForward
            } else {
                HeaderKind::Forward
            }
        } else if self.call_type.eq_ignore_ascii_case("transfer") || !self.transferor_mri.is_empty()
        {
            HeaderKind::Transfer {
                personal_attendant: self
                    .transferor_endpoint
                    .eq_ignore_ascii_case("personalattendant"),
            }
        } else if !self.on_behalf_of_mri.is_empty() {
            HeaderKind::OnBehalfOf
        } else {
            return None;
        };
        let (mri, name) = match kind {
            HeaderKind::CallQueue => (self.queue_mri.clone(), self.queue_name.clone()),
            HeaderKind::OnBehalfOf if self.transferor_mri.is_empty() => (
                self.on_behalf_of_mri.clone(),
                self.on_behalf_of_name.clone(),
            ),
            _ => (self.transferor_mri.clone(), self.transferor_name.clone()),
        };
        // Teams shows the header only when it has someone to show.
        (!mri.is_empty() || !name.is_empty()).then_some(Header { kind, mri, name })
    }

    /// Teams' getRingtoneCallType.
    pub fn ringtone(&self) -> RingtoneKind {
        if self.is_call_queue() {
            RingtoneKind::CallQueue
        } else if self.forwarded() {
            if self.transferor_type.eq_ignore_ascii_case("delegator") {
                RingtoneKind::Delegate
            } else {
                RingtoneKind::CallGroup
            }
        } else {
            RingtoneKind::Regular
        }
    }

    /// The caller the toast names: a queue's call is for its caller.
    pub fn caller(&self, mri: &str, name: &str) -> (String, String) {
        if self.is_call_queue() && !self.queue_caller_mri.is_empty() {
            return (
                self.queue_caller_mri.clone(),
                self.queue_caller_name.clone(),
            );
        }
        (mri.to_string(), name.to_string())
    }
}

/// The header's first line.
pub fn header_title(kind: HeaderKind) -> String {
    match kind {
        HeaderKind::DelegatorForward => tr_id("Call for", "calling:k5lz85z6g"),
        HeaderKind::Forward => tr_id("Forwarded by", "calling:k33i29xny"),
        HeaderKind::Transfer {
            personal_attendant: true,
        } => tr_id("Sent by", "calling:kd3slenpd"),
        HeaderKind::Transfer { .. } => tr_id("Transferred by", "calling:k1fz862oy"),
        HeaderKind::OnBehalfOf => tr_id("On behalf of", "calling:k813muyvr"),
        HeaderKind::CallQueue => tr_id("Call for", "calling:k1jc8sxpz"),
    }
}

/// The toast's two lines under the picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastLines {
    pub title: String,
    pub subtitle: String,
}

/// Teams' getTitle / getSubTitle for a ringing call: `caller_mri` and
/// `caller_name` are who calls (a `4:` MRI for a phone number), `group`
/// a group call's ring, `multiline` whether you have several numbers
/// (Teams' isMultilineUser).
pub fn lines(
    ctx: &ToastContext,
    caller_mri: &str,
    caller_name: &str,
    group: bool,
    multiline: bool,
) -> ToastLines {
    let pstn = caller_mri.starts_with("4:");
    let anonymous = pstn && caller_mri[2..].eq_ignore_ascii_case("anonymous");
    // A phone number's caller line is its number; the name it resolved to
    // (a directory match) goes under it.
    let number = if pstn && !anonymous {
        super::phone_audio::phone_display(&caller_mri[2..])
    } else {
        String::new()
    };
    let name = caller_name.trim();
    let callee_number = ctx
        .callee_alternate_id
        .strip_prefix("4:")
        .map(super::phone_audio::phone_display)
        .unwrap_or_default();
    let alternate_line = multiline && !callee_number.is_empty() && !ctx.private_line;
    let topic = ctx.call_topic.trim();
    let title = if anonymous {
        let who = if name.is_empty() {
            tr_id("Anonymous", "calling:kbuj4enff")
        } else {
            name.to_string()
        };
        fill(&tr_id("Call from %1", "calling:kbb8e4w9t"), &[&who])
    } else if ctx.private_line || !topic.is_empty() {
        if name.is_empty() {
            number.clone()
        } else {
            name.to_string()
        }
    } else if alternate_line {
        let who = if name.is_empty() {
            number.clone()
        } else {
            name.to_string()
        };
        fill(&tr_id("%1 is calling", "calling:k3zhourz5"), &[&who])
    } else if !number.is_empty() {
        number.clone()
    } else {
        name.to_string()
    };
    let callee_line = || {
        fill(
            &tr_id("to your line: %1", "calling:k96xtxbcn"),
            &[&callee_number],
        )
    };
    let subtitle = if ctx.spam {
        tr_id("Spam suspected", "calling:k9odcy2xb")
    } else if anonymous {
        if multiline && !callee_number.is_empty() {
            callee_line()
        } else {
            String::new()
        }
    } else if ctx.private_line {
        tr_id("Incoming call to your private line", "calling:kdn5py31x")
    } else if !topic.is_empty() {
        topic.to_string()
    } else if alternate_line {
        callee_line()
    } else if !number.is_empty() && !name.is_empty() && name != number && name != caller_mri {
        name.to_string()
    } else if group {
        tr_id("is calling you from a group", "calling:k6v9r34j2")
    } else if pstn {
        tr_id("is calling you", "calling:k9f1zuiuw")
    } else {
        tr_id("is calling you", "calling:k221mpoz0")
    };
    ToastLines { title, subtitle }
}

/// Who answered a ringing call on another device or line (`callEnd`'s
/// `acceptedElsewhereBy`, as Teams' pluginless handleCallEnd keeps it):
/// their MRI and name (either may be empty).
pub fn accepted_elsewhere(end: &Value) -> Option<(String, String)> {
    let body = end.get("body").filter(|b| b.is_object()).unwrap_or(end);
    let by = body
        .pointer("/callEnd/acceptedElsewhereBy")
        .or_else(|| body.get("acceptedElsewhereBy"))
        .filter(|b| b.is_object())?;
    let (id, name) = (s(by, "/id"), s(by, "/displayName"));
    (!id.is_empty() || !name.is_empty()).then_some((id, name))
}

/// Whether a call's end is Teams' "answered elsewhere" one, the rule of
/// its call end screen (calling-app's CallAcceptedElsewhere end state):
/// the end names who took the call (`acceptedElsewhereBy`), or it's a
/// 487 with subCode 10003. Their MRI and name (either may be empty).
pub fn answered_elsewhere_end(end: &Value) -> Option<(String, String)> {
    if let Some(by) = accepted_elsewhere(end) {
        return Some(by);
    }
    let body = end.get("body").filter(|b| b.is_object()).unwrap_or(end);
    let end = body.get("callEnd").unwrap_or(body);
    let num = |k: &str| end.get(k).and_then(Value::as_u64);
    (num("code") == Some(487) && num("subCode") == Some(10003))
        .then(|| (String::new(), String::new()))
}

/// Teams' answered-elsewhere toast line (createCallAnsweredElsewhereNotification:
/// "Call was answered by <name>", else "Call was answered").
pub fn answered_line(name: &str) -> String {
    if name.trim().is_empty() {
        tr_id("Call was answered", "calling:kd5111yiq")
    } else {
        format!(
            "{} {}",
            tr_id("Call was answered by", "calling:k168ph64x"),
            name.trim()
        )
    }
}

/// The toast's fields for the UI: `title` / `subtitle` (the lines under
/// the picture), `callerMri` (whose picture), the header
/// (`headerTitle`, `headerName`, `headerMri`, empty without one),
/// `ringtone` (Teams' ringtone kind), `queue` and `videoAllowed` (Teams
/// offers Accept with video only for a Teams call that isn't a queue's
/// or a phone number's).
pub fn toast_json(
    ctx: &ToastContext,
    caller_mri: &str,
    caller_name: &str,
    group: bool,
    multiline: bool,
) -> Value {
    let (mri, name) = ctx.caller(caller_mri, caller_name);
    let l = lines(ctx, &mri, &name, group, multiline);
    let header = ctx.header();
    serde_json::json!({
        "title": l.title,
        "subtitle": l.subtitle,
        "callerMri": mri,
        "headerTitle": header.as_ref().map(|h| header_title(h.kind)).unwrap_or_default(),
        "headerName": header.as_ref().map(|h| h.name.clone()).unwrap_or_default(),
        "headerMri": header.as_ref().map(|h| h.mri.clone()).unwrap_or_default(),
        "ringtone": ctx.ringtone().key(),
        "queue": ctx.is_call_queue(),
        "videoAllowed": !(ctx.is_call_queue() || ctx.spam || mri.starts_with("4:")),
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    fn forked(n: Value) -> Value {
        json!({ "callNotification": n, "debugContent": { "callId": "c1" } })
    }

    #[test]
    fn a_forwarded_call_names_who_forwarded_it() {
        let c = ToastContext::from_push(&forked(json!({
            "callType": "forward",
            "from": { "id": "8:orgid:caller", "displayName": "OST Test 3" },
            "transferor": { "transferorType": "groupMember", "details": { "id": "8:orgid:t2", "displayName": "OST Test 2" } },
            "links": { "attach": "https://x" }
        })));
        let h = c.header().unwrap();
        assert_eq!(h.kind, HeaderKind::Forward);
        assert_eq!(
            (h.mri.as_str(), h.name.as_str()),
            ("8:orgid:t2", "OST Test 2")
        );
        assert_eq!(header_title(h.kind), "Forwarded by");
        assert_eq!(c.ringtone(), RingtoneKind::CallGroup);
        let l = lines(&c, "8:orgid:caller", "OST Test 3", false, false);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("OST Test 3", "is calling you")
        );
    }

    #[test]
    fn a_delegators_call_is_a_call_for_them() {
        let c = ToastContext::from_push(&forked(json!({
            "callType": "forward",
            "transferor": { "transferorType": "delegator", "details": { "id": "8:orgid:boss", "displayName": "Boss" } }
        })));
        let h = c.header().unwrap();
        assert_eq!(h.kind, HeaderKind::DelegatorForward);
        assert_eq!(header_title(h.kind), "Call for");
        assert_eq!(c.ringtone(), RingtoneKind::Delegate);
    }

    #[test]
    fn transfers_and_calls_on_behalf_of_someone() {
        let t = ToastContext::from_push(&forked(json!({
            "callType": "transfer",
            "transferor": { "details": { "id": "8:orgid:t", "displayName": "T", "endpointType": "personalAttendant" } }
        })));
        assert_eq!(
            t.header().unwrap().kind,
            HeaderKind::Transfer {
                personal_attendant: true
            }
        );
        assert_eq!(header_title(t.header().unwrap().kind), "Sent by");
        assert_eq!(t.ringtone(), RingtoneKind::Regular);
        let plain = ToastContext::from_push(&forked(json!({
            "callType": "transfer", "transferor": { "details": { "id": "8:orgid:t" } }
        })));
        assert_eq!(header_title(plain.header().unwrap().kind), "Transferred by");
        let obo = ToastContext::from_push(&forked(json!({
            "onBehalfOf": { "id": "8:orgid:boss", "displayName": "Boss" }
        })));
        let h = obo.header().unwrap();
        assert_eq!((h.kind, h.name.as_str()), (HeaderKind::OnBehalfOf, "Boss"));
        assert_eq!(header_title(h.kind), "On behalf of");
        // A plain call has no header.
        assert!(
            ToastContext::from_push(&forked(json!({ "callType": "default" })))
                .header()
                .is_none()
        );
    }

    #[test]
    fn a_call_queues_call_is_for_the_queue_and_names_its_caller() {
        let c = ToastContext::from_push(&forked(json!({
            "from": { "id": "28:orgid:bot" },
            "applicationContent": {
                "details": { "id": "28:orgid:queue", "displayName": "Support" },
                "onBehalfOf": { "id": "4:+14255550100", "displayName": "" }
            }
        })));
        assert!(c.is_call_queue());
        let h = c.header().unwrap();
        assert_eq!(
            (h.kind, h.name.as_str()),
            (HeaderKind::CallQueue, "Support")
        );
        assert_eq!(header_title(h.kind), "Call for");
        assert_eq!(c.ringtone(), RingtoneKind::CallQueue);
        let (mri, name) = c.caller("28:orgid:bot", "Queue bot");
        assert_eq!(mri, "4:+14255550100");
        let l = lines(&c, &mri, &name, false, false);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("+1 425-555-0100", "is calling you")
        );
    }

    #[test]
    fn private_line_spam_topic_and_your_other_lines() {
        let private = ToastContext::from_push(&forked(json!({ "callPhoneLineType": "private" })));
        let l = lines(&private, "8:orgid:a", "A", false, true);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("A", "Incoming call to your private line")
        );

        let mut spam = ToastContext::from_push(&forked(json!({})));
        spam.merge_invitation(&json!({ "spamProperties": { "riskLevel": "High" } }));
        let l = lines(&spam, "4:+14255550100", "", false, false);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("+1 425-555-0100", "Spam suspected")
        );

        let mut topic = ToastContext::from_push(&forked(json!({
            "transferContext": "{\"customContext\":{\"callDetails\":{\"callTopic\":\"Billing question\"}}}"
        })));
        assert_eq!(topic.call_topic, "Billing question");
        topic.merge_invitation(
            &json!({ "customContext": { "callDetails": { "callTopic": "other" } } }),
        );
        let l = lines(&topic, "8:orgid:a", "A", false, false);
        assert_eq!(l.subtitle, "Billing question");

        let line = ToastContext::from_push(&forked(
            json!({ "to": { "alternateId": "4:+18055550123" } }),
        ));
        let l = lines(&line, "8:orgid:a", "A", false, true);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("A is calling", "to your line: +1 805-555-0123")
        );
        // Someone with one line sees the plain toast.
        assert_eq!(
            lines(&line, "8:orgid:a", "A", false, false).subtitle,
            "is calling you"
        );
    }

    #[test]
    fn group_calls_phone_numbers_and_anonymous_callers() {
        let c = ToastContext::default();
        assert_eq!(
            lines(&c, "8:orgid:a", "A", true, false).subtitle,
            "is calling you from a group"
        );
        // A number that resolved to someone: the number, then the name.
        let l = lines(&c, "4:+14255550100", "Pat", false, false);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("+1 425-555-0100", "Pat")
        );
        let l = lines(&c, "4:anonymous", "", false, false);
        assert_eq!(
            (l.title.as_str(), l.subtitle.as_str()),
            ("Call from Anonymous", "")
        );
    }

    #[test]
    fn the_ui_gets_one_object() {
        let c = ToastContext::from_push(&forked(json!({
            "callType": "forward",
            "transferor": { "details": { "id": "8:orgid:t2", "displayName": "OST Test 2" } }
        })));
        let j = toast_json(&c, "8:orgid:a", "OST Test 3", false, false);
        assert_eq!(j["headerTitle"], "Forwarded by");
        assert_eq!(j["headerName"], "OST Test 2");
        assert_eq!(j["title"], "OST Test 3");
        assert_eq!(j["ringtone"], "CallGroup");
        assert_eq!(j["videoAllowed"], true);
        let plain = toast_json(&ToastContext::default(), "4:+14255550100", "", false, false);
        assert_eq!(plain["headerTitle"], "");
        assert_eq!(plain["videoAllowed"], false);
    }

    #[test]
    fn an_answer_elsewhere_names_who_took_it() {
        let end = json!({ "body": { "callEnd": { "code": 0, "subCode": 10003,
            "acceptedElsewhereBy": { "id": "8:orgid:agent", "displayName": "Agent A" } } } });
        assert_eq!(
            accepted_elsewhere(&end),
            Some(("8:orgid:agent".into(), "Agent A".into()))
        );
        assert_eq!(
            accepted_elsewhere(&json!({ "callEnd": { "code": 0 } })),
            None
        );
        assert_eq!(answered_line("Agent A"), "Call was answered by Agent A");
        assert_eq!(answered_line(""), "Call was answered");
    }

    /// Teams' call end screen rule: who took it, or 487 / 10003 alone;
    /// any other end isn't one.
    #[test]
    fn an_end_answered_elsewhere_is_told_by_who_or_its_code() {
        let by = json!({ "body": { "callEnd": { "code": 0, "subCode": 10003,
            "acceptedElsewhereBy": { "id": "8:orgid:agent", "displayName": "Agent A" } } } });
        assert_eq!(
            answered_elsewhere_end(&by),
            Some(("8:orgid:agent".into(), "Agent A".into()))
        );
        let code = json!({ "body": { "callEnd": { "code": 487, "subCode": 10003 } } });
        assert_eq!(
            answered_elsewhere_end(&code),
            Some((String::new(), String::new()))
        );
        let flat = json!({ "code": 487, "subCode": 10003 });
        assert_eq!(
            answered_elsewhere_end(&flat),
            Some((String::new(), String::new()))
        );
        for other in [
            json!({ "body": { "callEnd": { "code": 0, "subCode": 0 } } }),
            json!({ "body": { "callEnd": { "code": 487, "subCode": 0 } } }),
            json!({ "body": { "callEnd": { "code": 480, "subCode": 10003 } } }),
        ] {
            assert_eq!(answered_elsewhere_end(&other), None, "{other}");
        }
    }

    #[test]
    fn a_legacy_invitation_carries_the_same_fields() {
        let c = ToastContext::from_push(&json!({ "body": {
            "callInvitation": {
                "callType": "forward",
                "transferor": { "details": { "id": "8:orgid:t", "displayName": "T" } },
                "spamProperties": { "riskLevel": "low" }
            },
            "participants": { "to": { "alternateId": "4:+18055550123" } }
        }}));
        assert_eq!(c.header().unwrap().kind, HeaderKind::Forward);
        assert!(!c.spam);
        assert_eq!(c.callee_alternate_id, "4:+18055550123");
    }
}
