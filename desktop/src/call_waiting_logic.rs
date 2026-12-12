//! Call waiting's decisions (call_waiting.rs), apart from the CallBackend
//! QObject's invokables, the live calls and the Qt-thread glue that run
//! them, so they're measured and unit-tested: when a second call can
//! wait, what keeps the window from turning to it, whose a signaling
//! event is, which ends are the second call's, and what the held call's
//! window shows when it comes back.

use super::*;

/// How long after going back to the held call the second call's untagged
/// ends (its conversation's, with no call id) may still come.
pub(super) const SECOND_CALL_ENDS: std::time::Duration = std::time::Duration::from_secs(30);

/// Whether a second call can wait: we're in a call or meeting (not placing
/// one or consulting), nothing else rings or waits, and fewer than
/// [`MAX_HELD`] calls are on hold (Teams desktop: up to three).
pub(super) fn can_wait(slot: &CallSlot) -> bool {
    (slot.active.is_some() || slot.outgoing.is_some())
        && slot.ringing.is_none()
        && cancel_placing().is_none()
        && slot.waiting.is_none()
        && held_count(slot) < MAX_HELD
        && switch_blocked(slot).is_none()
}

/// What keeps the window from turning to a waiting call (checked when it
/// rings and again, under the call lock, when it's accepted):
/// - a consult, placed or on (its media isn't held with the call);
/// - a breakout room (its main meeting, held, is left with the room);
/// - the way back from one, in the main meeting's lobby (its admission
///   takes the window over).
pub(super) fn switch_blocked(slot: &CallSlot) -> Option<&'static str> {
    if slot.consult.is_some()
        || slot.cancel_consult.is_some()
        || slot.consult_state != teams_cli::calling::consult::Consult::Idle
    {
        Some("a consult call")
    } else if slot.outgoing.as_ref().is_some_and(|c| c.in_lobby()) {
        Some("a meeting's lobby")
    } else if slot.held_main.is_some() {
        Some("a breakout room")
    } else if slot.lobby_return.is_some() {
        Some("back to a meeting's lobby")
    } else {
        None
    }
}

/// What keeps the window from switching to another call now (a waiting
/// call accepted, a held call resumed): what blocks any switch, a merge
/// still out, or the call shown being transferred (`transferring`): their
/// outcomes are the call shown's, which must stay shown until they come.
/// A waiting call rings on.
pub(super) fn accept_blocked(slot: &CallSlot, transferring: bool) -> Option<&'static str> {
    switch_blocked(slot)
        .or_else(|| merge_pending(slot).then_some("a merge"))
        .or_else(|| transferring.then_some("a transfer"))
}

/// Accepting: a 1:1 first call's hold (the service's) goes out before the
/// switch, when it can happen (nothing blocks it, the call accepted is
/// waiting, and there's a first call). A meeting is held locally.
pub(super) fn holds_first(blocked: bool, accepted: bool, first: bool, meeting: bool) -> bool {
    !blocked && accepted && first && !meeting
}

/// The first call changed while its hold was out (another took its place).
pub(super) fn first_changed(now: &Option<String>, held: &Option<String>) -> bool {
    now.is_some() && now != held
}

/// A switch that didn't happen takes the first call's hold back, if it
/// went out, unless a consult started meanwhile needs the call held.
pub(super) fn undoes_hold(held: bool, consult: &teams_cli::calling::consult::Consult) -> bool {
    held && matches!(consult, teams_cli::calling::consult::Consult::Idle)
}

/// The toast's text for the waiting call: who, whether it's a video
/// call, and Teams' header and lines (`toast`).
pub(super) fn toast_json(name: &str, id: &str, video: bool, toast: &str) -> String {
    let toast = serde_json::from_str::<serde_json::Value>(toast).unwrap_or_default();
    serde_json::json!({ "name": name, "id": id, "video": video, "toast": toast }).to_string()
}

/// Which waiting call it is (the service's call id, and the caller).
pub(crate) fn waiting_key(c: &IncomingCall) -> (Option<String>, Option<String>) {
    (c.call_id(), c.caller_id())
}

/// What a call's end that isn't the one in the window, nor the held
/// one's, is (see [`super::ended`]).
#[derive(Debug, PartialEq)]
pub(super) enum Ended {
    /// The second call's late conversation end, just after going back to
    /// the held call.
    SecondCall,
    /// The waiting call's: its caller gave up, or it was answered on
    /// another device. It no longer waits; its toast goes.
    Waiting,
    /// Neither.
    Other,
}

