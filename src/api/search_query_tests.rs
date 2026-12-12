//! Message queries' edge cases: half a date range, mentions with nobody
//! signed in, In without a thread, a person with keywords.

use super::*;

fn f() -> Filters {
    Filters::default()
}

#[test]
fn half_a_range_or_an_unknown_you_add_no_terms() {
    let only_start = Filters {
        start: "2026-12-01".into(),
        ..f()
    };
    assert_eq!(message_query("", &only_start, "", false), SOFT_DELETED);
    let mentions = Filters {
        mentions: true,
        ..f()
    };
    assert_eq!(message_query("", &mentions, "", false), SOFT_DELETED);
    assert_eq!(
        message_query("", &mentions, "ABCD-12", false),
        format!("mentions:abcd12 AND {SOFT_DELETED}")
    );
}

#[test]
fn in_without_a_thread_goes_by_its_type() {
    let chat = Filters {
        in_kind: "chat".into(),
        ..f()
    };
    assert_eq!(message_query("", &chat, "", false), SOFT_DELETED);
    let channel = Filters {
        in_kind: "channel".into(),
        kind: "chat".into(),
        ..f()
    };
    assert_eq!(
        message_query("", &channel, "", false),
        format!("NOT ({THREAD_TYPE}) AND {SOFT_DELETED}")
    );
    let channel_type = Filters {
        kind: "channel".into(),
        ..f()
    };
    assert_eq!(
        message_query("", &channel_type, "", false),
        format!("({THREAD_TYPE}) AND {SOFT_DELETED}")
    );
}

#[test]
fn a_person_and_keywords_join_with_a_space_on_the_all_tab() {
    let person = Filters {
        person_mail: "ann@example.test".into(),
        ..f()
    };
    assert_eq!(
        message_query("budget", &person, "", true),
        format!("{SOFT_DELETED} ann@example.test budget")
    );
    assert_eq!(
        message_query("budget", &f(), "", true),
        format!("{SOFT_DELETED} AND budget")
    );
    assert_eq!(
        message_query("budget", &f(), "", false),
        format!("{SOFT_DELETED} budget")
    );
}

/// New chat's To: line skips what it can't show: groups and people
/// without a name or id (or met twice), chats not in your list or meeting
/// chats, channels and teams without a name.
#[test]
fn new_chat_skips_nameless_repeated_and_unlisted_suggestions() {
    let reply = serde_json::json!({"Groups": [
        {"Type": "People", "Suggestions": [
            {"PeopleSubtype": "PublicDistributionList", "DisplayName": "All", "EmailAddresses": ["all@x.test"]},
            {"PeopleSubtype": "UnifiedGroup", "DisplayName": "All again", "EmailAddresses": ["ALL@x.test"]},
            {"PeopleSubtype": "UnifiedGroup", "DisplayName": "", "ExternalDirectoryObjectId": "g2"},
            {"DisplayName": "Ann", "MRI": "8:orgid:AAAAAAAA-0000-0000-0000-000000000001"},
            {"DisplayName": "Ann twice", "ExternalDirectoryObjectId": "aaaaaaaa-0000-0000-0000-000000000001"},
            {"DisplayName": "No id"},
            {"DisplayName": "Gus", "ExternalDirectoryObjectId": "g-1", "PeopleSubtype": "Guest",
             "UserPrincipalName": "gus_x#EXT#@t.test"},
        ]},
        {"Type": "Chat", "Suggestions": [
            {"ThreadId": "19:unlisted", "Name": "Elsewhere"},
            {"ThreadId": "19:meeting", "Name": "A meeting"},
            {"ThreadId": "19:mine", "Name": "Theirs"},
        ]},
        {"Type": "Channel", "Suggestions": [{"ThreadId": "19:c", "Name": ""}]},
        {"Type": "Team", "Suggestions": [{"ThreadId": "19:t", "Name": ""}]},
    ]});
    let local = vec![
        LocalChat {
            id: "19:meeting".into(),
            topic: "A meeting".into(),
            meeting: true,
            ..Default::default()
        },
        LocalChat {
            id: "19:mine".into(),
            topic: "Mine".into(),
            group: true,
            ..Default::default()
        },
    ];
    let rows = new_chat_arrange(&reply, "", &local, "zzz");
    let ids: Vec<&str> = rows.iter().filter_map(|r| r["id"].as_str()).collect();
    assert!(ids.contains(&"all@x.test"), "{rows:?}");
    assert_eq!(
        rows.iter().filter(|r| r["kind"] == "dl").count(),
        1,
        "{rows:?}"
    );
    assert_eq!(rows.iter().filter(|r| r["name"] == "Ann").count(), 1);
    assert!(
        !rows
            .iter()
            .any(|r| r["name"] == "Ann twice" || r["name"] == "No id")
    );
    let gus = rows.iter().find(|r| r["name"] == "Gus").unwrap();
    assert_eq!(gus["sub"], "gus_x#EXT#@t.test", "a guest's address");
    assert_eq!(gus["guest"], true);
    let chats: Vec<&serde_json::Value> = rows.iter().filter(|r| r["kind"] == "chat").collect();
    assert_eq!(chats.len(), 1);
    assert_eq!(chats[0]["name"], "Mine", "your list's name");
    assert!(
        !rows
            .iter()
            .any(|r| r["kind"] == "channel" || r["kind"] == "team")
    );
}

