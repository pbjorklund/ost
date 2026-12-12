//! Content sharing's decisions (content_share_logic.rs).

use super::*;
use serde_json::json;

fn session(corr: &str) -> cs::Session {
    cs::Session {
        correlation_id: corr.into(),
        ..Default::default()
    }
}

fn ids(placed: &str, answered: Option<&str>) -> CallIds {
    CallIds {
        placed: (!placed.is_empty()).then(|| {
            (
                placed.to_string(),
                "19:meeting_x@thread.v2".into(),
                "p1".into(),
                "e1".into(),
            )
        }),
        answered: answered.map(str::to_string),
        ..Default::default()
    }
}

/// A reply goes to its meeting's content: the window's while that meeting
/// is shown (placed or answered), the one saved with it while it's held,
/// else nowhere.
#[test]
fn a_reply_finds_its_meetings_content() {
    let mut shown = ContentShare::default();
    let mut held = vec![
        ContentShare {
            held_for: "older-held-call".into(),
            ..Default::default()
        },
        ContentShare {
            held_for: "held-call".into(),
            ..Default::default()
        },
    ];
    let placed = ids("placed-call", None);
    let (_, is_shown) = content_in(&placed, &mut shown, &mut held, "placed-call").unwrap();
    assert!(is_shown);
    let (c, is_shown) = content_in(&placed, &mut shown, &mut held, "held-call").unwrap();
    assert!(!is_shown);
    assert_eq!(c.held_for, "held-call");
    assert!(content_in(&placed, &mut shown, &mut held, "gone-call").is_none());
    assert!(content_in(&placed, &mut shown, &mut held, "").is_none());
    let answered = ids("", Some("answered-call"));
    assert!(
        content_in(&answered, &mut shown, &mut held, "answered-call")
            .unwrap()
            .1
    );
    let mut none: Vec<ContentShare> = Vec::new();
    assert!(content_in(&answered, &mut shown, &mut none, "held-call").is_none());
}

#[test]
fn the_window_gets_every_part_of_the_state() {
    let c = ContentShare {
        mine: Some(session("m1")),
        others: vec![session("o1")],
        starting: "ppt".into(),
        error: "nope".into(),
        board: "https://board".into(),
        recent: json!({"ppt": []}),
        taken_by: "Ann".into(),
        ..Default::default()
    };
    let v: serde_json::Value = serde_json::from_str(&content_json(&c)).unwrap();
    assert_eq!(v["mine"]["correlationId"], "m1");
    assert_eq!(v["others"][0]["correlationId"], "o1");
    assert_eq!(v["starting"], "ppt");
    assert_eq!(v["error"], "nope");
    assert_eq!(v["board"], "https://board");
    assert_eq!(v["recent"], json!({"ppt": []}));
    assert_eq!(v["takenBy"], "Ann");
    let empty: serde_json::Value =
        serde_json::from_str(&content_json(&ContentShare::default())).unwrap();
    assert_eq!(empty["mine"], serde_json::Value::Null);
}

/// A start answered: ours with its board; failed: its error; stopped
/// meanwhile: stays stopped. "Starting" ends either way.
#[test]
fn a_start_is_ours_failed_or_already_stopped() {
    let mut c = ContentShare {
        starting: "whiteboard".into(),
        ..Default::default()
    };
    finish_start(
        &mut c,
        "whiteboard",
        0,
        Ok((session("s1"), "https://b".into())),
    );
    assert!(c.starting.is_empty());
    assert_eq!(c.mine.as_ref().unwrap().correlation_id, "s1");
    assert_eq!(c.board, "https://b");

    let mut c = ContentShare {
        starting: "ppt".into(),
        stops: 1,
        ..Default::default()
    };
    finish_start(&mut c, "ppt", 0, Ok((session("s2"), String::new())));
    assert!(c.mine.is_none(), "stopped while it started");
    assert!(c.starting.is_empty());

    let mut c = ContentShare::default();
    finish_start(&mut c, "excel", 0, Err(anyhow::anyhow!("no workbook")));
    assert!(c.mine.is_none());
    assert_eq!(c.error, "no workbook");
}

