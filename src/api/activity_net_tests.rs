//! The Activity feed against the local test server (src/test_support.rs).

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};
use serde_json::json;

const CHAT: &str = "https://amer.ng.msg.teams.microsoft.com";
const MT: &str = "https://teams.microsoft.com/api/mt/amer";

fn msg(id: &str, activity: serde_json::Value, read: bool) -> serde_json::Value {
    json!({"id": id, "properties": {"activity": activity.to_string(), "isread": read}})
}

fn mock_login(server: &MockServer) {
    server.json(
        "POST",
        "https://login.microsoftonline.com/",
        200,
        json!({"access_token": "test-minted", "token_type": "Bearer", "expires_in": 3600}),
    );
}

/// A time `hours` ago: the feed keeps only Teams' 30 days.
fn ago(hours: i64) -> String {
    // (One "now" for the whole run: equal times stay equal, in order.)
    static NOW: std::sync::OnceLock<jiff::Timestamp> = std::sync::OnceLock::new();
    (*NOW.get_or_init(jiff::Timestamp::now) - jiff::SignedDuration::from_hours(hours)).to_string()
}

fn feed_url() -> String {
    format!("{CHAT}/v1/users/ME/conversations/48:notifications/messages")
}

#[tokio::test]
async fn the_work_feed_names_channels_from_their_threads() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chan = "19:actfeedchan@thread.tacv2";
    server.json(
        "GET",
        &feed_url(),
        200,
        json!({"messages": [
            msg("100", json!({"activityType": "reactionInChat", "activitySubtype": "like",
                "activityTimestamp": ago(16 * 24), "sourceThreadType": "chat",
                "sourceThreadId": "19:x@unq.gbl.spaces", "sourceUserImDisplayName": "Ann"}), true),
            msg("101", json!({"activityType": "mention", "activitySubtype": "person",
                "activityTimestamp": ago(16 * 24 - 1), "sourceThreadType": "topic",
                "sourceThreadTopic": "Team From Activity", "sourceThreadId": chan,
                "sourceMessageId": "55", "sourceUserImDisplayName": "Bob"}), false)
        ]}),
    );
    let seg = "19%3Aactfeedchan%40thread.tacv2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg}"),
        200,
        json!({"threadProperties": {"threadType": "topic", "topic": "Design", "spaceThreadTopic": "OST Test Team"}}),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{seg}"),
        200,
        json!({"properties": {"threadType": "topic"}}),
    );
    let items = feed(&client, 20).await.unwrap();
    assert_eq!(items.len(), 2);
    // Newest first.
    assert_eq!(items[0].id, "101");
    assert_eq!(items[0].kind, "mention");
    assert!(items[0].unread);
    assert_eq!(
        (items[0].context.as_str(), items[0].channel.as_str()),
        ("OST Test Team", "Design")
    );
    assert_eq!(items[0].reply_chain, "55");
    assert_eq!(items[1].kind, "reaction");
    assert!(!items[1].unread);
    let sent = server.requests_to(&feed_url());
    assert_eq!(sent[0].query("pageSize").as_deref(), Some("20"));
    assert_eq!(sent[0].query("view").as_deref(), Some("msnp24Equivalent"));
    assert_eq!(
        sent[0].header("authentication"),
        Some("skypetoken=test-skype")
    );

    // A failing feed is an error.
    server.json("GET", &feed_url(), 503, json!({}));
    let e = feed(&client, 20).await.unwrap_err();
    assert!(format!("{e:#}").contains("HTTP 503"), "{e:#}");
}

#[tokio::test]
async fn a_channel_that_cant_be_read_is_unavailable() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chan = "19:actgonechan@thread.tacv2";
    server.json(
        "GET",
        &feed_url(),
        200,
        json!({"messages": [msg("200", json!({"activityType": "reply", "sourceThreadType": "space",
            "sourceThreadTopic": "Old Team", "sourceThreadId": chan, "sourceUserImDisplayName": "Cy",
            "activityTimestamp": ago(16 * 24 - 1)}), false)]}),
    );
    let seg = "19%3Aactgonechan%40thread.tacv2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg}"),
        404,
        json!({}),
    );
    server.json("GET", &format!("{CHAT}/v1/threads/{seg}"), 403, json!({}));
    let items = feed(&client, 5).await.unwrap();
    assert_eq!(items[0].context, "Unavailable conversation");
    assert!(items[0].channel.is_empty());
    // Gone is remembered: not asked again.
    assert_eq!(thread_facts(&client, chan).await, None);
    assert_eq!(
        server
            .requests_to(&format!("{CHAT}/v1/threads/{seg}"))
            .len(),
        1
    );
}