/// The request bodies: the images tab's two requests keep their own
/// queries; a person goes as a People annotation (Sharer when "from");
/// a team narrows by its group, a 1:1 Type by conversation; Files in Grid
/// view ask 24; a later page starts where asked.
#[test]
fn request_bodies_carry_the_filters_as_teams_sends_them() {
    let entity = |b: &serde_json::Value, kind: &str| -> serde_json::Value {
        let list = b
            .get("EntityRequests")
            .or_else(|| b.get("entityRequests"))
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default();
        list.into_iter()
            .find(|r| {
                r.get("entityType")
                    .or_else(|| r.get("EntityType"))
                    .and_then(|k| k.as_str())
                    == Some(kind)
            })
            .unwrap_or(serde_json::Value::Null)
    };
    let images = bodies("images", "cats", &Filters::default(), 0, "UTC", "", "t1");
    assert_eq!(images.len(), 2, "messages and files");

    let person = Filters {
        person_mail: "ann@example.test".into(),
        person_oid: "oid-ann".into(),
        person_from: true,
        in_kind: "team".into(),
        in_group: "group-1".into(),
        ..Default::default()
    };
    let all = bodies("all", "budget", &person, 25, "UTC", "", "t1");
    assert!(!all.is_empty());
    let text = serde_json::Value::Array(all.clone()).to_string();
    assert!(text.contains("\"subtype\":[\"Sharer\"]"), "{text}");
    assert!(text.contains("\"GroupId\":\"group-1\""), "{text}");
    assert!(text.contains("oid-ann") && text.contains("\"tenantId\":\"t1\""));
    let m = entity(&all[0], "Message");
    if !m.is_null() {
        assert_eq!(
            m.get("From").or_else(|| m.get("from")),
            Some(&serde_json::json!(25))
        );
    }

    let one_to_one = Filters {
        kind: "chat".into(),
        ..Default::default()
    };
    let msgs = serde_json::Value::Array(bodies("messages", "x", &one_to_one, 0, "UTC", "", "t1"))
        .to_string();
    assert!(msgs.contains("\"ConversationType\":\"OneToOne\""), "{msgs}");

    let grid = Filters {
        grid: true,
        ..Default::default()
    };
    let files = bodies("files", "x", &grid, 0, "UTC", "", "t1");
    let f = entity(&files[0], "File");
    assert_eq!(
        f.get("Size").or_else(|| f.get("size")),
        Some(&serde_json::json!(24))
    );
    assert!(bodies("no-such-tab", "x", &grid, 0, "UTC", "", "t1").is_empty());
}