#[test]
fn taking_control_makes_the_session_ours() {
    let mut c = ContentShare {
        others: vec![session("s1"), session("s2")],
        taken_by: "Bo".into(),
        ..Default::default()
    };
    took_control(&mut c, Ok(session("s1")), true);
    assert_eq!(c.mine.as_ref().unwrap().correlation_id, "s1");
    assert_eq!(c.others.len(), 1);
    assert!(c.taken_by.is_empty());

    took_control(&mut c, Err(anyhow::anyhow!("refused")), false);
    assert!(c.error.is_empty(), "a held meeting shows no error");
    took_control(&mut c, Err(anyhow::anyhow!("refused")), true);
    assert_eq!(c.error, "refused");
}

#[test]
fn a_call_ending_keeps_only_the_recent_files() {
    let mut c = ContentShare {
        mine: Some(session("s1")),
        error: "x".into(),
        stops: 3,
        recent: json!({"excel": [1]}),
        ..Default::default()
    };
    reset_keeping_recent(&mut c);
    assert!(c.mine.is_none());
    assert!(c.error.is_empty());
    assert_eq!(c.stops, 0);
    assert_eq!(c.recent, json!({"excel": [1]}));
}

/// The roster's presenters' sessions: active people's only, not this
/// device's own, nor ours while it starts.
#[test]
fn the_rosters_sessions_are_others_presentations() {
    let info = |corr: &str| {
        json!({"endpoints": {"e1": {"call": {}, "contentSharing": {"sessionInformation": {
            "role": "presenter", "contentSharingCorrelationId": corr, "sessionState": "{\"slide\":1}"}}}}})
    };
    let mut ann = info("c-ann");
    ann["state"] = json!("active");
    ann["details"] = json!({"displayName": "Ann"});
    let mut me = info("c-mine");
    me["state"] = json!("active");
    me["details"] = json!({"displayName": "Me"});
    let mut gone = info("c-gone");
    gone["state"] = json!("inactive");
    let mut starting = info("c-starting");
    starting["state"] = json!("active");
    let ev = json!({"callAgentPath": "conversation/rosterUpdate/", "body": {"participants": {
        "8:orgid:ann": ann, "8:orgid:me": me, "8:orgid:gone": gone, "8:orgid:me2": starting,
    }}});
    let roster = teams_cli::calling::roster::roster_delta(&ev.to_string()).unwrap();
    let mut got: Vec<String> = roster_sessions(&roster, "c-mine", "8:orgid:me2", true)
        .into_iter()
        .map(|s| s.correlation_id)
        .collect();
    got.sort();
    assert_eq!(got, vec!["c-ann"]);
    let ann_s = roster_sessions(&roster, "c-mine", "8:orgid:me2", false);
    assert!(ann_s.iter().any(|s| s.correlation_id == "c-starting"));
    let a = ann_s.iter().find(|s| s.correlation_id == "c-ann").unwrap();
    assert_eq!(a.presenter, "8:orgid:ann");
    assert_eq!(a.presenter_name, "Ann");
    assert_eq!(roster_name(&roster, "8:ORGID:ANN"), "Ann");
    assert_eq!(roster_name(&roster, "8:orgid:nobody"), "");
}

/// Known sessions keep the newest state we have (a roster's stale state
/// fills only one we have none for); new ones are joined; missing ones
/// end.
#[test]
fn roster_sessions_merge_with_those_shown() {
    let with = |corr: &str, state: &str, seq: u64| cs::Session {
        state: state.into(),
        sequence: seq,
        ..session(corr)
    };
    let before = vec![
        with("a", "a-new", 3),
        with("b", "", 0),
        with("ended", "x", 1),
    ];
    let now = vec![
        with("a", "a-old", 0),
        with("b", "b-roster", 0),
        with("new", "n", 0),
    ];
    let (others, fresh, gone) = merge_roster_sessions(&before, now);
    let states: Vec<(&str, &str)> = others
        .iter()
        .map(|o| (o.correlation_id.as_str(), o.state.as_str()))
        .collect();
    assert_eq!(
        states,
        vec![("a", "a-new"), ("b", "b-roster"), ("new", "n")]
    );
    assert_eq!(fresh.len(), 1);
    assert_eq!(fresh[0].correlation_id, "new");
    assert_eq!(gone, vec!["ended".to_string()]);
}

