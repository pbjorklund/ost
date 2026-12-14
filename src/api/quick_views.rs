//! Quick views ▸ Followed threads and Saved, as Teams fills them: from your
//! `48:threads` and `48:saved` system conversations (checked on winpc,
//! 2026-11-09). Each holds activity records naming the source chat or
//! channel message; the newest record per thread (or per message) wins,
//! and a saved message counts until an "unSaved" record follows it.

use anyhow::Result;

use super::client::TeamsClient;

/// A row of Followed threads or Saved.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct QuickItem {
    /// The chat or channel.
    pub thread_id: String,
    /// The message (Saved) or the thread's newest reply (Followed threads).
    pub message_id: String,
    /// The thread's root post.
    pub reply_chain: String,
    /// The chat's topic, or the team's name for a channel.
    pub topic: String,
    pub channel: bool,
    pub sender: String,
    pub sender_mri: String,
    pub preview: String,
    /// Followed threads: the root post's preview and the reply count.
    pub parent_preview: String,
    /// Followed threads: the root post's subject (Teams' row shows it in
    /// place of the preview when it has one).
    pub parent_subject: String,
    /// Followed threads: the glyph before the root post's line, as Teams'
    /// thread slice (`getMessageType`): "deleted" (a deleted post) or
    /// "meeting" (a channel meeting's post); empty otherwise.
    pub parent_icon: String,
    pub replies: u64,
    pub time: String,
    pub unread: bool,
}

fn items_from(v: &serde_json::Value, saved: bool) -> Vec<QuickItem> {
    let mut seen = std::collections::HashSet::new();
    let mut msgs: Vec<&serde_json::Value> =
        v["messages"].as_array().into_iter().flatten().collect();
    msgs.sort_by(|a, b| {
        b["originalarrivaltime"]
            .as_str()
            .cmp(&a["originalarrivaltime"].as_str())
    });
    let mut out = Vec::new();
    for m in msgs {
        let a = &m["properties"]["activity"];
        let s = |k: &str| a[k].as_str().unwrap_or_default().to_string();
        let n = |k: &str| {
            a[k].as_i64()
                .map(|x| x.to_string())
                .or_else(|| a[k].as_str().map(str::to_string))
                .unwrap_or_default()
        };
        let thread = s("sourceThreadId");
        let key = if saved {
            format!("{thread}|{}", n("sourceMessageId"))
        } else {
            format!("{thread}|{}", n("sourceReplyChainId"))
        };
        if thread.is_empty() || !seen.insert(key) {
            continue;
        }
        // A deleted thread's newest record (activityReason "deleted", with
        // deleteActivityTimestamp and no preview): Teams drops the thread.
        if !saved && (s("activityReason") == "deleted" || !a["deleteActivityTimestamp"].is_null()) {
            continue;
        }
        if saved && s("activitySubtype") != "saved" {
            continue;
        }
        let ctx = &a["activityContext"];
        let c = |k: &str| ctx[k].as_str().unwrap_or_default().to_string();
        // A record for the root post itself carries no parent: Teams uses
        // the message's own preview, with no subject or glyph.
        let root = !saved && n("sourceMessageId") == n("sourceReplyChainId");
        let parent_icon = if root {
            String::new()
        } else if c("parentMessagePreviewTemplateOption").eq_ignore_ascii_case("deleted") {
            "deleted".to_string()
        } else if c("parentMessageType").eq_ignore_ascii_case("meeting") {
            "meeting".to_string()
        } else {
            String::new()
        };
        out.push(QuickItem {
            channel: thread.ends_with("@thread.tacv2") || s("sourceThreadType") == "space",
            thread_id: thread,
            message_id: n("sourceMessageId"),
            reply_chain: n("sourceReplyChainId"),
            topic: s("sourceThreadTopic"),
            sender: s("sourceUserImDisplayName"),
            sender_mri: s("sourceUserId"),
            preview: s("messagePreview"),
            parent_preview: if root {
                s("messagePreview")
            } else {
                c("parentMessagePreview")
            },
            parent_subject: if root {
                String::new()
            } else {
                c("parentMessageSubject")
            },
            parent_icon,
            replies: ctx["repliesCount"]
                .as_str()
                .and_then(|r| r.parse().ok())
                .or_else(|| ctx["repliesCount"].as_u64())
                .unwrap_or(0),
            time: m["originalarrivaltime"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            unread: m["properties"]["isread"].as_bool() == Some(false)
                || m["properties"]["isread"].as_str() == Some("false"),
        });
    }
    out
}

pub fn saved_from(v: &serde_json::Value) -> Vec<QuickItem> {
    items_from(v, true)
}

pub fn followed_from(v: &serde_json::Value) -> Vec<QuickItem> {
    items_from(v, false)
}

/// A row of Quick views ▸ Mentions (Teams' Activities_Mentions slice over
/// your `48:mentions` stream, seen on Teams web as ost-test1 2026-11-30):
/// the message that @mentioned you, its record's own read state and
/// whether you saved it.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct MentionItem {
    #[serde(flatten)]
    pub item: QuickItem,
    /// The record in `48:mentions` (its `isread` is the row's read state).
    pub record_id: String,
    /// The record's `issaved`.
    pub saved: bool,
}

