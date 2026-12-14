//! Your calls on your other devices: Teams' user call store.
//!
//! Teams' ActiveCallsOnEndpointsService (Teams 26304 on winpc, 2026-11-29)
//! reads the calls the signed-in account is in, on any device, from the
//! user call store (`callStore.user.url` in its config, cache-busted with
//! `nocache`), at start, when the app becomes active again and when
//! SlimCore relays ActiveCallStart / ActiveCallEnd (push events 115 / 116).
//! A call it isn't in itself gets the banner "You're in <title> on another
//! device. Want to join on this one?" with Join call and Close in every
//! window, one call at a time; Close and Join call dismiss it for the
//! session.
//!
//! The store answers `[{correlationId, conversationController,
//! userJoinTime, groupContext: {threadId, messageId}, meetingInfo:
//! {organizerId, tenantId}}]` for a meeting (checked live); a 1:1 call
//! carries `participants` (MRIs) and no `groupContext`, as Teams' own
//! isOneToOneCall reads it.

use std::collections::HashSet;

use anyhow::Result;
use serde::Serialize;

use super::client::TeamsClient;

/// Teams' `callStore.user.url` (commercial cloud).
pub const USER_STORE: &str =
    "https://api.flightproxy.teams.microsoft.com/api/v2/ep/api.userstore.skype.com/api/v1";

/// One call the account is in, on some device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UserCall {
    /// The call's id (Teams' correlationId: the callId every device of the
    /// call shares).
    pub id: String,
    /// The chat the call belongs to (a meeting's or group chat's thread),
    /// if any.
    pub thread: Option<String>,
    /// The meeting post's id in a channel meeting ("0" otherwise).
    pub message: Option<String>,
    /// A 1:1 call's people (MRIs, you among them).
    pub participants: Vec<String>,
    /// The meeting's organizer and tenant (for its join link).
    pub organizer: Option<String>,
    pub tenant: Option<String>,
    /// When you joined it there (ISO time), as the store says.
    pub joined: Option<String>,
}

/// The store's address for `mri`'s calls, cache-busted as Teams does it
/// (enableUserCallStoreCacheBusting).
pub fn calls_url(mri: &str, now_ms: u128) -> String {
    format!("{USER_STORE}/user/{mri}/conversations?nocache={now_ms}")
}

/// The calls in the store's answer. Entries without an id are skipped, as
/// are personal-attendant entries the store marks ended
/// (`paActiveCallDetails.activeCallState: false`, Teams' hasCallEnded).
pub fn parse_calls(v: &serde_json::Value) -> Vec<UserCall> {
    let s = |v: Option<&serde_json::Value>| {
        v.and_then(|x| x.as_str())
            .filter(|x| !x.is_empty())
            .map(str::to_string)
    };
    v.as_array()
        .into_iter()
        .flatten()
        .filter(|c| {
            c.pointer("/paActiveCallDetails/activeCallState") != Some(&serde_json::json!(false))
        })
        .filter_map(|c| {
            let id = s(c.get("correlationId"))?;
            Some(UserCall {
                id,
                thread: s(c.pointer("/groupContext/threadId")),
                message: s(c.pointer("/groupContext/messageId")),
                participants: c
                    .get("participants")
                    .and_then(|p| p.as_array())
                    .into_iter()
                    .flatten()
                    .filter_map(|p| p.as_str().or_else(|| p.get("mri")?.as_str()))
                    .map(str::to_string)
                    .collect(),
                organizer: s(c.pointer("/meetingInfo/organizerId")),
                tenant: s(c.pointer("/meetingInfo/tenantId")),
                joined: s(c.get("userJoinTime")),
            })
        })
        .collect()
}

/// The call the banner offers: the first one (in the store's order) that
/// isn't this device's own call (`own_ids`: its call ids, `own_threads`:
/// the chats it's in a call of) and wasn't dismissed. Teams shows one at
/// a time; dismissing it shows the next.
pub fn banner_call<'a>(
    calls: &'a [UserCall],
    own_ids: &[&str],
    own_threads: &[&str],
    dismissed: &HashSet<String>,
) -> Option<&'a UserCall> {
    calls.iter().find(|c| {
        !dismissed.contains(&c.id)
            && !own_ids.iter().any(|o| o.eq_ignore_ascii_case(&c.id))
            && !c
                .thread
                .as_deref()
                .is_some_and(|t| own_threads.contains(&t))
    })
}

