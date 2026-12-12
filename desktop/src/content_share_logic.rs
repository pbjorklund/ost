//! Content sharing's decisions (content_share.rs), apart from the
//! CallBackend QObject's invokables and the Qt-thread glue that run them,
//! so they're measured and unit-tested: which meeting's content a reply
//! is for, what the call window shows, how a start, a takeover, a state
//! update or the roster changes the sessions, the boards' and PowerPoint
//! Live's addresses and forms.

use super::*;

/// The content state of the meeting `call_id`, and whether it's shown:
/// the window's while that meeting is shown (placed or answered), or the
/// one saved with it while it's held for a waiting call (one each, up to
/// three held: TASK-0631). None once it's
/// neither (it ended).
pub(super) fn content_in<'a>(
    ids: &CallIds,
    content: &'a mut ContentShare,
    held: &'a mut [ContentShare],
    call_id: &str,
) -> Option<(&'a mut ContentShare, bool)> {
    if call_id.is_empty() {
        return None;
    }
    let shown = ids.placed.as_ref().is_some_and(|p| p.0 == call_id)
        || ids.answered.as_deref() == Some(call_id);
    if shown {
        return Some((content, true));
    }
    held.iter_mut()
        .find(|c| c.held_for == call_id)
        .map(|c| (c, false))
}

/// The call window's `callContentJson`.
pub(super) fn content_json(c: &ContentShare) -> String {
    serde_json::json!({
        "mine": c.mine,
        "others": c.others,
        "starting": c.starting,
        "error": c.error,
        "board": c.board,
        "recent": c.recent,
        "takenBy": c.taken_by,
    })
    .to_string()
}

/// Our start of `kind` answered: it's ours with its board, or its error
/// shows; stopped while it started (`stops` moved on since `stops_then`),
/// it stays stopped.
pub(super) fn finish_start(
    content: &mut ContentShare,
    kind: &str,
    stops_then: u64,
    r: anyhow::Result<(cs::Session, String)>,
) {
    content.starting.clear();
    match r {
        // Stopped while it was starting: it stays stopped (the stop goes
        // out after it, in the meeting's queue).
        Ok(_) if content.stops != stops_then => {
            tracing::info!("presenting {kind}: stopped while it started");
        }
        Ok((s, board)) => {
            tracing::info!(kind = s.kind(), "presenting content");
            content.mine = Some(s);
            content.board = board;
        }
        Err(e) => {
            tracing::warn!("presenting {kind}: {}", short_error(&e));
            content.error = short_error(&e);
        }
    }
}

/// Our Take control answered: the session is ours (no longer someone
/// else's, nobody took it from us), or its error shows when the meeting
/// is.
pub(super) fn took_control(c: &mut ContentShare, r: anyhow::Result<cs::Session>, shown: bool) {
    match r {
        Ok(s) => {
            c.others.retain(|o| o.correlation_id != s.correlation_id);
            c.taken_by.clear();
            c.mine = Some(s);
        }
        Err(e) => {
            tracing::warn!("taking control of the presentation: {}", short_error(&e));
            if shown {
                c.error = short_error(&e);
            }
        }
    }
}

/// The call ended: nothing is presented, the tray's recent files stay.
pub(super) fn reset_keeping_recent(c: &mut ContentShare) {
    let recent = std::mem::take(&mut c.recent);
    *c = ContentShare {
        recent,
        ..Default::default()
    };
}

/// The sessions the roster says others present (active people's), without
/// the one this device presents (`mine`, its correlation id) and, while
/// ours starts, ours (`me` presenting, before the conversation names it).
pub(super) fn roster_sessions(
    roster: &[teams_cli::calling::roster::Participant],
    mine: &str,
    me: &str,
    starting: bool,
) -> Vec<cs::Session> {
    roster
        .iter()
        .filter(|p| p.active)
        .flat_map(|p| {
            p.content_sessions
                .iter()
                .filter_map(|i| cs::session_from_roster(i, &p.id, &p.name))
        })
        .filter(|s| !s.correlation_id.is_empty() && s.correlation_id != mine)
        .filter(|s| !(starting && s.presenter == me))
        .collect()
}