/// Your mentions from `48:mentions`, newest first, one per message. A
/// record is unread until its `isread` is "true" (a new one has none;
/// Teams' Mark as unread writes "false").
pub fn mentions_from(v: &serde_json::Value) -> Vec<MentionItem> {
    let mut msgs: Vec<&serde_json::Value> =
        v["messages"].as_array().into_iter().flatten().collect();
    msgs.sort_by(|a, b| {
        b["originalarrivaltime"]
            .as_str()
            .cmp(&a["originalarrivaltime"].as_str())
    });
    let truthy = |x: &serde_json::Value| x.as_bool() == Some(true) || x.as_str() == Some("true");
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for m in msgs {
        let p = &m["properties"];
        let a = if p["activity"].is_string() {
            serde_json::from_str(p["activity"].as_str().unwrap_or_default()).unwrap_or_default()
        } else {
            p["activity"].clone()
        };
        let text = |k: &str| {
            a[k].as_str()
                .map(str::to_string)
                .or_else(|| a[k].as_i64().map(|n| n.to_string()))
                .unwrap_or_default()
        };
        let thread = text("sourceThreadId");
        // (The newest record of a message wins, a deletion too: older
        // copies of a deleted mention stay out.)
        if thread.is_empty() || !seen.insert(format!("{thread}|{}", text("sourceMessageId"))) {
            continue;
        }
        if text("activityReason") == "deleted" || !a["deleteActivityTimestamp"].is_null() {
            continue;
        }
        let mut item = QuickItem {
            channel: thread.ends_with("@thread.tacv2") || text("sourceThreadType") == "space",
            thread_id: thread,
            message_id: text("sourceMessageId"),
            reply_chain: text("sourceReplyChainId"),
            topic: text("sourceThreadTopic"),
            sender: text("sourceUserImDisplayName"),
            sender_mri: text("sourceUserId"),
            preview: text("messagePreview"),
            time: m["originalarrivaltime"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            unread: !truthy(&p["isread"]),
            ..Default::default()
        };
        if !item.root_post() {
            item.parent_subject = ctx_text(&a, "parentMessageSubject");
            item.parent_preview = ctx_text(&a, "parentMessagePreview");
        }
        out.push(MentionItem {
            item,
            record_id: m["id"].as_str().unwrap_or_default().to_string(),
            saved: truthy(&p["issaved"]),
        });
    }
    out
}

/// Your mentions (Quick views ▸ Mentions), newest first.
pub async fn mentions(client: &TeamsClient) -> Result<Vec<MentionItem>> {
    Ok(mentions_from(&read(client, "48:mentions").await?))
}

/// The other way round (Teams' toggleActivityRead fans out to its slices):
/// an Activity mention opened or marked read marks its `48:mentions`
/// record read too, when that one is still unread. True when it changed.
pub async fn mark_mention_read_for(
    client: &TeamsClient,
    thread_id: &str,
    message_id: &str,
) -> Result<bool> {
    let v = read(client, "48:mentions").await?;
    let Some(m) = mentions_from(&v)
        .into_iter()
        .find(|m| m.item.thread_id == thread_id && m.item.message_id == message_id)
    else {
        return Ok(false);
    };
    if !m.item.unread {
        return Ok(false);
    }
    set_mention_read(client, &m.record_id, "", true).await?;
    Ok(true)
}

/// Mark a mention read (opening it) or unread (its More options ▸ Mark as
/// unread), as Teams does: the record's `isread` in `48:mentions`, and the
/// same mention's Activity record (`activity_id`, when known), which Teams
/// keeps in step.
pub async fn set_mention_read(
    client: &TeamsClient,
    record_id: &str,
    activity_id: &str,
    read: bool,
) -> Result<()> {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    if !digits(record_id) || !(activity_id.is_empty() || digits(activity_id)) {
        anyhow::bail!("Not a message id");
    }
    let body = serde_json::json!({ "isread": if read { "true" } else { "false" } });
    let mut targets = vec![("48:mentions".to_string(), record_id)];
    if !activity_id.is_empty()
        && let Some(feed) = super::activity::feed_conversation(client)
    {
        targets.push((feed, activity_id));
    }
    for (conv, id) in targets {
        let url = format!(
            "{}/v1/users/ME/conversations/{}/messages/{}/properties?name=isread",
            client.chat_service_url(),
            super::path_segment(&conv),
            super::path_segment(id)
        );
        client
            .chat_request(reqwest::Method::PUT, &url, &body)
            .await?;
    }
    Ok(())
}

/// A row of Chat ▸ Reminders (Teams' RemindersSliceManager over your
/// `48:reminders` stream): the message the reminder is on, its due time
/// and, once done, when it was completed.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct ReminderItem {
    #[serde(flatten)]
    pub item: QuickItem,
    /// The stream message (the slice item's id).
    pub stream_id: String,
    /// Due time, ms since the epoch.
    pub due: i64,
    /// Completed at (ms; 0 while open).
    pub completed: i64,
    /// Due: the service marked it (`isdue`) or its time has come.
    pub is_due: bool,
    /// Its due record asks for a banner (activityContext.displayBanner).
    pub banner: bool,
    /// You saved its message (the row's More options offers Unsave this
    /// message): read from the conversation's reply-chain metadata.
    pub saved: bool,
}