/// The call on another device that a join of the meeting `thread` /
/// `message` joins, if any: Teams' activeCallOnDifferentEndpointExists
/// (findCachedCallByCoordinates: a legacy meeting's call is the one with
/// its chat and root message; a meeting without a post is message "0").
/// Every join of such a meeting opens Teams' "How would you like to join
/// on this device?" instead of its pre-join (prepareIntentBeforeJoin's
/// updateShowCompanionSelection). This device's own calls (`own_ids`,
/// `own_threads`) don't count; a dismissed banner doesn't matter.
pub fn call_elsewhere<'a>(
    calls: &'a [UserCall],
    own_ids: &[&str],
    own_threads: &[&str],
    thread: &str,
    message: &str,
) -> Option<&'a UserCall> {
    let root = |m: Option<&str>| match m {
        None | Some("") => "0".to_string(),
        Some(m) => m.to_string(),
    };
    if thread.is_empty() || own_threads.contains(&thread) {
        return None;
    }
    calls.iter().find(|c| {
        c.thread.as_deref() == Some(thread)
            && root(c.message.as_deref()) == root(Some(message))
            && !own_ids.iter().any(|o| o.eq_ignore_ascii_case(&c.id))
    })
}

/// The meeting chat a calendar event names for a join link that doesn't
/// (a short `…/meet/<ID>?p=…` link): the event with that `join_url` and its
/// `chat_id` (`skypeTeamsDataObject.cid`). `events` is the calendar's list
/// as the desktop keeps it.
pub fn chat_of_link(events: &serde_json::Value, url: &str) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    events.as_array()?.iter().find_map(|e| {
        (e.get("join_url")?.as_str()? == url)
            .then(|| e.get("chat_id")?.as_str())
            .flatten()
            .filter(|c| c.starts_with("19:"))
            .map(str::to_string)
    })
}