/// The roster's sessions (`now`) against those shown (`before`): the
/// sessions to show (known ones keep the newest state we have), the new
/// ones to join, and the correlation ids of those that ended.
pub(super) fn merge_roster_sessions(
    before: &[cs::Session],
    now: Vec<cs::Session>,
) -> (Vec<cs::Session>, Vec<cs::Session>, Vec<String>) {
    let mut others = Vec::new();
    let mut fresh = Vec::new();
    for s in now {
        match before.iter().find(|b| b.correlation_id == s.correlation_id) {
            // Known: keep the newest state we have.
            Some(b) => {
                let mut k = b.clone();
                if b.sequence == 0 && !s.state.is_empty() {
                    k.state = s.state.clone();
                }
                others.push(k)
            }
            None => {
                tracing::info!(kind = s.kind(), presenter = %s.presenter, content = %if s.kind() == "annotation" { s.content.to_string() } else { String::new() }, state = %if s.kind() == "annotation" { s.state.clone() } else { String::new() }, "someone presents content");
                fresh.push(s.clone());
                others.push(s);
            }
        }
    }
    let gone: Vec<String> = before
        .iter()
        .filter(|b| !others.iter().any(|o| o.correlation_id == b.correlation_id))
        .map(|b| b.correlation_id.clone())
        .collect();
    (others, fresh, gone)
}

/// A session we joined: its state and sequence as the join answered.
pub(super) fn apply_joined(c: &mut ContentShare, joined: &cs::Session) {
    if let Some(o) = c
        .others
        .iter_mut()
        .find(|o| o.correlation_id == joined.correlation_id)
    {
        if !joined.state.is_empty() {
            o.state = joined.state.clone();
        }
        o.sequence = joined.sequence;
    }
}

/// A session's state update (`Some`) or end (`None`): someone else's
/// session takes the state; an end removes it, and with `ends_mine` our
/// own too.
pub(super) fn apply_session_state(
    c: &mut ContentShare,
    corr: &str,
    state: Option<String>,
    ends_mine: bool,
) {
    match state {
        Some(st) => {
            if let Some(o) = c.others.iter_mut().find(|o| o.correlation_id == corr) {
                o.state = st;
                o.sequence += 1;
            }
        }
        None => {
            c.others.retain(|o| o.correlation_id != corr);
            if ends_mine && c.mine.as_ref().is_some_and(|m| m.correlation_id == corr) {
                c.mine = None;
            }
        }
    }
}

/// The roster's name for `mri` ("" when it isn't in it).
pub(super) fn roster_name(roster: &[teams_cli::calling::roster::Participant], mri: &str) -> String {
    roster
        .iter()
        .find(|p| p.id.eq_ignore_ascii_case(mri))
        .map(|p| p.name.clone())
        .unwrap_or_default()
}

/// Someone took over a presentation: ours (`taken`) becomes theirs (and
/// Teams' "took control" alert names them); one we view gets its new
/// presenter.
pub(super) fn apply_presenter(
    c: &mut ContentShare,
    corr: &str,
    presenter: &str,
    name: String,
    taken: bool,
) {
    if taken && let Some(mut s) = c.mine.take().filter(|m| m.correlation_id == corr) {
        tracing::info!("someone took control of our presentation");
        s.mine = false;
        s.presenter = presenter.to_string();
        s.presenter_name = name.clone();
        c.others.retain(|o| o.correlation_id != corr);
        c.others.push(s);
        c.taken_by = name;
    } else if let Some(o) = c.others.iter_mut().find(|o| o.correlation_id == corr) {
        o.presenter = presenter.to_string();
        o.presenter_name = name;
    }
}

/// Our session started (it's ours) or failed (its error shows).
pub(super) fn apply_started(c: &mut ContentShare, r: Result<cs::Session, String>) {
    match r {
        Ok(s) => c.mine = Some(s),
        Err(why) => {
            c.mine = None;
            c.error = why;
        }
    }
}

/// The file named in OneDrive's root to look up (the harness's
/// `{name}`), when its ids aren't given.
pub(super) fn root_item_name(args: &serde_json::Value) -> Option<String> {
    let name = args
        .get("name")
        .and_then(|n| n.as_str())
        .filter(|n| !n.is_empty())?;
    args.get("itemId")
        .and_then(|i| i.as_str())
        .is_none_or(str::is_empty)
        .then(|| name.to_string())
}