#[test]
fn joins_updates_and_ends_change_the_sessions() {
    let mut c = ContentShare {
        mine: Some(session("mine")),
        others: vec![session("a"), session("b")],
        ..Default::default()
    };
    let joined = cs::Session {
        state: "joined-state".into(),
        sequence: 5,
        ..session("a")
    };
    apply_joined(&mut c, &joined);
    assert_eq!(c.others[0].state, "joined-state");
    assert_eq!(c.others[0].sequence, 5);
    // A join answered without a state keeps ours.
    apply_joined(
        &mut c,
        &cs::Session {
            sequence: 6,
            ..session("a")
        },
    );
    assert_eq!(c.others[0].state, "joined-state");
    assert_eq!(c.others[0].sequence, 6);
    apply_joined(&mut c, &session("unknown"));

    apply_session_state(&mut c, "b", Some("s".into()), true);
    assert_eq!(c.others[1].state, "s");
    assert_eq!(c.others[1].sequence, 1);
    // An answered call's end leaves our own alone; a placed call's ends it.
    apply_session_state(&mut c, "mine", None, false);
    assert!(c.mine.is_some());
    apply_session_state(&mut c, "mine", None, true);
    assert!(c.mine.is_none());
    apply_session_state(&mut c, "b", None, false);
    assert_eq!(c.others.len(), 1);
}

/// Someone takes our presentation over: it's theirs, named in the alert;
/// a takeover of one we view just renames its presenter.
#[test]
fn a_takeover_moves_the_presentation() {
    let mut c = ContentShare {
        mine: Some(cs::Session {
            mine: true,
            ..session("ours")
        }),
        others: vec![session("theirs")],
        ..Default::default()
    };
    apply_presenter(&mut c, "theirs", "8:orgid:cy", "Cy".into(), false);
    assert_eq!(c.others[0].presenter_name, "Cy");
    assert!(c.mine.is_some());
    // A presenter update for a session we don't show changes nothing.
    apply_presenter(&mut c, "unknown", "8:orgid:cy", "Cy".into(), false);
    assert!(c.mine.is_some());
    assert_eq!(c.others.len(), 1);
    apply_presenter(&mut c, "ours", "8:orgid:bo", "Bo".into(), true);
    assert!(c.mine.is_none());
    let taken = c
        .others
        .iter()
        .find(|o| o.correlation_id == "ours")
        .unwrap();
    assert!(!taken.mine);
    assert_eq!(taken.presenter, "8:orgid:bo");
    assert_eq!(c.taken_by, "Bo");

    apply_started(&mut c, Ok(session("again")));
    assert_eq!(c.mine.as_ref().unwrap().correlation_id, "again");
    apply_started(&mut c, Err("The meeting refused".into()));
    assert!(c.mine.is_none());
    assert_eq!(c.error, "The meeting refused");
}

#[test]
fn a_file_named_in_onedrives_root_is_looked_up_once() {
    assert_eq!(
        root_item_name(&json!({"name": "Deck.pptx"})).as_deref(),
        Some("Deck.pptx")
    );
    assert_eq!(
        root_item_name(&json!({"name": "Deck.pptx", "itemId": ""})).as_deref(),
        Some("Deck.pptx")
    );
    assert_eq!(
        root_item_name(&json!({"name": "Deck.pptx", "itemId": "I1"})),
        None
    );
    assert_eq!(root_item_name(&json!({"name": ""})), None);
    assert_eq!(root_item_name(&json!({})), None);
    let mut args = json!({"name": "Deck.pptx"});
    apply_root_item(
        &mut args,
        &json!({"id": "I1", "webDavUrl": "https://dav/Deck.pptx", "parentReference": {"driveId": "D1"}}),
    );
    assert_eq!(args["driveId"], "D1");
    assert_eq!(args["itemId"], "I1");
    assert_eq!(args["url"], "https://dav/Deck.pptx");
}