/// A call ended that isn't the one in the window, nor the held one: the
/// waiting call's takes it out of the slot.
pub(super) fn ended_call(
    slot: &mut CallSlot,
    ended_id: Option<&str>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> Ended {
    let Some(id) = ended_id else {
        let current = slot
            .active
            .as_ref()
            .and_then(|c| c.call_id())
            .or_else(|| slot.outgoing.as_ref().map(|c| c.call_id().to_string()));
        return if second_calls_end(slot.waiting_restored.as_ref(), current, tag, sender) {
            Ended::SecondCall
        } else {
            Ended::Other
        };
    };
    if slot
        .waiting
        .as_ref()
        .is_some_and(|c| c.call_id().as_deref() == Some(id))
    {
        slot.waiting = None;
        return Ended::Waiting;
    }
    Ended::Other
}

/// The second call's conversation ends too, untagged and with no call id
/// (live: conversationEnd "all participants left the audio-video
/// modality", its transaction's sender us): just after going back to the
/// held call, while it's still the call (`current`), that's the second
/// call's, unless its sender is the held call's other side (they hung up).
pub(super) fn second_calls_end(
    restored: Option<&Restored>,
    current: Option<String>,
    tag: Option<&str>,
    sender: Option<&str>,
) -> bool {
    tag.is_none()
        && restored.is_some_and(|r| {
            r.at.elapsed() < SECOND_CALL_ENDS
                && r.call.is_some()
                && r.call == current
                && !sender.is_some_and(|s| !r.peer.is_empty() && s.eq_ignore_ascii_case(&r.peer))
        })
}

/// An event's call id (`debugContent.callId`).
pub(super) fn event_call_id(v: &serde_json::Value) -> Option<&str> {
    v.pointer("/body/debugContent/callId")
        .or_else(|| v.pointer("/debugContent/callId"))
        .and_then(|c| c.as_str())
}

/// What tells the held call's events (see [`super::held_owns`]).
#[derive(Default)]
pub(super) struct Owner {
    /// A placed call's or meeting's callback tag.
    pub(super) tag: Option<String>,
    pub(super) call_id: Option<String>,
    /// An answered call's other side (`8:orgid:…`).
    pub(super) answered_peer: Option<String>,
    /// A placed call or meeting (its recording consent).
    pub(super) placed: bool,
}

/// Whether a signaling event is the held call's. The one owner check for
/// everything the held call gets (call waiting):
/// - a callback tag decides alone: the held placed call's or meeting's
///   (never the call shown's, nor anyone else's);
/// - untagged, a call id decides alone: the held call's;
/// - untagged with neither, only for a held answered 1:1 call: its end
///   sent by its other side, or a roster update naming only them;
/// - and a meeting's recording consent with neither, when the call shown
///   (a 1:1 call answered) has none of its own.
pub(super) fn owns(
    o: &Owner,
    v: &serde_json::Value,
    tag: Option<&str>,
    shown_placed: bool,
) -> bool {
    if let Some(t) = tag {
        return o.tag.as_deref() == Some(t);
    }
    if let Some(id) = event_call_id(v) {
        return o.call_id.as_deref() == Some(id);
    }
    let json = v.to_string();
    if let Some(peer) = &o.answered_peer {
        let peer = peer.to_ascii_lowercase();
        if teams_cli::calling::incoming::is_call_end_event(&json) {
            return teams_cli::calling::incoming::end_sender(&json)
                .is_some_and(|s| s.eq_ignore_ascii_case(&peer));
        }
        if let Some(delta) = teams_cli::calling::roster::roster_delta(&json) {
            let oid = peer.rsplit(':').next().unwrap_or_default().to_string();
            let others: Vec<_> = delta.iter().filter(|p| !p.id.starts_with("28:")).collect();
            return !oid.is_empty()
                && !others.is_empty()
                && others
                    .iter()
                    .all(|p| p.id.to_ascii_lowercase().ends_with(&oid));
        }
    }
    o.placed && !shown_placed && is_consent_event(&json)
}

/// A meeting's recording consent, or our answer to it.
pub(super) fn is_consent_event(json: &str) -> bool {
    json.contains("recordingConsentDetails")
        || json.contains("meetingCapability")
        || json.contains("onsentToRecording")
}

/// A held call's content sharing (PowerPoint Live, Whiteboard...): kept
/// for the way back, where it's handled as it would have been.
pub(super) fn is_content_event(json: &str) -> bool {
    json.contains("conversation/addModality") || json.contains("conversation/contentSharing")
}

/// The held call's roster as its window shows it when it comes back
/// (`peer`: its other side, lowercase): a meeting's as it is; a 1:1 call
/// keeps none in the window, but its other side's entry, when its roster
/// named their streams while it was held (Teams' mixer), is asked for
/// again.
pub(super) fn held_roster(
    mut roster: Vec<teams_cli::calling::roster::Participant>,
    peer: &str,
    meeting: bool,
) -> (
    Vec<teams_cli::calling::roster::Participant>,
    Option<teams_cli::calling::roster::Participant>,
) {
    if meeting {
        return (roster, None);
    }
    let oid = peer.rsplit(':').next().unwrap_or_default();
    let one_to_one_peer = roster
        .iter()
        .find(|p| p.streams_known && !oid.is_empty() && p.id.to_ascii_lowercase().ends_with(oid))
        .cloned();
    roster.clear();
    (roster, one_to_one_peer)
}

/// Our raised hand as a roster has it (`me`: our MRI).
pub(super) fn hand_raised(roster: &[teams_cli::calling::roster::Participant], me: &str) -> bool {
    roster
        .iter()
        .any(|p| p.id.eq_ignore_ascii_case(me) && p.hand.is_some())
}

#[cfg(test)]
#[path = "call_waiting_logic_tests.rs"]
mod tests;