impl QuickItem {
    /// The item is a channel post itself (or a chat message): its message
    /// is its reply chain's root.
    pub fn root_post(&self) -> bool {
        self.reply_chain.is_empty() || self.reply_chain == self.message_id
    }
}

/// A text field of a stream record's activityContext (an object, or the
/// JSON text of one).
fn ctx_text(activity: &serde_json::Value, key: &str) -> String {
    let ctx = &activity["activityContext"];
    let parsed;
    let ctx = match ctx.as_str() {
        Some(s) => {
            parsed = serde_json::from_str::<serde_json::Value>(s).unwrap_or_default();
            &parsed
        }
        None => ctx,
    };
    ctx[key].as_str().unwrap_or_default().to_string()
}

/// Your reminders from `48:reminders` (Teams' nF.isMessageValid and
/// cF.toMetadata): `duedate` must be a number; `isReminderDeleted` (true
/// or "true") drops the item; `completeddate` ends it. The service posts a
/// record per change (newReminder, editReminder, then reminderDue, which
/// carries no preview or sender name; seen for OST Test 3, 2026-11-27):
/// one item per source message, the newest record's state, with what it
/// leaves out taken from the older ones. Completed items older than
/// 7 days are gone (remindersMaxCompletedRetentionInDays). Open items
/// come first, soonest due at the top, then completed ones, the latest
/// first.
pub fn reminders_from(v: &serde_json::Value, now_ms: i64) -> Vec<ReminderItem> {
    const WEEK_MS: i64 = 7 * 24 * 3600 * 1000;
    let mut msgs: Vec<&serde_json::Value> =
        v["messages"].as_array().into_iter().flatten().collect();
    msgs.sort_by(|a, b| {
        b["originalarrivaltime"]
            .as_str()
            .cmp(&a["originalarrivaltime"].as_str())
    });
    let num = |x: &serde_json::Value| {
        x.as_i64()
            .or_else(|| x.as_f64().map(|f| f as i64))
            .or_else(|| x.as_str().and_then(|s| s.parse().ok()))
    };
    let truthy = |x: &serde_json::Value| x.as_bool() == Some(true) || x.as_str() == Some("true");
    // Each source message's item in `out` (None: its newest record
    // dropped it).
    let mut seen: std::collections::HashMap<String, Option<usize>> = Default::default();
    let mut out: Vec<ReminderItem> = Vec::new();
    for m in msgs {
        let p = &m["properties"];
        let a = if p["activity"].is_string() {
            serde_json::from_str(p["activity"].as_str().unwrap_or_default()).unwrap_or_default()
        } else {
            p["activity"].clone()
        };
        let text = |k: &str| {
            a[k].as_str()
                .map(str::to_string)
                .or_else(|| a[k].as_i64().map(|n| n.to_string()))
                .unwrap_or_default()
        };
        let thread = text("sourceThreadId");
        if thread.is_empty() {
            continue;
        }
        let key = format!("{thread}|{}", text("sourceMessageId"));
        if let Some(at) = seen.get(&key) {
            // An older record: only what the newer one left out.
            if let Some(r) = at.and_then(|i| out.get_mut(i)) {
                let fill = |f: &mut String, v: String| {
                    if f.is_empty() {
                        *f = v;
                    }
                };
                fill(&mut r.item.sender, text("sourceUserImDisplayName"));
                fill(&mut r.item.sender_mri, text("sourceUserId"));
                fill(&mut r.item.preview, text("messagePreview"));
                fill(&mut r.item.topic, text("sourceThreadTopic"));
                if !r.item.root_post() {
                    fill(
                        &mut r.item.parent_subject,
                        ctx_text(&a, "parentMessageSubject"),
                    );
                    fill(
                        &mut r.item.parent_preview,
                        ctx_text(&a, "parentMessagePreview"),
                    );
                }
            }
            continue;
        }
        let completed = num(&p["completeddate"]).unwrap_or(0).max(0);
        let due = num(&p["duedate"]).filter(|d| *d > 0);
        // Removed: the service rewrites the newest record as a deletion
        // (activityReason "deleted", activitySubtype deleteReminder, with
        // deleteActivityTimestamp; seen 2026-11-27); Teams' own soft
        // delete is isReminderDeleted.
        let removed = text("activityReason") == "deleted"
            || text("activitySubtype") == "deleteReminder"
            || !a["deleteActivityTimestamp"].is_null();
        if truthy(&p["isReminderDeleted"])
            || removed
            || due.is_none()
            || (completed > 0 && now_ms - completed > WEEK_MS)
        {
            seen.insert(key, None);
            continue;
        }
        let due = due.unwrap_or_default();
        seen.insert(key, Some(out.len()));
        let mut item = QuickItem {
            channel: thread.ends_with("@thread.tacv2") || text("sourceThreadType") == "space",
            thread_id: thread,
            message_id: text("sourceMessageId"),
            reply_chain: text("sourceReplyChainId"),
            topic: text("sourceThreadTopic"),
            sender: text("sourceUserImDisplayName"),
            sender_mri: text("sourceUserId"),
            preview: text("messagePreview"),
            time: m["originalarrivaltime"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            unread: !truthy(&p["isRead"]) && p["isRead"].as_bool() == Some(false),
            ..Default::default()
        };
        // A reply's row names its post (Teams' slice item rootMessage: the
        // record's parentMessageSubject, else parentMessagePreview); a post's
        // own row has no such line.
        if !item.root_post() {
            item.parent_subject = ctx_text(&a, "parentMessageSubject");
            item.parent_preview = ctx_text(&a, "parentMessagePreview");
        }
        out.push(ReminderItem {
            item,
            stream_id: m["id"].as_str().unwrap_or_default().to_string(),
            due,
            completed,
            is_due: completed == 0 && (truthy(&p["isdue"]) || due <= now_ms),
            banner: a["activityContext"]["displayBanner"].as_str() != Some("false"),
            saved: false,
        });
    }
    out.sort_by(|a, b| match (a.completed > 0, b.completed > 0) {
        (false, false) => a.due.cmp(&b.due),
        (true, true) => b.completed.cmp(&a.completed),
        (a_done, _) => a_done.cmp(&!a_done),
    });
    out
}

/// Every record of your `48:reminders` stream, newest first, and whether
/// that was the whole stream. Each set, edit and due event is a record, so
/// it is read page by page (its `_metadata.backwardLink`), up to 10 pages
/// of 100: room for Teams' 200 open reminders and their changes.
pub async fn reminder_records(client: &TeamsClient) -> Result<(Vec<serde_json::Value>, bool)> {
    let mut v = read(client, "48:reminders").await?;
    let mut all: Vec<serde_json::Value> = v["messages"].as_array().cloned().unwrap_or_default();
    let mut whole = false;
    for _ in 0..10 {
        let back = v
            .pointer("/_metadata/backwardLink")
            .and_then(|l| l.as_str())
            .unwrap_or_default()
            .to_string();
        let page = v["messages"].as_array().map_or(0, |m| m.len());
        if back.is_empty() || page < 100 {
            whole = true;
            break;
        }
        let url = if back.contains("pageSize=") {
            back
        } else {
            format!("{back}&pageSize=100")
        };
        v = client.chat_get(&url).await?.json().await?;
        all.extend(v["messages"].as_array().cloned().unwrap_or_default());
    }
    Ok((all, whole))
}

/// Your reminders (Chat ▸ Reminders), and whether the whole stream was
/// read. Each item says whether you saved its message (Teams' row menu
/// reads the message's userHasSaved): one reply-chain metadata read per
/// conversation; one that fails leaves its items unsaved.
pub async fn reminders(client: &TeamsClient, now_ms: i64) -> Result<(Vec<ReminderItem>, bool)> {
    let (all, whole) = reminder_records(client).await?;
    let mut items = reminders_from(&serde_json::json!({ "messages": all }), now_ms);
    let mut threads: Vec<String> = items.iter().map(|r| r.item.thread_id.clone()).collect();
    threads.sort();
    threads.dedup();
    let reads = futures::future::join_all(
        threads
            .iter()
            .map(|t| super::msgactions::rc_metadata(client, t)),
    )
    .await;
    let saved: std::collections::HashMap<&str, std::collections::HashSet<String>> = threads
        .iter()
        .zip(reads)
        .filter_map(|(t, r)| r.ok().map(|(s, ..)| (t.as_str(), s)))
        .collect();
    mark_saved(&mut items, &saved);
    Ok((items, whole))
}

/// Mark the reminders whose message is among its conversation's saved ids.
pub fn mark_saved(
    items: &mut [ReminderItem],
    saved: &std::collections::HashMap<&str, std::collections::HashSet<String>>,
) {
    for r in items.iter_mut() {
        r.saved = saved
            .get(r.item.thread_id.as_str())
            .is_some_and(|s| s.contains(&r.item.message_id));
    }
}

async fn read(client: &TeamsClient, conv: &str) -> Result<serde_json::Value> {
    let url = format!(
        "{}/v1/users/ME/conversations/{conv}/messages?view=msnp24Equivalent&pageSize=100",
        client.chat_service_url()
    );
    match client.chat_get(&url).await {
        Ok(r) => Ok(r.json().await?),
        // Someone who has never saved (or followed) anything has no such
        // stream yet: the chat service answers 404, and the list is empty.
        Err(e) if is_missing(&e) => Ok(serde_json::json!({ "messages": [] })),
        Err(e) => Err(e),
    }
}

fn is_missing(e: &anyhow::Error) -> bool {
    format!("{e:#}").contains("HTTP 404")
}

/// Saved messages, newest first.
pub async fn saved(client: &TeamsClient) -> Result<Vec<QuickItem>> {
    Ok(saved_from(&read(client, "48:saved").await?))
}

/// Threads you follow, by newest activity.
pub async fn followed(client: &TeamsClient) -> Result<Vec<QuickItem>> {
    Ok(followed_from(&read(client, "48:threads").await?))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn mentions_read_like_teams() {
        // Records as 48:mentions served them for ost-test1 on 2026-11-30.
        let rec = |id: &str, t: &str, thread: &str, msg: i64, props: serde_json::Value| {
            let mut p = props;
            p["activity"] = serde_json::json!({
                "activityType": "mentions", "activitySubtype": "mention",
                "sourceThreadId": thread, "sourceMessageId": msg, "sourceReplyChainId": msg,
                "sourceUserImDisplayName": "OST Test 2", "sourceUserId": "8:orgid:b",
                "sourceThreadTopic": if thread.ends_with("@thread.v2") { "Release planning" } else { "" },
                "messagePreview": "OST Test 1 can you confirm",
            });
            serde_json::json!({ "id": id, "originalarrivaltime": t, "properties": p })
        };
        let v = serde_json::json!({ "messages": [
            rec("1", "2026-11-25T21:07:02.8190000Z", "19:x@thread.v2", 100, serde_json::json!({ "isread": "true", "issaved": false })),
            rec("2", "2026-11-30T08:20:26.5840000Z", "19:a_b@unq.gbl.spaces", 200, serde_json::json!({ "issaved": false })),
            rec("3", "2026-11-29T08:20:26.5840000Z", "19:a_b@unq.gbl.spaces", 150, serde_json::json!({ "isread": "false", "issaved": "true" })),
            // (an older copy of the same mention)
            rec("4", "2026-11-25T21:07:01.0000000Z", "19:x@thread.v2", 100, serde_json::json!({})),
            // A deleted mention: its newest record is the deletion.
            serde_json::json!({ "id": "5", "originalarrivaltime": "2026-11-28T00:00:00.0000000Z", "properties": { "activity": {
                "sourceThreadId": "19:a_b@unq.gbl.spaces", "sourceMessageId": 120, "activityReason": "deleted",
                "deleteActivityTimestamp": "2026-11-28T00:00:00Z" } } }),
            rec("6", "2026-11-27T00:00:00.0000000Z", "19:a_b@unq.gbl.spaces", 120, serde_json::json!({})),
        ]});
        let m = mentions_from(&v);
        assert_eq!(
            m.iter().map(|i| i.record_id.as_str()).collect::<Vec<_>>(),
            ["2", "3", "1"]
        );
        // No isread yet, or Mark as unread's "false": unread.
        assert!(m[0].item.unread && m[1].item.unread && !m[2].item.unread);
        assert!(!m[0].saved && m[1].saved);
        assert_eq!(m[2].item.topic, "Release planning");
        assert_eq!(m[0].item.message_id, "200");
        assert!(!m[0].item.channel);
        let json = serde_json::to_value(&m[0]).unwrap();
        assert_eq!(json["record_id"], "2");
        assert_eq!(json["thread_id"], "19:a_b@unq.gbl.spaces");
    }

    #[test]
    fn reminders_read_like_teams() {
        let now = 1_000_000_000_000i64;
        let rec = |id: &str, t: &str, msg: i64, props: serde_json::Value| {
            let mut p = props;
            p["activity"] = serde_json::json!({
                "sourceThreadId": "19:a@unq.gbl.spaces", "sourceMessageId": msg,
                "sourceUserImDisplayName": "OST Test 3", "sourceUserId": "8:orgid:x",
                "messagePreview": format!("m{msg}"), "activitySubtype": "newReminder"
            });
            serde_json::json!({ "id": id, "originalarrivaltime": t, "properties": p })
        };
        let v = serde_json::json!({ "messages": [
            // Edited later: the newest record wins.
            rec("1", "2026-11-27T10:00:00Z", 11, serde_json::json!({ "duedate": now + 10 })),
            rec("2", "2026-11-27T11:00:00Z", 11, serde_json::json!({ "duedate": now + 5000 })),
            // Due (its time has come), and one flagged due.
            rec("3", "2026-11-27T10:00:00Z", 12, serde_json::json!({ "duedate": now - 5 })),
            rec("4", "2026-11-27T10:00:00Z", 13, serde_json::json!({ "duedate": now + 9, "isdue": true })),
            // Deleted, a duedate that isn't a number, an old completion.
            rec("5", "2026-11-27T10:00:00Z", 14, serde_json::json!({ "duedate": now, "isReminderDeleted": "true" })),
            rec("6", "2026-11-27T10:00:00Z", 15, serde_json::json!({ "duedate": "x" })),
            rec("7", "2026-11-27T10:00:00Z", 16, serde_json::json!({ "duedate": now - 9, "completeddate": now - 8 * 86_400_000 })),
            rec("8", "2026-11-27T10:00:00Z", 17, serde_json::json!({ "duedate": now - 9, "completeddate": now - 60_000 })),
        ]});
        let r = reminders_from(&v, now);
        let ids: Vec<&str> = r.iter().map(|x| x.item.message_id.as_str()).collect();
        assert_eq!(ids, ["12", "13", "11", "17"]);
        assert_eq!(r[2].due, now + 5000);
        assert!(r[0].is_due && r[1].is_due && !r[2].is_due && !r[3].is_due);
        assert_eq!(r[3].completed, now - 60_000);
        assert_eq!(r[0].item.sender, "OST Test 3");
        assert_eq!(r[0].stream_id, "3");

        // The due record (no preview, no name) over the newReminder one.
        let mut due = rec(
            "9",
            "2026-11-27T12:00:00Z",
            20,
            serde_json::json!({ "duedate": now - 1, "isdue": true }),
        );
        due["properties"]["activity"]["messagePreview"] = serde_json::json!("");
        due["properties"]["activity"]["sourceUserImDisplayName"] = serde_json::Value::Null;
        due["properties"]["activity"]["activityContext"] =
            serde_json::json!({ "displayBanner": "true" });
        let set = rec(
            "8",
            "2026-11-27T11:59:58Z",
            20,
            serde_json::json!({ "duedate": now - 1, "isdue": false }),
        );
        let r = reminders_from(&serde_json::json!({ "messages": [set, due] }), now);
        assert_eq!(r.len(), 1);
        assert!(r[0].is_due && r[0].banner);
        assert_eq!(r[0].stream_id, "9");
        assert_eq!(r[0].item.sender, "OST Test 3");
        assert_eq!(r[0].item.preview, "m20");

        // Removed: the newest record says so, and the older ones don't
        // bring it back.
        let mut gone = rec(
            "10",
            "2026-11-27T12:05:00Z",
            20,
            serde_json::json!({ "duedate": now - 1, "isdue": false }),
        );
        gone["properties"]["activity"]["activityReason"] = serde_json::json!("deleted");
        gone["properties"]["activity"]["activitySubtype"] = serde_json::json!("deleteReminder");
        let set = rec(
            "8",
            "2026-11-27T11:59:58Z",
            20,
            serde_json::json!({ "duedate": now - 1 }),
        );
        assert!(reminders_from(&serde_json::json!({ "messages": [set, gone] }), now).is_empty());
    }

    #[test]
    fn channel_reminders_name_the_post_of_a_reply() {
        let now = 1_000_000_000_000i64;
        let rec = |id: &str, t: &str, msg: i64, chain: i64, ctx: serde_json::Value| {
            serde_json::json!({ "id": id, "originalarrivaltime": t, "properties": {
                "duedate": now + 60_000,
                "activity": {
                    "sourceThreadId": "19:c@thread.tacv2", "sourceMessageId": msg,
                    "sourceReplyChainId": chain, "sourceUserImDisplayName": "OST Test 1",
                    "sourceUserId": "8:orgid:1", "messagePreview": format!("m{msg}"),
                    "sourceThreadTopic": "OST Test Team", "activityContext": ctx
                }
            }})
        };
        let v = serde_json::json!({ "messages": [
            // A post: no line for its post.
            rec("1", "2026-11-27T10:00:00Z", 100, 100, serde_json::json!({ "parentMessageSubject": "x" })),
            // A reply, its post's subject (activityContext may be JSON text).
            rec("2", "2026-11-27T10:00:01Z", 101, 100, serde_json::json!(
                r#"{"parentMessageSubject":"0.3 release checklist","parentMessagePreview":"Here's what's left"}"#)),
            // A reply under a post with no subject: its preview.
            rec("3", "2026-11-27T10:00:02Z", 201, 200, serde_json::json!({ "parentMessagePreview": "a post" })),
        ]});
        let r = reminders_from(&v, now);
        let by = |id: &str| r.iter().find(|x| x.item.message_id == id).unwrap();
        assert!(by("100").item.channel && by("100").item.root_post());
        assert_eq!(by("100").item.parent_subject, "");
        assert_eq!(by("101").item.parent_subject, "0.3 release checklist");
        assert_eq!(by("101").item.parent_preview, "Here's what's left");
        assert_eq!(by("201").item.parent_subject, "");
        assert_eq!(by("201").item.parent_preview, "a post");

        // The due record leaves the post out; the older one has it.
        let mut due = rec(
            "5",
            "2026-11-27T12:00:00Z",
            101,
            100,
            serde_json::Value::Null,
        );
        due["properties"]["isdue"] = serde_json::json!(true);
        let set = rec(
            "4",
            "2026-11-27T11:00:00Z",
            101,
            100,
            serde_json::json!({ "parentMessageSubject": "s" }),
        );
        let r = reminders_from(&serde_json::json!({ "messages": [set, due] }), now);
        assert_eq!(r[0].stream_id, "5");
        assert_eq!(r[0].item.parent_subject, "s");
    }

    fn rec(
        time: &str,
        sub: &str,
        thread: &str,
        msg: i64,
        chain: i64,
        preview: &str,
    ) -> serde_json::Value {
        serde_json::json!({"originalarrivaltime": time, "properties": {"isread": true, "activity": {
            "activitySubtype": sub, "sourceThreadId": thread, "sourceMessageId": msg, "sourceReplyChainId": chain,
            "sourceUserImDisplayName": "Randy Northrup", "sourceUserId": "8:orgid:x", "messagePreview": preview,
            "sourceThreadTopic": "OST group test", "sourceThreadType": "chat",
            "activityContext": {"repliesCount": "3", "parentMessagePreview": "root"}}}})
    }

    #[test]
    fn a_missing_stream_reads_as_empty() {
        assert!(is_missing(&anyhow::anyhow!(
            "HTTP 404 for https://amer.ng.msg.teams.microsoft.com/v1/users/ME/conversations/48:saved/messages: {{}}"
        )));
        assert!(!is_missing(&anyhow::anyhow!("HTTP 500 for https://x")));
        assert!(saved_from(&serde_json::json!({ "messages": [] })).is_empty());
    }

    #[test]
    fn saved_keeps_the_newest_record_per_message() {
        // OST group test as Teams had it: one message unsaved, one saved.
        let v = serde_json::json!({"messages": [
            rec("2026-11-07T09:04:58Z", "unSaved", "19:a@thread.v2", 1794039440533, 1794039440533, ""),
            rec("2026-11-07T09:14:55Z", "saved", "19:a@thread.v2", 1794032815852, 1794032815852, "OST test 43: typing clears on send"),
            rec("2026-11-07T09:00:00Z", "saved", "19:a@thread.v2", 1794039440533, 1794039440533, "was saved"),
        ]});
        let s = saved_from(&v);
        assert_eq!(s.len(), 1);
        assert_eq!(
            (
                s[0].preview.as_str(),
                s[0].message_id.as_str(),
                s[0].channel
            ),
            ("OST test 43: typing clears on send", "1794032815852", false)
        );
    }

    #[test]
    fn followed_has_one_row_per_thread() {
        let v = serde_json::json!({"messages": [
            rec("2026-11-05T18:58:54Z", "reply", "19:c@thread.tacv2", 1794244337587, 1793889784763, "71"),
            rec("2026-11-09T17:47:10Z", "reply", "19:c@thread.tacv2", 1794246428605, 1794245518435, "72"),
            rec("2026-11-04T10:00:00Z", "reply", "19:c@thread.tacv2", 1, 1793889784763, "older"),
        ]});
        let f = followed_from(&v);
        assert_eq!(
            f.iter().map(|i| i.preview.as_str()).collect::<Vec<_>>(),
            vec!["72", "71"]
        );
        assert!(f[0].channel);
        assert_eq!((f[0].replies, f[0].parent_preview.as_str()), (3, "root"));
    }

    #[test]
    fn followed_marks_meeting_and_deleted_roots() {
        let mut meeting = rec(
            "2026-11-24T18:00:00Z",
            "reply",
            "19:c@thread.tacv2",
            2,
            1,
            "reply",
        );
        let ctx = &mut meeting["properties"]["activity"]["activityContext"];
        ctx["parentMessageType"] = "Meeting".into();
        ctx["parentMessageSubject"] = "OST TEST 272 channel meeting".into();
        let mut deleted = rec(
            "2026-11-24T17:00:00Z",
            "reply",
            "19:c@thread.tacv2",
            4,
            3,
            "reply",
        );
        deleted["properties"]["activity"]["activityContext"]["parentMessagePreviewTemplateOption"] =
            "deleted".into();
        let root = rec(
            "2026-11-24T16:00:00Z",
            "reply",
            "19:c@thread.tacv2",
            5,
            5,
            "the post",
        );
        let f = followed_from(&serde_json::json!({"messages": [meeting, deleted, root]}));
        let got: Vec<_> = f
            .iter()
            .map(|i| {
                (
                    i.parent_icon.as_str(),
                    i.parent_subject.as_str(),
                    i.parent_preview.as_str(),
                )
            })
            .collect();
        assert_eq!(
            got,
            vec![
                ("meeting", "OST TEST 272 channel meeting", "root"),
                ("deleted", "", "root"),
                ("", "", "the post")
            ]
        );
    }

    #[test]
    fn followed_drops_deleted_threads() {
        // As 48:threads had "OST TEST 272 channel meeting" once its post was
        // deleted: a "deleted" record newer than the thread's reply.
        let reply = rec(
            "2026-11-24T10:04:00Z",
            "reply",
            "19:c@thread.tacv2",
            2,
            1,
            "reply",
        );
        let deleted = serde_json::json!({"originalarrivaltime": "2026-11-24T10:04:47.573Z", "properties": {"isread": true, "activity": {
            "activityReason": "deleted", "activityType": "threads", "deleteActivityTimestamp": 1795518032624_i64,
            "sourceMessageId": 1, "sourceReplyChainId": 1, "sourceThreadId": "19:c@thread.tacv2", "sourceThreadType": "topic",
            "activityContext": {"parentMessagePreviewTemplateOption": "deleted", "repliesCount": "0"}}}});
        let other = rec(
            "2026-11-17T12:41:16Z",
            "reply",
            "19:c@thread.tacv2",
            4,
            3,
            "kept",
        );
        let f = followed_from(&serde_json::json!({"messages": [reply, deleted, other]}));
        assert_eq!(
            f.iter().map(|i| i.preview.as_str()).collect::<Vec<_>>(),
            vec!["kept"]
        );
    }

    #[test]
    fn reminders_marked_saved_by_their_conversation() {
        let item = |thread: &str, id: &str| ReminderItem {
            item: QuickItem {
                thread_id: thread.into(),
                message_id: id.into(),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut items = vec![
            item("19:a@thread.v2", "1"),
            item("19:a@thread.v2", "2"),
            item("19:b@thread.tacv2", "1"),
        ];
        let mut saved = std::collections::HashMap::new();
        saved.insert(
            "19:a@thread.v2",
            ["1".to_string()]
                .into_iter()
                .collect::<std::collections::HashSet<_>>(),
        );
        mark_saved(&mut items, &saved);
        assert_eq!(
            items.iter().map(|r| r.saved).collect::<Vec<_>>(),
            vec![true, false, false]
        );
    }
}

#[cfg(test)]
#[path = "quick_views_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "quick_views_records_tests.rs"]
mod records_tests;