/// The root item Graph found (`item`): its drive, id and WebDAV address
/// in `args`.
pub(super) fn apply_root_item(args: &mut serde_json::Value, item: &serde_json::Value) {
    let s = |p: &str| {
        item.pointer(p)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    args["driveId"] = s("/parentReference/driveId").into();
    args["itemId"] = s("/id").into();
    args["url"] = s("/webDavUrl").into();
}

/// The meeting's Whiteboard with who started it and when.
pub(super) fn whiteboard_url(meeting: &str, me_oid: &str, now: i64) -> String {
    format!(
        "{meeting}{}initiatorId={me_oid}&initiatorTimestamp={now}",
        if meeting.contains('?') { "&" } else { "?" }
    )
}

/// The meeting's annotation board, flagged as one, with who started it
/// and when.
pub(super) fn annotation_url(url: &str, me_oid: &str, now: i64) -> String {
    let sep = if url.contains('?') { "&" } else { "?" };
    let with_flag = if url.contains("annotation=true") {
        url.to_string()
    } else {
        format!("{url}{sep}annotation=true")
    };
    format!("{with_flag}&initiatorId={me_oid}&initiatorTimestamp={now}")
}

/// Who may open an Excel Live workbook: the presenter first (as Teams
/// names them), then the people picked.
pub(super) fn excel_permitted(me_oid: &str, people: &[String]) -> Vec<String> {
    let mut permitted = vec![me_oid.to_string()];
    permitted.extend(people.iter().filter(|p| p.as_str() != me_oid).cloned());
    permitted
}

/// A board frame's extra parameters (a JSON object) as name and text.
pub(super) fn extra_pairs(extra: &str) -> Vec<(String, String)> {
    let extra: serde_json::Value = serde_json::from_str(extra).unwrap_or_default();
    extra
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| {
            (
                k.clone(),
                v.as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| v.to_string()),
            )
        })
        .collect()
}

/// What PowerPoint Live's form needs besides the session: the call we
/// placed (call id, thread, participant id, endpoint id), who we are, the
/// ring and the time.
pub(super) struct PptAsk<'a> {
    pub session: &'a str,
    pub presenter_name: &'a str,
    pub attendees: i32,
    pub dark: bool,
    pub placed: (String, String, String, String),
    pub user: &'a str,
    pub tenant: &'a str,
    pub ring: &'a str,
    pub now: &'a str,
}