#[test]
fn boards_carry_who_started_them_and_when() {
    assert_eq!(
        whiteboard_url("https://wb/board", "me", 42),
        "https://wb/board?initiatorId=me&initiatorTimestamp=42"
    );
    assert_eq!(
        whiteboard_url("https://wb/board?x=1", "me", 42),
        "https://wb/board?x=1&initiatorId=me&initiatorTimestamp=42"
    );
    assert_eq!(
        annotation_url("https://wb/a", "me", 7),
        "https://wb/a?annotation=true&initiatorId=me&initiatorTimestamp=7"
    );
    assert_eq!(
        annotation_url("https://wb/a?k=v", "me", 7),
        "https://wb/a?k=v&annotation=true&initiatorId=me&initiatorTimestamp=7"
    );
    assert_eq!(
        annotation_url("https://wb/a?annotation=true", "me", 7),
        "https://wb/a?annotation=true&initiatorId=me&initiatorTimestamp=7"
    );
    assert_eq!(
        excel_permitted("me", &["bo".into(), "me".into(), "cy".into()]),
        vec!["me", "bo", "cy"]
    );
    let mut pairs = extra_pairs(r#"{"a": "text", "n": 3, "b": true}"#);
    pairs.sort();
    assert_eq!(
        pairs,
        vec![
            ("a".to_string(), "text".to_string()),
            ("b".to_string(), "true".to_string()),
            ("n".to_string(), "3".to_string()),
        ]
    );
    assert!(extra_pairs("not json").is_empty());
}

/// PowerPoint Live's form: the presenter's viewer is the deck's
/// correlation id, an attendee's a new one; the slide to start on, the
/// deck's region's servers and the call's ids.
#[test]
fn powerpoint_lives_form_for_presenter_and_attendee() {
    let state = json!({"slideIndex": 4, "timeLineMappings": [1, 2]}).to_string();
    let deck = json!({
        "mine": true,
        "sessionId": "sess-1",
        "state": state,
        "content": {"correlationId": "corr-1", "name": "Q4 deck.pptx", "id": "doc 1",
                    "wacUrl": "https://weu-powerpoint.officeapps.live.com/x", "fileGetUrl": "https://get",
                    "snapPresentationUrl": "https://snap", "fileSize": 1234, "etag": "E", "source": "OneDrive"}
    })
    .to_string();
    let ask = |session: &str, attendees: i32, dark: bool| -> serde_json::Value {
        ppt_config(
            &PptAsk {
                session,
                presenter_name: "Ann",
                attendees,
                dark,
                placed: (
                    "call-1".into(),
                    "19:meeting_t@thread.v2".into(),
                    "part-1".into(),
                    "end-1".into(),
                ),
                user: "user-1",
                tenant: "tenant-1",
                ring: "general",
                now: "1000",
            },
            || "new-viewer".to_string(),
        )
    };
    let field = |cfg: &serde_json::Value, k: &str| -> String {
        cfg["fields"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f[0] == k)
            .map(|f| f[1].as_str().unwrap().to_string())
            .unwrap_or_else(|| panic!("no field {k}"))
    };
    let p = ask(&deck, 0, true);
    assert_eq!(p["hostSessionId"], "corr-1");
    assert_eq!(p["presenter"], true);
    assert_eq!(p["startSlide"], 5);
    assert_eq!(p["attendees"], 1, "at least one");
    assert_eq!(p["theme"], "dark");
    assert_eq!(p["presenterName"], "Ann");
    assert_eq!(p["participantId"], "part-1");
    assert_eq!(p["fileSize"], 1234);
    assert_eq!(p["fileName"], "Q4 deck.pptx");
    assert_eq!(p["snapUrl"], "https://snap");
    assert_eq!(p["pods"], "https://weu.pods.officeapps.live.com/");
    assert_eq!(p["wacRegion"], "https://weu-powerpoint.officeapps.live.com");
    assert_eq!(field(&p, "fileName"), "Q4%20deck.pptx");
    assert_eq!(field(&p, "DocID"), "doc%201");
    assert_eq!(field(&p, "startingslideindex"), "5");
    assert_eq!(field(&p, "startingtimelinemappings"), "[1,2]");
    assert_eq!(field(&p, "callid"), "call-1");
    assert_eq!(field(&p, "contentId"), "sess-1");
    assert_eq!(field(&p, "ispresenter"), "true");
    assert_eq!(field(&p, "totalparticipants"), "1");
    assert_eq!(field(&p, "tid"), "tenant-1");
    assert_eq!(field(&p, "user_id"), "user-1");
    assert_eq!(field(&p, "uihRing"), "general");
    assert_eq!(field(&p, "apistarttime"), "1000");
    assert_eq!(field(&p, "fileSize"), "1234");

    // An attendee, a deck without a known region, no state yet.
    let attendee = json!({"mine": false, "content": {"correlationId": "corr-1",
                          "wacUrl": "https://example.test/x"}})
    .to_string();
    let a = ask(&attendee, 7, false);
    assert_eq!(a["hostSessionId"], "new-viewer");
    assert_eq!(a["presenter"], false);
    assert_eq!(a["startSlide"], 1);
    assert_eq!(a["attendees"], 7);
    assert_eq!(a["theme"], "light");
    assert_eq!(a["pods"], "https://usc.pods.officeapps.live.com/");
    assert_eq!(field(&a, "startingtimelinemappings"), "[]");
    assert_eq!(field(&a, "hsi"), "new-viewer");
}