#[tokio::test]
async fn thread_facts_are_kept_unless_the_thread_didnt_answer() {
    let server = MockServer::start();
    let client = server.sign_in();
    // Your conversation can't be read, the thread can: its facts, kept.
    let a = "19:actfactsa@thread.v2";
    let seg_a = "19%3Aactfactsa%40thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_a}"),
        500,
        json!({}),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{seg_a}"),
        200,
        json!({"properties": {"topic": "Planning", "meetingChatType": "backroom"}}),
    );
    let f = thread_facts(&client, a).await.unwrap();
    assert_eq!(
        f,
        ThreadFacts {
            topic: "Planning".into(),
            team: String::new(),
            channel: String::new(),
            backroom: "meeting".into()
        }
    );
    assert_eq!(chat_place(&f), "Planning Group: Planning");
    assert_eq!(thread_facts(&client, a).await, Some(f));
    assert_eq!(
        server
            .requests_to(&format!("{CHAT}/v1/threads/{seg_a}"))
            .len(),
        1
    );

    // Neither answered: nothing known, and not asked again for a while
    // (TASK-0728: every refresh asked again).
    let b = "19:actfactsb@thread.v2";
    let seg_b = "19%3Aactfactsb%40thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_b}"),
        502,
        json!({}),
    );
    server.json("GET", &format!("{CHAT}/v1/threads/{seg_b}"), 500, json!({}));
    assert_eq!(thread_facts(&client, b).await, Some(ThreadFacts::default()));
    assert_eq!(thread_facts(&client, b).await, Some(ThreadFacts::default()));
    assert_eq!(
        server
            .requests_to(&format!("{CHAT}/v1/threads/{seg_b}"))
            .len(),
        1
    );

    // The conversation answered but the thread was throttled: the facts,
    // the topic from the conversation, kept meanwhile and not asked again
    // for a while.
    let c = "19:actfactsc@thread.v2";
    let seg_c = "19%3Aactfactsc%40thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_c}"),
        200,
        json!({"threadProperties": {"topic": "Chat C"}}),
    );
    server.json("GET", &format!("{CHAT}/v1/threads/{seg_c}"), 429, json!({}));
    let f = thread_facts(&client, c).await.unwrap();
    assert_eq!(f.topic, "Chat C");
    assert_eq!(thread_facts(&client, c).await.unwrap().topic, "Chat C");
    assert_eq!(
        server
            .requests_to(&format!("{CHAT}/v1/threads/{seg_c}"))
            .len(),
        1
    );

    // The conversation has no topic: the thread's, and its event backroom.
    let d = "19:actfactsd@thread.v2";
    let seg_d = "19%3Aactfactsd%40thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_d}"),
        200,
        json!({"threadProperties": {}}),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{seg_d}"),
        200,
        json!({"properties": {"topic": "Town hall", "meetingChatType": "backroom",
            "meeting": json!({"templateDetails": {"id": crate::calling::live_event::TOWNHALL_TEMPLATE}}).to_string()}}),
    );
    let f = thread_facts(&client, d).await.unwrap();
    assert_eq!(
        (f.topic.as_str(), f.backroom.as_str()),
        ("Town hall", "event")
    );
    assert_eq!(chat_place(&f), "Event Group Chat: Town hall");
}

/// An app's activity, as Planner's came (msGraph).
fn app_activity(
    app: &str,
    sub: &str,
    location: serde_json::Value,
    thread: &str,
) -> serde_json::Value {
    json!({"activityType": "msGraph", "activitySubtype": sub, "activityTimestamp": ago(15 * 24),
        "customTapAction": "https://tasks.office.com/x", "sourceThreadId": thread,
        "activityContext": json!({"teamsAppId": app, "iconUrl": "https://teams.microsoft.com/v2/evergreen-assets/apps/x.png",
            "templateParameters": json!({"task": "Ship it"}).to_string(),
            "location": location.to_string(),
            "attributedToActor": json!({"Id": "28:app", "DisplayName": "Planner"}).to_string()}).to_string()})
}

