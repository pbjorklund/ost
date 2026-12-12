//! Call waiting's decisions (call_waiting_logic.rs).

use super::*;
use serde_json::json;
use teams_cli::calling::consult::{Consult, Person};

fn invite(id: &str) -> IncomingCall {
    IncomingCall::parse(&format!(
        r#"{{"callNotification":{{"links":{{"attach":"https://x"}}}},"debugContent":{{"callId":"{id}"}}}}"#
    ))
    .expect("an invitation")
}

fn roster(participants: serde_json::Value) -> Vec<teams_cli::calling::roster::Participant> {
    let ev = json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": participants}});
    teams_cli::calling::roster::roster_delta(&ev.to_string()).unwrap()
}

#[test]
fn a_second_call_waits_only_in_a_call() {
    let slot = CallSlot::default();
    assert!(
        !can_wait(&slot),
        "nothing to wait behind: it rings as usual"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&toast_json(
            "OST Test 3",
            "8:orgid:x",
            true,
            "{\"title\":\"OST Test 3\"}"
        ))
        .unwrap(),
        json!({"name": "OST Test 3", "id": "8:orgid:x", "video": true, "toast": {"title": "OST Test 3"}})
    );
    assert_eq!(waiting_key(&invite("w1")).0.as_deref(), Some("w1"));
}

/// A consult, placed or on, keeps the window from turning to a waiting
/// call.
#[test]
fn a_consult_keeps_the_window_on_the_call() {
    assert_eq!(switch_blocked(&CallSlot::default()), None);
    let (tx, _rx) = tokio::sync::oneshot::channel();
    let placing = CallSlot {
        cancel_consult: Some(tx),
        ..Default::default()
    };
    assert_eq!(switch_blocked(&placing), Some("a consult call"));
    let on = CallSlot {
        consult_state: Consult::Connected {
            target: Person {
                mri: "8:orgid:c".into(),
                name: "C".into(),
            },
        },
        ..Default::default()
    };
    assert_eq!(switch_blocked(&on), Some("a consult call"));
}

/// A merge still out, or the call shown being transferred, keeps an
/// accepted waiting call ringing and a held call held (their outcomes are
/// the call shown's).
#[test]
fn a_merge_or_transfer_still_out_keeps_the_window_on_the_call() {
    let mut slot = CallSlot::default();
    assert_eq!(accept_blocked(&slot, false), None);
    assert_eq!(accept_blocked(&slot, true), Some("a transfer"));
    begin_merge(&mut slot, "8:orgid:aaa".into(), None, "B, A".into(), None);
    assert_eq!(accept_blocked(&slot, false), Some("a merge"));
    let (tx, _rx) = tokio::sync::oneshot::channel();
    slot.cancel_consult = Some(tx);
    assert_eq!(accept_blocked(&slot, false), Some("a consult call"));
}

/// Accepting: the service's hold goes out first only for a 1:1 call that
/// can switch; a switch that didn't happen takes it back, unless a
/// consult now needs the call held; the first call changing stops it.
#[test]
fn accepting_holds_the_first_call_and_takes_the_hold_back() {
    assert!(holds_first(false, true, true, false));
    assert!(!holds_first(true, true, true, false), "blocked");
    assert!(
        !holds_first(false, false, true, false),
        "not waiting any more"
    );
    assert!(!holds_first(false, true, false, false), "no first call");
    assert!(
        !holds_first(false, true, true, true),
        "a meeting's hold is local"
    );
    let a = Some("a".to_string());
    assert!(!first_changed(&a, &a));
    assert!(!first_changed(&None, &a), "it ended: answered as any call");
    assert!(first_changed(&Some("b".into()), &a));
    assert!(first_changed(&a, &None));
    assert!(undoes_hold(true, &Consult::Idle));
    assert!(!undoes_hold(false, &Consult::Idle));
    let placing = Consult::Placing {
        target: Person {
            mri: "8:orgid:c".into(),
            name: "C".into(),
        },
    };
    assert!(!undoes_hold(true, &placing));
}