/// The account's calls on all its devices.
pub async fn user_calls(client: &TeamsClient) -> Result<Vec<UserCall>> {
    let mri = client
        .identity()
        .map(|i| i.mri.clone())
        .filter(|m| !m.is_empty())
        .ok_or_else(|| anyhow::anyhow!("no account identity"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or_default();
    let url = calls_url(&mri, now);
    let resp = match client.teams_get(&url).await {
        Ok(r) => r,
        // No calls stored for the account yet.
        Err(e)
            if e.chain()
                .find_map(|c| c.downcast_ref::<super::client::HttpError>())
                .is_some_and(|h| h.status == 404) =>
        {
            return Ok(Vec::new());
        }
        Err(e) => return Err(e),
    };
    let v: serde_json::Value = resp.json().await?;
    Ok(parse_calls(&v))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_store_url_is_teams_with_cache_busting() {
        assert_eq!(
            calls_url("8:orgid:abc", 42),
            "https://api.flightproxy.teams.microsoft.com/api/v2/ep/api.userstore.skype.com/api/v1/user/8:orgid:abc/conversations?nocache=42"
        );
        assert!(crate::auth::token_hosts::allowed(
            &calls_url("8:orgid:abc", 1),
            crate::auth::token_hosts::Audience::Teams
        ));
    }

    #[test]
    fn a_meeting_and_a_one_to_one_call_are_read() {
        // A meeting as the store answered it live (ids shortened), then a
        // 1:1 call and an ended personal-attendant entry.
        let v = serde_json::json!([
            {"correlationId": "c1", "conversationController": "https://cc/x", "userJoinTime": "2026-11-30T06:42:41Z",
             "groupContext": {"threadId": "19:meeting_abc@thread.v2", "messageId": "0"},
             "meetingInfo": {"organizerId": "o1", "tenantId": "t1"}},
            {"correlationId": "c2", "conversationController": "https://cc/y", "participants": ["8:orgid:me", "8:orgid:you"]},
            {"correlationId": "c3", "paActiveCallDetails": {"activeCallState": false}},
            {"conversationController": "no id"}
        ]);
        let calls = parse_calls(&v);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].id, "c1");
        assert_eq!(calls[0].thread.as_deref(), Some("19:meeting_abc@thread.v2"));
        assert_eq!(calls[0].message.as_deref(), Some("0"));
        assert_eq!(calls[0].organizer.as_deref(), Some("o1"));
        assert_eq!(calls[0].tenant.as_deref(), Some("t1"));
        assert_eq!(calls[0].joined.as_deref(), Some("2026-11-30T06:42:41Z"));
        assert!(calls[0].participants.is_empty());
        assert_eq!(calls[1].thread, None);
        assert_eq!(calls[1].participants, vec!["8:orgid:me", "8:orgid:you"]);
        assert!(parse_calls(&serde_json::json!({"not": "a list"})).is_empty());
    }

    #[test]
    fn the_banner_skips_our_own_and_dismissed_calls() {
        let call = |id: &str, thread: Option<&str>| UserCall {
            id: id.into(),
            thread: thread.map(str::to_string),
            message: None,
            participants: vec![],
            organizer: None,
            tenant: None,
            joined: None,
        };
        let calls = vec![
            call("A", Some("19:meeting_one@thread.v2")),
            call("B", Some("19:meeting_two@thread.v2")),
            call("C", None),
        ];
        let none = HashSet::new();
        assert_eq!(
            banner_call(&calls, &[], &[], &none).map(|c| c.id.as_str()),
            Some("A")
        );
        // We're in the first meeting here: the next one shows.
        assert_eq!(
            banner_call(&calls, &[], &["19:meeting_one@thread.v2"], &none).map(|c| c.id.as_str()),
            Some("B")
        );
        // Our own call by its id (any case).
        let dismissed: HashSet<String> = ["B".to_string()].into();
        assert_eq!(
            banner_call(&calls, &["a"], &[], &dismissed).map(|c| c.id.as_str()),
            Some("C")
        );
        let all: HashSet<String> = ["A", "B", "C"].iter().map(|s| s.to_string()).collect();
        assert_eq!(banner_call(&calls, &[], &[], &all), None);
    }

    #[test]
    fn a_short_link_is_matched_by_its_calendar_event_chat() {
        let events = serde_json::json!([
            {"join_url": "https://teams.microsoft.com/meet/123?p=abc", "chat_id": "19:meeting_x@thread.v2"},
            {"join_url": "https://teams.microsoft.com/meet/456?p=def", "chat_id": ""},
            {"join_url": "https://teams.microsoft.com/meet/789?p=ghi"}
        ]);
        assert_eq!(
            chat_of_link(&events, "https://teams.microsoft.com/meet/123?p=abc").as_deref(),
            Some("19:meeting_x@thread.v2")
        );
        assert_eq!(
            chat_of_link(&events, "https://teams.microsoft.com/meet/456?p=def"),
            None
        );
        assert_eq!(
            chat_of_link(&events, "https://teams.microsoft.com/meet/789?p=ghi"),
            None
        );
        assert_eq!(
            chat_of_link(&events, "https://teams.microsoft.com/meet/000?p=x"),
            None
        );
        assert_eq!(chat_of_link(&events, ""), None);
    }

    #[test]
    fn a_join_of_a_meeting_we_are_in_elsewhere_finds_that_call() {
        let call = |id: &str, thread: &str, message: Option<&str>| UserCall {
            id: id.into(),
            thread: Some(thread.into()),
            message: message.map(str::to_string),
            participants: vec![],
            organizer: None,
            tenant: None,
            joined: None,
        };
        let calls = vec![
            call("M", "19:meeting_one@thread.v2", Some("0")),
            call("P", "19:channel@thread.tacv2", Some("1764460000000")),
            call("N", "19:meeting_two@thread.v2", None),
        ];
        let find = |thread: &str, message: &str| {
            call_elsewhere(&calls, &[], &[], thread, message).map(|c| c.id.as_str())
        };
        assert_eq!(find("19:meeting_one@thread.v2", "0"), Some("M"));
        // A channel meeting by its post; another post in the channel isn't it.
        assert_eq!(find("19:channel@thread.tacv2", "1764460000000"), Some("P"));
        assert_eq!(find("19:channel@thread.tacv2", "0"), None);
        // The store leaving the message out means no post ("0").
        assert_eq!(find("19:meeting_two@thread.v2", "0"), Some("N"));
        assert_eq!(find("19:meeting_three@thread.v2", "0"), None);
        assert_eq!(find("", "0"), None);
        // This device's own call isn't "on another device".
        assert_eq!(
            call_elsewhere(&calls, &["m"], &[], "19:meeting_one@thread.v2", "0"),
            None
        );
        assert_eq!(
            call_elsewhere(
                &calls,
                &[],
                &["19:meeting_one@thread.v2"],
                "19:meeting_one@thread.v2",
                "0"
            ),
            None
        );
    }
}

#[cfg(test)]
#[path = "active_calls_net_tests.rs"]
mod net_tests;