#[tokio::test]
async fn app_activities_are_worded_from_their_manifests() {
    let server = MockServer::start();
    let client = server.sign_in();
    mock_login(&server);
    let chat = "19:actappchat@thread.v2";
    let chan = "19:actappchan@thread.tacv2";
    server.json(
        "GET",
        &feed_url(),
        200,
        json!({"messages": [
            msg("1", app_activity("ACT-APP-1", "taskAssigned", json!({"Custom": "Planner board"}), ""), false),
            msg("2", app_activity("act-app-1", "taskAssigned", json!({"GroupChatId": "x"}), chat), false),
            msg("3", app_activity("act-app-1", "taskAssigned", json!({"TeamId": "t"}), chan), false),
            msg("4", app_activity("act-app-1", "noSuchType", json!({}), ""), false),
            msg("5", app_activity("act-app-unknown", "taskAssigned", json!({}), ""), false),
            msg("6", json!({"activityType": "mention", "sourceUserId": "28:bot", "sourceAppId": "act-app-bot",
                "sourceAppDisplayName": "Channel Agent", "sourceThreadType": "chat",
                "activityTimestamp": ago(20 * 24)}), false),
        ]}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        200,
        json!({"value": [
            {"id": "act-app-1", "largeImageUrl": "https://cdn.test/planner.png",
             "activities": {"activityItems": [{"type": "TaskAssigned", "templateText": "{actor} assigned you {task}"}]}},
            {"id": "act-app-bot", "largeImageUrl": "https://cdn.test/bot.png"}
        ]}),
    );
    let seg_chat = "19%3Aactappchat%40thread.v2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_chat}"),
        200,
        json!({"threadProperties": {"topic": "Sprint chat"}}),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{seg_chat}"),
        200,
        json!({"properties": {}}),
    );
    let seg_chan = "19%3Aactappchan%40thread.tacv2";
    server.json(
        "GET",
        &format!("{CHAT}/v1/users/ME/conversations/{seg_chan}"),
        200,
        json!({"threadProperties": {"threadType": "topic", "spaceThreadTopic": "Team T"}}),
    );
    server.json(
        "GET",
        &format!("{CHAT}/v1/threads/{seg_chan}"),
        200,
        json!({"properties": {}}),
    );

    let items = feed(&client, 50).await.unwrap();
    let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
    // The unknown subtype and the unknown app aren't shown.
    assert_eq!(ids, vec!["1", "2", "3", "6"]);
    let by = |id: &str| items.iter().find(|i| i.id == id).unwrap();
    let one = by("1");
    assert_eq!(one.kind, "app");
    assert_eq!(one.title, "Planner assigned you Ship it");
    assert_eq!(one.context, "Planner board");
    assert_eq!(one.link, "https://tasks.office.com/x");
    // The activity's own icon, from the assets' CDN.
    assert_eq!(
        one.icon,
        "https://teams.public.onecdn.static.microsoft/evergreen-assets/apps/x.png"
    );
    assert_eq!(by("2").context, "Sprint chat");
    // A channel without a name of its own is General.
    assert_eq!(
        (by("3").context.as_str(), by("3").channel.as_str()),
        ("Team T", "General")
    );
    let bot = by("6");
    assert_eq!(bot.actor_name, "Channel Agent");
    assert_eq!(bot.icon, "https://cdn.test/bot.png");
    let defs = server.requests_to(&format!("{MT}/beta/users/apps/batchedDefinitions"));
    assert_eq!(defs.len(), 1);
    let asked = defs[0].json();
    for id in ["ACT-APP-1", "act-app-unknown", "act-app-bot"] {
        assert!(asked.as_array().unwrap().contains(&json!(id)), "{asked}");
    }
    // Asked once per app and session.
    feed(&client, 50).await.unwrap();
    assert_eq!(
        server
            .requests_to(&format!("{MT}/beta/users/apps/batchedDefinitions"))
            .len(),
        2,
        "only the unknown app is asked again"
    );
    let again = server.requests_to(&format!("{MT}/beta/users/apps/batchedDefinitions"))[1].json();
    assert_eq!(again, json!(["act-app-unknown"]));
}

#[tokio::test]
async fn app_definitions_that_fail_drop_app_activities() {
    let server = MockServer::start();
    let client = server.sign_in();
    mock_login(&server);
    server.json(
        "GET",
        &feed_url(),
        200,
        json!({"messages": [
            msg("1", app_activity("act-app-fails", "x", json!({}), ""), false),
            // An app activity without a valid link is never shown.
            msg("2", json!({"activityType": "msGraph", "customTapAction": "not a url"}), false),
            msg("3", json!({"activityType": "call", "activitySubtype": "missedCall",
                "sourceUserImDisplayName": "Dee", "activityTimestamp": ago(20 * 24)}), true),
        ]}),
    );
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/batchedDefinitions"),
        500,
        json!({}),
    );
    let items = feed(&client, 10).await.unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].kind, "missedCall");
    assert_eq!(items[0].title, "Missed call from Dee");
}

fn personal_config() -> crate::config::Config {
    let mut c = signed_in_config();
    c.set_identity(crate::identity::AccountIdentity {
        kind: crate::identity::AccountKind::Personal,
        mri: "8:live:.cid.abc".into(),
        object_id: "00000000-0000-0000-0000-000000000abc".into(),
        tenant_id: None,
        display_name: Some("Pat".into()),
        upn: Some("pat@example.test".into()),
    });
    c
}

