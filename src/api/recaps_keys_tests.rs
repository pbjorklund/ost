//! Recommendation reasons and mentions of you as Teams keeps them, for
//! shapes the other tests don't have: reasons written with spaces,
//! hyphens or capitals in a row, and mentions whose name is found in the
//! snippet only by its capital, or not at all.

use super::*;

#[test]
fn reasons_compare_in_teams_upper_snake_case() {
    assert_eq!(reason_key("Attended"), "ATTENDED");
    assert_eq!(reason_key("MissedMeeting"), "MISSED_MEETING");
    assert_eq!(reason_key("Was mentioned"), "WAS_MENTIONED");
    assert_eq!(reason_key("Follow-up"), "FOLLOW_UP");
    // A capital after a separator doesn't add another.
    assert_eq!(reason_key("Was Mentioned"), "WAS_MENTIONED");
    assert_eq!(reason_key("ABC"), "A_B_C");
}

#[test]
fn a_mention_is_placed_in_its_snippet_where_the_name_is() {
    let m = |offset: i64, snippet: &str| {
        serde_json::json!([{
            "UtteranceFromTranscript": "so ann will send it",
            "MentionOffsetInUtterance": offset, "NameLength": "3",
            "Snippet": snippet, "SpeakerName": "Bob", "EventDateTimeUtc": "2026-11-23T10:00:00Z",
        }])
    };
    // Found by its capital in the snippet.
    let e = mention_events(Some(&m(3, "Then Ann will send it.")));
    assert_eq!(
        e[0]["utteranceContainingTheMention"],
        "Then Ann will send it."
    );
    assert_eq!(e[0]["mentionOffsetInUtterance"], 5);
    assert_eq!(e[0]["dateTimeUtc"], "2026-11-23T10:00:00Z");
    // Not in the snippet: the snippet shows with the utterance's offset.
    let e = mention_events(Some(&m(3, "It will be sent.")));
    assert_eq!(e[0]["mentionOffsetInUtterance"], 3);
    // An offset past the utterance: no place.
    let e = mention_events(Some(&m(40, "")));
    assert_eq!(e[0]["mentionOffsetInUtterance"], -1);
    assert_eq!(e[0]["utteranceContainingTheMention"], "so ann will send it");
}
