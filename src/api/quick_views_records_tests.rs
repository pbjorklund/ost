//! Mentions and reminders from records shaped the other way: activity as
//! JSON text, read flags as booleans, replies in channels and spaces with
//! their post's context as text, and records with no thread.

use super::*;
use serde_json::json;

/// A record whose activity is JSON text (as the service also sends it).
fn as_text(
    id: &str,
    time: &str,
    activity: serde_json::Value,
    props: serde_json::Value,
) -> serde_json::Value {
    let mut p = props;
    p["activity"] = json!(activity.to_string());
    json!({ "id": id, "originalarrivaltime": time, "properties": p })
}

fn reply_in(thread: &str, msg: i64, chain: i64) -> serde_json::Value {
    json!({
        "sourceThreadId": thread, "sourceMessageId": msg, "sourceReplyChainId": chain,
        "sourceUserImDisplayName": "OST Test 2", "sourceUserId": "8:orgid:b",
        "messagePreview": "see the plan",
        "activityContext": json!({"parentMessageSubject": "Release", "parentMessagePreview": "plan v2"}).to_string(),
    })
}

#[test]
fn mentions_read_from_text_records_and_name_a_replys_post() {
    let v = json!({ "messages": [
        // A channel reply, read (a boolean).
        as_text("1", "2026-11-30T10:00:00Z", reply_in("19:c@thread.tacv2", 300, 250),
                json!({"isread": true, "issaved": true})),
        // A reply in a space (a channel by its thread type).
        as_text("2", "2026-11-30T09:00:00Z", {
            let mut a = reply_in("19:s@thread.skype", 400, 390);
            a["sourceThreadType"] = json!("space");
            a
        }, json!({})),
        // No thread: not a mention.
        as_text("3", "2026-11-30T08:00:00Z", json!({"sourceMessageId": 1}), json!({})),
        // Deleted (its deletion time alone says so).
        as_text("4", "2026-11-30T07:00:00Z", json!({
            "sourceThreadId": "19:c@thread.tacv2", "sourceMessageId": 500,
            "deleteActivityTimestamp": "2026-11-30T07:00:00Z"}), json!({})),
    ]});
    let m = mentions_from(&v);
    assert_eq!(
        m.iter().map(|i| i.record_id.as_str()).collect::<Vec<_>>(),
        ["1", "2"]
    );
    let (first, second) = (&m[0].item, &m[1].item);
    assert!(first.channel && second.channel);
    assert!(!first.unread && m[0].saved);
    assert!(second.unread && !m[1].saved);
    assert_eq!(first.message_id, "300");
    assert_eq!(first.reply_chain, "250");
    assert_eq!(
        (first.parent_subject.as_str(), first.parent_preview.as_str()),
        ("Release", "plan v2")
    );
}

#[test]
fn reminders_read_from_text_records_and_name_a_replys_post() {
    let now = 1_000_000_000_000i64;
    let v = json!({ "messages": [
        // The newest record: due, no preview or sender (reminderDue).
        as_text("2", "2026-11-30T10:00:00Z", json!({
            "sourceThreadId": "19:c@thread.tacv2", "sourceMessageId": 300, "sourceReplyChainId": 250}),
            json!({"duedate": now - 1000, "isRead": false})),
        // The older record fills in what it left out, the post's line too.
        as_text("1", "2026-11-30T09:00:00Z", reply_in("19:c@thread.tacv2", 300, 250),
            json!({"duedate": now - 1000})),
        // No thread: not a reminder.
        as_text("3", "2026-11-30T08:00:00Z", json!({"sourceMessageId": 9}), json!({"duedate": now})),
    ]});
    let r = reminders_from(&v, now);
    assert_eq!(r.len(), 1);
    let item = &r[0].item;
    assert_eq!(r[0].stream_id, "2");
    assert!(item.channel && item.unread);
    assert!(r[0].is_due);
    assert_eq!(item.sender, "OST Test 2");
    assert_eq!(item.preview, "see the plan");
    assert_eq!(
        (item.parent_subject.as_str(), item.parent_preview.as_str()),
        ("Release", "plan v2")
    );
}