/// The waiting call's end takes it out; another call's isn't call
/// waiting's.
#[test]
fn the_waiting_calls_end_takes_it_out() {
    let mut slot = CallSlot {
        waiting: Some(invite("w1")),
        ..Default::default()
    };
    assert_eq!(
        ended_call(&mut slot, Some("other"), None, None),
        Ended::Other
    );
    assert!(slot.waiting.is_some());
    assert_eq!(
        ended_call(&mut slot, Some("w1"), None, None),
        Ended::Waiting
    );
    assert!(slot.waiting.is_none());
    assert_eq!(ended_call(&mut slot, None, None, None), Ended::Other);
}

/// Just after going back to the held call, an untagged end with no call
/// id is the second call's, unless the held call's other side sent it.
#[test]
fn the_second_calls_late_end_is_its_own() {
    let back = |secs_ago: u64, call: Option<&str>, peer: &str| Restored {
        at: std::time::Instant::now() - std::time::Duration::from_secs(secs_ago),
        call: call.map(str::to_string),
        peer: peer.into(),
    };
    let held = Some("held".to_string());
    let r = back(1, Some("held"), "8:orgid:aaa");
    assert!(second_calls_end(
        Some(&r),
        held.clone(),
        None,
        Some("8:orgid:me")
    ));
    assert!(second_calls_end(Some(&r), held.clone(), None, None));
    assert!(
        !second_calls_end(Some(&r), held.clone(), None, Some("8:orgid:AAA")),
        "they hung up the held call"
    );
    assert!(
        !second_calls_end(Some(&r), held.clone(), Some("tag"), None),
        "tagged"
    );
    assert!(
        !second_calls_end(Some(&r), Some("another".into()), None, None),
        "the call changed"
    );
    assert!(!second_calls_end(None, held.clone(), None, None));
    let late = back(SECOND_CALL_ENDS.as_secs() + 1, Some("held"), "8:orgid:aaa");
    assert!(
        !second_calls_end(Some(&late), held.clone(), None, None),
        "too late"
    );
    let no_id = back(1, None, "8:orgid:aaa");
    assert!(!second_calls_end(Some(&no_id), None, None, None));
    let no_peer = back(1, Some("held"), "");
    assert!(second_calls_end(
        Some(&no_peer),
        held,
        None,
        Some("8:orgid:aaa")
    ));
}

#[test]
fn the_held_calls_events_are_told_by_tag_then_call_id() {
    let meeting = Owner {
        tag: Some("held-tag".into()),
        call_id: Some("held-call".into()),
        placed: true,
        ..Default::default()
    };
    let roster = json!({"callAgentPath": "conversation/rosterUpdate"});
    // A tag decides alone, a call id too.
    assert!(owns(&meeting, &roster, Some("held-tag"), false));
    assert!(!owns(&meeting, &roster, Some("shown-tag"), false));
    let with_id = json!({"body": {"debugContent": {"callId": "held-call"}}});
    assert!(owns(&meeting, &with_id, None, false));
    let other_id = json!({"body": {"debugContent": {"callId": "shown-call"}}});
    assert!(!owns(&meeting, &other_id, None, true));
    let top_id = json!({"debugContent": {"callId": "held-call"}});
    assert_eq!(event_call_id(&top_id), Some("held-call"));
    assert!(owns(&meeting, &top_id, None, false));
    // Untagged with no call id: nothing of a held meeting's but its
    // recording consent, while the call shown (answered) has none.
    let consent = json!({"recordingConsentDetails": {}});
    assert!(owns(&meeting, &consent, None, false));
    assert!(!owns(&meeting, &consent, None, true));
    assert!(!owns(&meeting, &roster, None, false));
    for c in [
        "recordingConsentDetails",
        "meetingCapability",
        "ConsentToRecording",
    ] {
        assert!(is_consent_event(c), "{c}");
    }
    assert!(!is_consent_event("conversation/rosterUpdate"));
}