/// PowerPoint Live's host config (ppt_host.js): the slide show form
/// (Teams' populateFormData fields, in its order) and the Initialize
/// message's file, for the session's deck, as the presenter or an
/// attendee (whose viewer gets a new id from `new_session`).
pub(super) fn ppt_config(a: &PptAsk, new_session: impl FnOnce() -> String) -> serde_json::Value {
    let s: serde_json::Value = serde_json::from_str(a.session).unwrap_or_default();
    let c = s.get("content").cloned().unwrap_or_default();
    let st = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let mine = s.get("mine").and_then(|m| m.as_bool()).unwrap_or(false);
    let state: serde_json::Value = serde_json::from_str(&st(&s, "state")).unwrap_or_default();
    let start = state
        .get("slideIndex")
        .and_then(|i| i.as_i64())
        .map_or(1, |i| i + 1);
    let mappings = state
        .get("timeLineMappings")
        .cloned()
        .unwrap_or_else(|| serde_json::json!([]));
    let (call_id, thread, participant, endpoint) = a.placed.clone();
    let wac = st(&c, "wacUrl");
    let (pods_region, wac_region) =
        api::live_share::wac_region(&wac).unwrap_or_else(|| ("usc".into(), "usc".into()));
    let pods = format!("https://{pods_region}.pods.officeapps.live.com/");
    // The presenter's viewer is the deck's correlation id; an
    // attendee's a new one.
    let host_session = if mine {
        st(&c, "correlationId")
    } else {
        new_session()
    };
    let user = a.user.to_string();
    let e = |v: &str| teams_cli::api::tabs::encode_uri_component(v);
    let now = a.now.to_string();
    let name = st(&c, "name");
    let fields: Vec<(&str, String)> = vec![
        ("parentWindowOrigin", "https://teams.microsoft.com".into()),
        ("fileurl", st(&c, "fileGetUrl")),
        ("fileName", e(&name)),
        (
            "fileSize",
            c.get("fileSize").map(|v| v.to_string()).unwrap_or_default(),
        ),
        ("presentationUrl", st(&c, "snapPresentationUrl")),
        ("DocID", e(&st(&c, "id"))),
        ("docId", e(&st(&c, "id"))),
        ("ETag", st(&c, "etag")),
        ("hostsessionid", host_session.clone()),
        ("X-UserSessionId", host_session.clone()),
        ("ApiId", host_session.clone()),
        ("isRtl", "false".into()),
        ("hostExperience", "react-web-client".into()),
        ("environment", "prod".into()),
        ("region", "amer".into()),
        ("teamsbuildversion", "49/26110100716".into()),
        ("user_id", e(&user)),
        ("tid", e(a.tenant)),
        ("contentId", e(&st(&s, "sessionId"))),
        ("meetingChatId", e(&thread)),
        ("endpointId", e(&endpoint)),
        ("uihRing", e(a.ring)),
        ("isHighContrast", "false".into()),
        ("highContrastColorSettings", String::new()),
        ("useZipItSnap", "false".into()),
        ("isTest", "false".into()),
        ("sessionSource", st(&c, "source")),
        ("isSlideCaptureSupported", "true".into()),
        ("wdPresenterViewInTeams", "true".into()),
        ("enablePptSharingWebviewContainer", "false".into()),
        ("enableMovePrivateViewingToPPT", "true".into()),
        ("enableMovePresenterNameToPPT", "true".into()),
        ("enableMagnifySync", "true".into()),
        ("enableInkToExplainFeature", "true".into()),
        ("enablePptLiveConfigurableLayouts", "false".into()),
        ("enableSSToolbarNavControlsForPresenter", "true".into()),
        ("enableSSToolbarNavControlsForAttendee", "true".into()),
        ("enableSSToolbarTogglePrivateViewingControl", "true".into()),
        ("enableRefreshPptSharingSession", "true".into()),
        ("enableScreenShareFallback", "false".into()),
        ("showScreenShareFallbackButton", "false".into()),
        ("useStreamEmbedInPreview", "false".into()),
        ("enableStreamVideoInitQueue", "false".into()),
        ("wdBrowserShapeBuilderCompatible", "true".into()),
        ("wdIsFileTypeSupportedForModernSlideShow", "true".into()),
        ("isSvg", "undefined".into()),
        ("startingslideindex", start.to_string()),
        ("startingtimelinemappings", mappings.to_string()),
        ("startFromTime", now.clone()),
        ("initWopiTime", now.clone()),
        ("bootstrapperInitTime", now.clone()),
        ("presentationUrlFlagEnabled", "false".into()),
        ("isIC3BackUpChannelEnabled", "true".into()),
        ("sliceLoadTime", now.clone()),
        ("createViewerTime", now.clone()),
        ("previewSessionLoadAppTime", now.clone()),
        ("loadSlideShowTime", now.clone()),
        ("bootstrapperScriptLoadPoint", "1js_bundled".into()),
        ("ring", "5".into()),
        ("fh", e("SharePoint Online")),
        ("uih", e("teams")),
        ("odvs", pods.clone()),
        ("odve", "podView.svc/jsonAnonymous".into()),
        ("dce", e("dummy-url")),
        ("env", "wac".into()),
        ("cdnMA", "1".into()),
        (
            "presentFDUrl",
            format!("https://{pods_region}.present.officeapps.live.com/"),
        ),
        ("wdslideindex", start.to_string()),
        ("utb", "true".into()),
        ("wdeaa", "0".into()),
        ("eac", "true".into()),
        ("ekn", "true".into()),
        ("vm", "0".into()),
        ("co", "anonymous".into()),
        ("lcid", "1033".into()),
        ("ua", "true".into()),
        ("asb", "false".into()),
        ("iscombinerequest", "true".into()),
        (
            "wdoverrides",
            "useshapebuilderviewing:true,rendergifslideshow:true,videothrutransparentcanvas:true"
                .into(),
        ),
        ("powerpointview", "ChromelessView".into()),
        ("rs", "en-us".into()),
        ("ui", "en-us".into()),
        ("hsi", host_session.clone()),
        ("hostname", e("MSTeams")),
        ("ispresenter", mine.to_string()),
        ("callid", e(&call_id)),
        ("participantid", e(&participant)),
        ("totalparticipants", a.attendees.max(1).to_string()),
        ("apistarttime", now.clone()),
        ("preloadapp", "false".into()),
    ];
    serde_json::json!({
        "hostSessionId": host_session,
        "pods": pods,
        "fields": fields,
        "presenter": mine,
        "startSlide": start,
        "fileUrl": st(&c, "fileGetUrl"),
        "fileName": name,
        "fileSize": c.get("fileSize").cloned().unwrap_or_default(),
        "snapUrl": st(&c, "snapPresentationUrl"),
        "wacRegion": format!("https://{wac_region}-powerpoint.officeapps.live.com"),
        "presenterName": a.presenter_name,
        "attendees": a.attendees.max(1),
        "theme": if a.dark { "dark" } else { "light" },
        "participantId": participant,
    })
}

#[cfg(test)]
#[path = "content_share_logic_tests.rs"]
mod tests;
