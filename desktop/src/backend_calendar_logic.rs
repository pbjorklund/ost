//! The Calendar domain's decisions, apart from its Qt glue
//! (backend_calendar.rs), so they're unit-tested.

use std::collections::HashMap;

use serde_json::{Value, json};

use super::tr;

/// Take a calendar action's `_from` (the calendar that asked: a Calendar
/// window's key, none for the main window's) out of its args.
pub(crate) fn take_from(args: &mut Value) -> String {
    args.as_object_mut()
        .and_then(|o| o.remove("_from"))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// The status line's text while a calendar action runs; "" for an action
/// that shows none.
pub(crate) fn busy_text(op: &str) -> String {
    match op {
        "respond" => tr("Sending your response…"),
        "addToMyCalendar" => tr("Adding to your calendar…"),
        "schedule" => tr("Scheduling..."),
        "update" => tr("Sending update…"),
        "cancel" => tr("Cancelling…"),
        "forward" => tr("Forwarding…"),
        "propose" => tr("Sending your proposal…"),
        _ => String::new(),
    }
}

/// Whether a finished action changes events: its outcome goes to the
/// status line, and a success loads the shown calendars again.
pub(crate) fn changes_events(op: &str) -> bool {
    [
        "respond",
        "addToMyCalendar",
        "schedule",
        "update",
        "cancel",
        "forward",
        "propose",
        "charm",
        "patchEvent",
        "emailReminders",
        "newCategory",
        "personalRemove",
    ]
    .contains(&op)
}

/// calendar_windows_json from each window's events: {key: [events]}.
pub(crate) fn windows_json(events: &HashMap<String, Value>) -> String {
    let all: serde_json::Map<String, Value> =
        events.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    Value::Object(all).to_string()
}

/// The live meetings to watch, from QML's [{threadId, callId}]: (thread,
/// call); entries without a thread are left out, bad JSON watches none.
pub(crate) fn wanted_meetings(json: &str) -> Vec<(String, String)> {
    serde_json::from_str::<Vec<Value>>(json)
        .unwrap_or_default()
        .iter()
        .filter_map(|m| {
            Some((
                m["threadId"].as_str()?.to_string(),
                m["callId"].as_str().unwrap_or_default().to_string(),
            ))
        })
        .collect()
}

/// attendance_json while a report loads: another meeting's (`key`) state
/// starts over; the same meeting keeps its history.
pub(crate) fn attendance_loading(previous: &str, key: &str, call: &str) -> Value {
    let mut state: Value = serde_json::from_str(previous).unwrap_or(json!({}));
    if state["key"] != json!(key) {
        state = json!({ "key": key, "reports": [] });
    }
    state["loading"] = json!(true);
    state["error"] = json!("");
    state["callId"] = json!(call);
    state
}

/// The report to show: `call` names it by its callId or a chat's
/// call-ended ngcCallId; none named, the newest (the first).
pub(crate) fn report_call_id(reports: &[Value], call: &str) -> String {
    if call.is_empty() {
        return reports
            .first()
            .and_then(|r| r["callId"].as_str())
            .unwrap_or_default()
            .to_string();
    }
    reports
        .iter()
        .find(|r| r["callId"].as_str() == Some(call) || r["ngcCallId"].as_str() == Some(call))
        .and_then(|r| r["callId"].as_str())
        .unwrap_or(call)
        .to_string()
}

/// attendance_json once a load for `key` finished; None when another
/// meeting's view has replaced it since.
pub(crate) fn attendance_done(
    previous: &str,
    key: &str,
    result: Result<(Vec<Value>, String, Value), String>,
) -> Option<Value> {
    let mut state: Value = serde_json::from_str(previous).unwrap_or(json!({}));
    if state["key"] != json!(key) {
        return None;
    }
    state["loading"] = json!(false);
    match result {
        Ok((reports, call, report)) => {
            state["reports"] = json!(reports);
            state["callId"] = json!(call);
            state["report"] = report;
        }
        Err(e) => state["error"] = json!(e),
    }
    Some(state)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn from_is_taken_out_of_the_args() {
        let mut a = json!({ "_from": "win1", "id": "e" });
        assert_eq!(take_from(&mut a), "win1");
        assert_eq!(a, json!({ "id": "e" }));
        let mut b = json!({ "id": "e" });
        assert_eq!(take_from(&mut b), "");
        let mut c = json!({ "_from": 3 });
        assert_eq!(take_from(&mut c), "");
        assert_eq!(c, json!({}));
        let mut d = json!([1]);
        assert_eq!(take_from(&mut d), "");
    }

    #[test]
    fn busy_text_only_for_changes_sent() {
        // (No catalogue loaded in tests: the English.)
        assert_eq!(busy_text("respond"), "Sending your response…");
        assert_eq!(busy_text("schedule"), "Scheduling...");
        for op in ["addToMyCalendar", "update", "cancel", "forward", "propose"] {
            assert!(!busy_text(op).is_empty(), "{op}");
        }
        for op in ["detail", "availability", "findTimes", ""] {
            assert_eq!(busy_text(op), "", "{op}");
        }
        // Every action with a busy text reports its outcome too.
        for op in [
            "respond",
            "addToMyCalendar",
            "schedule",
            "update",
            "cancel",
            "forward",
            "propose",
        ] {
            assert!(changes_events(op), "{op}");
        }
    }

    #[test]
    fn reads_change_no_events() {
        for op in [
            "charm",
            "patchEvent",
            "emailReminders",
            "newCategory",
            "personalRemove",
        ] {
            assert!(changes_events(op), "{op}");
        }
        for op in [
            "detail",
            "outlookEvent",
            "findTimes",
            "availability",
            "castMeetNow",
            "",
        ] {
            assert!(!changes_events(op), "{op}");
        }
    }

    #[test]
    fn windows_json_by_key() {
        let mut m = HashMap::new();
        assert_eq!(windows_json(&m), "{}");
        m.insert("a".to_string(), json!([{ "subject": "x" }]));
        m.insert("b".to_string(), json!([]));
        let v: Value = serde_json::from_str(&windows_json(&m)).unwrap();
        assert_eq!(v, json!({ "a": [{ "subject": "x" }], "b": [] }));
    }

    #[test]
    fn wanted_meetings_need_a_thread() {
        let w = wanted_meetings(
            r#"[{"threadId":"t1","callId":"c1"},{"threadId":"t2"},{"callId":"c3"},{"threadId":5}]"#,
        );
        assert_eq!(
            w,
            vec![("t1".into(), "c1".into()), ("t2".into(), String::new())]
        );
        assert!(wanted_meetings("not json").is_empty());
        assert!(wanted_meetings("[]").is_empty());
    }

    #[test]
    fn attendance_loading_keeps_the_same_meetings_history() {
        let prev = json!({ "key": "t|", "reports": [{ "callId": "a" }], "report": { "x": 1 } })
            .to_string();
        let s = attendance_loading(&prev, "t|", "b");
        assert_eq!(s["reports"], json!([{ "callId": "a" }]));
        assert_eq!(s["loading"], json!(true));
        assert_eq!(s["error"], json!(""));
        assert_eq!(s["callId"], json!("b"));
        let other = attendance_loading(&prev, "u|m", "");
        assert_eq!(
            other,
            json!({ "key": "u|m", "reports": [], "loading": true, "error": "", "callId": "" })
        );
        assert_eq!(attendance_loading("", "k", "")["key"], json!("k"));
    }

    #[test]
    fn report_call_id_by_call_or_ngc_id() {
        let reports = vec![
            json!({ "callId": "new", "ngcCallId": "ngc-new" }),
            json!({ "callId": "old", "ngcCallId": "ngc-old" }),
        ];
        assert_eq!(report_call_id(&reports, ""), "new");
        assert_eq!(report_call_id(&reports, "old"), "old");
        assert_eq!(report_call_id(&reports, "ngc-old"), "old");
        assert_eq!(report_call_id(&reports, "unknown"), "unknown");
        assert_eq!(report_call_id(&[], ""), "");
    }

    #[test]
    fn attendance_done_only_for_the_shown_meeting() {
        let loading = attendance_loading("", "t|", "").to_string();
        let ok = attendance_done(
            &loading,
            "t|",
            Ok((
                vec![json!({ "callId": "c" })],
                "c".into(),
                json!({ "summary": 1 }),
            )),
        )
        .unwrap();
        assert_eq!(ok["loading"], json!(false));
        assert_eq!(ok["callId"], json!("c"));
        assert_eq!(ok["report"], json!({ "summary": 1 }));
        let failed = attendance_done(&loading, "t|", Err("Forbidden".into())).unwrap();
        assert_eq!(failed["error"], json!("Forbidden"));
        assert_eq!(failed["loading"], json!(false));
        assert!(attendance_done(&loading, "other|", Err("x".into())).is_none());
    }
}