#[test]
fn a_held_answered_calls_untagged_events_are_told_by_its_other_side() {
    let call = Owner {
        call_id: Some("held-call".into()),
        answered_peer: Some("8:orgid:AAA".into()),
        ..Default::default()
    };
    let end = |sender: &str| {
        json!({
            "callAgentPath": "conversation/conversationEnd",
            "body": {"code": 0, "callControllerTransactionEnd": {"sender": {"id": sender}}}
        })
    };
    assert!(
        owns(&call, &end("8:orgid:aaa"), None, false),
        "they hung up the held call"
    );
    assert!(
        !owns(&call, &end("8:orgid:me"), None, false),
        "the second call's end is ours"
    );
    let consent = json!({"recordingConsentDetails": {}});
    assert!(
        !owns(&call, &consent, None, false),
        "a 1:1 call has no consent"
    );
    // A roster update naming only them (and the mixer's bots) is the held
    // call's; one naming anyone else, or nobody, isn't.
    let update = |p: serde_json::Value| json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": p}});
    let theirs = update(json!({
        "8:orgid:aaa": {"state": "active"},
        "28:bot": {"state": "active"},
    }));
    assert!(owns(&call, &theirs, None, false));
    let others = update(json!({
        "8:orgid:aaa": {"state": "active"},
        "8:orgid:bbb": {"state": "active"},
    }));
    assert!(!owns(&call, &others, None, false));
    let bots = update(json!({"28:bot": {"state": "active"}}));
    assert!(!owns(&call, &bots, None, false));
    let no_oid = Owner {
        answered_peer: Some("8:orgid:".into()),
        ..Default::default()
    };
    assert!(!owns(&no_oid, &theirs, None, false));
}

/// Two calls with the same person (their Teams on two devices): a held
/// answered call with its own callback tag (TASK-0661) owns only its
/// tagged events, not the other call's; untagged ones (a non-forked
/// answer's) are still told by its other side.
#[test]
fn a_tagged_held_answered_call_owns_only_its_own_events() {
    let held = Owner {
        tag: Some("aaaaaaaaaaaa".into()),
        call_id: Some("held-call".into()),
        answered_peer: Some("8:orgid:AAA".into()),
        ..Default::default()
    };
    let theirs = json!({
        "callAgentPath": "conversation/conversationEnd",
        "body": {"code": 0, "callControllerTransactionEnd": {"sender": {"id": "8:orgid:aaa"}}}
    });
    assert!(owns(&held, &theirs, Some("aaaaaaaaaaaa"), false));
    assert!(
        !owns(&held, &theirs, Some("bbbbbbbbbbbb"), false),
        "the other call with the same person"
    );
    assert!(
        owns(&held, &theirs, None, false),
        "untagged: by its other side"
    );
}

/// A held call's content sharing waits for the way back.
#[test]
fn a_held_calls_content_sharing_is_kept() {
    assert!(is_content_event(
        r#"{"callAgentPath":"conversation/addModality"}"#
    ));
    assert!(is_content_event(
        r#"{"callAgentPath":"conversation/contentSharing/x"}"#
    ));
    assert!(!is_content_event(
        r#"{"callAgentPath":"conversation/rosterUpdate"}"#
    ));
}

/// A meeting comes back with its roster; a 1:1 call with none, but its
/// other side's mixer entry (when it named their streams) asked for again.
#[test]
fn the_held_calls_roster_comes_back() {
    let r = roster(json!({
        "8:orgid:aaa": {"state": "active", "endpoints": {"e": {"call": {"mediaStreams": []}}}},
        "8:orgid:bbb": {"state": "active", "publishedStates": [
            {"stateId": "h1", "stateType": "raiseHands", "typeRank": 1}]},
    }));
    let (kept, peer) = held_roster(r.clone(), "8:orgid:x", true);
    assert_eq!((kept.len(), peer), (2, None));
    let (kept, peer) = held_roster(r.clone(), "8:orgid:aaa", false);
    assert!(kept.is_empty());
    assert_eq!(peer.map(|p| p.id), Some("8:orgid:aaa".to_string()));
    let (_, peer) = held_roster(r.clone(), "8:orgid:bbb", false);
    assert!(peer.is_none(), "their streams weren't named");
    let (_, peer) = held_roster(r.clone(), "", false);
    assert!(peer.is_none());
    assert!(hand_raised(&r, "8:ORGID:BBB"));
    assert!(!hand_raised(&r, "8:orgid:aaa"));
    assert!(!hand_raised(&[], "8:orgid:bbb"));
}
