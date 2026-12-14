//! The lobby count, our own server mute and the processing a meeting's
//! participants report, for pushes and states the other tests don't send.

use super::*;

#[test]
fn only_roster_updates_count_the_lobby_or_mute_us() {
    let other = r#"{"callAgentPath": "conversation/callEnd/", "body": {
        "participantCounts": {"lobbyParticipants": 3},
        "participants": {"8:orgid:me": {"endpoints": {"ep1": {"call": {"mediaStreams": [
            {"type": "audio", "serverMuted": true}]}}}}}}}"#;
    assert_eq!(lobby_count(other), None);
    assert_eq!(own_server_muted(other, "ep1"), None);
    let update = other.replace("conversation/callEnd/", "conversation/rosterUpdate/");
    assert_eq!(lobby_count(&update), Some(3));
    assert_eq!(own_server_muted(&update, "ep1"), Some(true));
    // Another endpoint's streams, or no audio stream: not known.
    assert_eq!(own_server_muted(&update, "ep2"), None);
    let video_only = update.replace("\"audio\"", "\"video\"");
    assert_eq!(own_server_muted(&video_only, "ep1"), None);
    // An audio stream without the flag: not muted.
    let unflagged = update.replace(", \"serverMuted\": true", "");
    assert_eq!(own_server_muted(&unflagged, "ep1"), Some(false));
}

#[test]
fn a_recording_waiting_alone_alerts_only_until_a_transcript_runs() {
    let waiting = Processing {
        recording_waiting: true,
        ..Default::default()
    };
    assert_eq!(waiting.waiting_alert(), "Recording");
    let transcribing = Processing {
        recording_waiting: true,
        transcript: Some("8:orgid:bot".into()),
        ..Default::default()
    };
    assert_eq!(transcribing.waiting_alert(), "");
    assert_eq!(transcribing.indicator_state(), "Transcribing");
    // What either side reports counts once combined.
    let both = waiting.clone().any(&Processing {
        recording: Some("8:orgid:rec".into()),
        captions: true,
        ..Default::default()
    });
    assert_eq!(both.recording.as_deref(), Some("8:orgid:rec"));
    assert!(both.captions && both.recording_waiting);
    assert_eq!(both.indicator_state(), "Recording");
}
