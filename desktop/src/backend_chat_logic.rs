//! The Chat domain's decisions, apart from its Qt glue (backend_chat.rs),
//! so they're unit-tested.

use std::collections::HashSet;

use serde_json::{Value, json};

/// The next message's delivery option as Teams sends it: "high" or
/// "urgent", anything else none ("").
pub(crate) fn delivery_option(asked: &str) -> String {
    if asked == "high" || asked == "urgent" {
        asked.to_string()
    } else {
        String::new()
    }
}

/// Every channel's id in the teams list (`teamsJson`: [{channels: [{id}]}]).
pub(crate) fn team_channel_ids(teams: &Value) -> HashSet<String> {
    teams
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|t| t["channels"].as_array().into_iter().flatten())
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect()
}

/// Modern channel IDs stand on their own; only legacy IDs need the teams list.
pub(crate) fn is_channel_conversation(id: &str, teams: impl FnOnce() -> Value) -> bool {
    id.ends_with("@thread.tacv2")
        || (id.ends_with("@thread.skype") && team_channel_ids(&teams()).contains(id))
}

/// The unread conversations, with the channels the teams list marks unread
/// added (each once, after the others).
pub(crate) fn with_unread_channels(mut unread: Vec<String>, teams: &Value) -> Vec<String> {
    for t in teams.as_array().into_iter().flatten() {
        for c in t["channels"].as_array().into_iter().flatten() {
            if c["unread"] == json!(true)
                && let Some(id) = c["id"].as_str()
                && !unread.iter().any(|u| u == id)
            {
                unread.push(id.to_string());
            }
        }
    }
    unread
}

/// The communities shown unread (`communitiesJson`: [{id, unread}]).
pub(crate) fn unread_community_ids(communities: &[Value]) -> Vec<String> {
    communities
        .iter()
        .filter(|c| c["unread"] == json!(true))
        .filter_map(|c| c["id"].as_str().map(String::from))
        .collect()
}

/// Mark these channels read in the teams list; whether any changed.
pub(crate) fn clear_channel_unread(teams: &mut Value, ids: &[String]) -> bool {
    let mut changed = false;
    for t in teams.as_array_mut().into_iter().flatten() {
        for c in t["channels"].as_array_mut().into_iter().flatten() {
            if c["unread"] == json!(true)
                && c["id"]
                    .as_str()
                    .is_some_and(|id| ids.iter().any(|i| i == id))
            {
                c["unread"] = json!(false);
                changed = true;
            }
        }
    }
    changed
}

#[path = "backend_chat_details.rs"]
pub(super) mod details;

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn teams() -> Value {
        json!([
            {"name": "A", "channels": [
                {"id": "19:a1", "unread": true},
                {"id": "19:a2", "unread": false}
            ]},
            {"name": "B", "channels": [{"id": "19:b1", "unread": true}]},
            {"name": "C"}
        ])
    }

    #[test]
    fn delivery_option_is_high_urgent_or_none() {
        assert_eq!(delivery_option("high"), "high");
        assert_eq!(delivery_option("urgent"), "urgent");
        assert_eq!(delivery_option("normal"), "");
        assert_eq!(delivery_option(""), "");
        assert_eq!(delivery_option("HIGH"), "");
    }

    #[test]
    fn channel_ids_cover_every_team() {
        let ids = team_channel_ids(&teams());
        assert_eq!(ids.len(), 3);
        assert!(ids.contains("19:a2") && ids.contains("19:b1"));
        assert!(team_channel_ids(&json!({})).is_empty());
    }

    #[test]
    fn classifies_channel_conversations() {
        let teams = json!([{"channels": [
            {"id": "19:listed@thread.skype"},
            {"id": "19:chat@thread.v2"}
        ]}]);
        for (id, expected) in [
            ("19:listed@thread.skype", true),
            ("19:unlisted@thread.skype", false),
            ("19:modern@thread.tacv2", true),
            ("19:chat@thread.v2", false),
        ] {
            assert_eq!(
                is_channel_conversation(id, || teams.clone()),
                expected,
                "{id}"
            );
        }
    }

    #[test]
    fn unread_channels_are_added_once() {
        let got = with_unread_channels(vec!["19:chat".into(), "19:b1".into()], &teams());
        assert_eq!(got, ["19:chat", "19:b1", "19:a1"]);
        assert_eq!(
            with_unread_channels(Vec::new(), &Value::Null),
            Vec::<String>::new()
        );
    }

    #[test]
    fn unread_communities_only() {
        let c = [
            json!({"id": "19:x@EngageCommunity", "unread": true}),
            json!({"id": "19:y@EngageCommunity", "unread": false}),
            json!({"unread": true}),
        ];
        assert_eq!(unread_community_ids(&c), ["19:x@EngageCommunity"]);
    }

    #[test]
    fn clearing_marks_only_the_asked_channels() {
        let mut t = teams();
        assert!(clear_channel_unread(&mut t, &["19:a1".into()]));
        assert_eq!(t[0]["channels"][0]["unread"], json!(false));
        assert_eq!(t[1]["channels"][0]["unread"], json!(true));
        // Already read, or not a channel: nothing changes.
        assert!(!clear_channel_unread(
            &mut t,
            &["19:a1".into(), "19:chat".into()]
        ));
    }
}