#[tokio::test]
async fn a_personal_feed_is_its_own_stream() {
    let server = MockServer::start();
    let client = server.sign_in_with(personal_config());
    let url = format!("{CHAT}/v1/users/ME/streams/notifications/messages");
    // No stream yet: nothing has happened.
    server.json("GET", &url, 404, json!({}));
    assert!(feed(&client, 10).await.unwrap().is_empty());
    // (the same thread the parse tests note, so they agree)
    let stream = "19:stream01_t3u@thread.v2";
    server.json(
        "GET",
        &url,
        200,
        json!({"messages": [{"id": "9", "conversationid": stream, "properties": {"activity": json!({
            "activityType": "reactionInChat", "activitySubtype": "heart", "sourceThreadId": "19:abc@thread.v2",
            "sourceUserImDisplayName": "Robin Example", "activityTimestamp": ago(5 * 24)}).to_string(), "isread": "false"}}]}),
    );
    let items = feed(&client, 10).await.unwrap();
    assert_eq!(items.len(), 1);
    assert!(items[0].unread);
    assert_eq!(items[0].context, "Chat with Robin");
    assert!(is_feed_conversation(stream));
    assert_eq!(feed_conversation(&client).as_deref(), Some(stream));
    let sent = server.requests_to(&url);
    assert_eq!(sent[1].query("pageSize").as_deref(), Some("10"));
    assert_eq!(sent[1].query("startTime").as_deref(), Some("1"));
    // Any other failure is an error.
    server.json("GET", &url, 500, json!({}));
    assert!(feed(&client, 10).await.is_err());
}

#[tokio::test]
async fn items_and_the_feed_are_marked_read() {
    let server = MockServer::start();
    let client = server.sign_in();
    assert_eq!(
        feed_conversation(&client).as_deref(),
        Some("48:notifications")
    );
    // Not a message id: nothing is sent.
    let e = mark_item_read(&client, "12a").await.unwrap_err();
    assert!(e.to_string().contains("Not a message id"));
    assert!(server.requests().is_empty());

    let base = format!("{CHAT}/v1/users/ME/conversations/48%3Anotifications");
    server.on("PUT", &base, |_| Reply::status(200));
    mark_item_read(&client, "1700000000123").await.unwrap();
    mark_read(&client, "1700000000999").await.unwrap();
    let sent = server.requests_to(&base);
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[0].path(),
        "/v1/users/ME/conversations/48%3Anotifications/messages/1700000000123/properties"
    );
    assert_eq!(sent[0].query("name").as_deref(), Some("isread"));
    assert_eq!(sent[0].json(), json!({"isread": "true"}));
    assert_eq!(sent[1].query("name").as_deref(), Some("consumptionhorizon"));
    let h = sent[1].json()["consumptionhorizon"]
        .as_str()
        .unwrap()
        .to_string();
    let parts: Vec<&str> = h.split(';').collect();
    assert_eq!((parts[0], parts[2]), ("1700000000999", "1700000000999"));
    assert!(parts[1].parse::<u64>().is_ok());

    server.on("PUT", &base, |_| Reply::status(403));
    let e = mark_item_read(&client, "1").await.unwrap_err();
    assert!(format!("{e:#}").contains("HTTP 403"), "{e:#}");
}

// TASK-0728: a conversation the teams or chat list already read is named
// from it, with no thread read (Teams desktop 26304 makes no per-item
// thread reads for Activity).
#[tokio::test]
async fn listed_conversations_are_named_without_reading_their_threads() {
    let server = MockServer::start();
    let client = server.sign_in();
    let chat = "19:actlistedchat@thread.v2";
    let channel = "19:actlistedchannel@thread.tacv2";
    super::super::chat::remember_listed_topics([(chat.to_string(), "Planning".to_string())]);
    super::super::teams::remember_listed_channels(&[super::super::teams::ListTeam {
        name: "OST Test Team".into(),
        channels: vec![super::super::teams::ListChannel {
            id: channel.into(),
            name: "Design".into(),
            ..Default::default()
        }],
        ..Default::default()
    }]);
    let f = thread_facts(&client, chat).await.unwrap();
    assert_eq!((f.topic.as_str(), f.backroom.as_str()), ("Planning", ""));
    let f = thread_facts(&client, channel).await.unwrap();
    assert_eq!(
        (f.team.as_str(), f.channel.as_str()),
        ("OST Test Team", "Design")
    );
    assert!(server.requests().is_empty(), "{:?}", server.requests());
    // A channel only the chat list had isn't named as a chat.
    let only_listed_as_chat = "19:actchatlistchannel@thread.tacv2";
    super::super::chat::remember_listed_topics([(
        only_listed_as_chat.to_string(),
        "Design".to_string(),
    )]);
    assert_eq!(listed_facts(only_listed_as_chat), None);
}
