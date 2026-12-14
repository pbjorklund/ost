//! The meetings Teams' quick-start dialog ("Let's go", the Store's
//! contextless config picker) offers as places to use an app.
//!
//! Teams' worker resolver `appInstallOptions` (shared worker 40799 `Se`,
//! Teams 26304; the same in Teams web, 2026-11-29) takes its calendar
//! store's events, not the calendar service: whatever Teams synced. With
//! the Microsoft 365 calendar (Outlook's, which keeps its own events) that
//! is the week Teams' calendar sync fetches at the day's first start
//! (`CalendarSync:onStartup`: Sunday midnight to Saturday midnight local,
//! so Saturday itself is left out; later starts that day skip it, as
//! `enableCalendarGCVOptimizations` sees a sync from today). Of those, the
//! Teams meetings (`skypeTeamsData`) with a subject, cancelled or not: a
//! private one by its meeting chat (`cid`), whether that chat has started
//! or not (enableContextlessConfigUninitializedMeetings, on), a channel
//! meeting by its channel and post when the channel's team is known, not
//! deleted or archived; then the ones still to come, soonest end first,
//! before the past ones, latest end first, each place once.
//!
//! Searching, the dialog also asks Substrate's meeting search (the
//! `searchMeetings` query: `search/api/v2/query`, your events a month
//! either side of today) and adds the channel meetings it finds, and the
//! private ones whose chat the dialog already offers.

use anyhow::Result;
use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Serialize;
use serde_json::{Value, json};

use super::calendar::CalendarEvent;
use super::client::TeamsClient;

/// One meeting place.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PlaceMeeting {
    /// The meeting chat (private meetings), else empty.
    pub chat_id: String,
    /// A channel meeting's channel and its post.
    pub channel_id: String,
    pub message_id: String,
    pub title: String,
    /// When it ends (ISO, UTC).
    pub end: String,
}

/// The week Teams' calendar store holds for the dialog: from this week's
/// Sunday midnight to its Saturday midnight, local time (the day's first
/// calendar sync, `U2(new Date)` to six days later).
pub fn store_window(now: Timestamp, tz: &TimeZone) -> (Timestamp, Timestamp) {
    let today = now.to_zoned_datetime(tz.clone()).date();
    let sunday = crate::clock::add_days(today, -i64::from(today.weekday().to_sunday_zero_offset()));
    let midnight = |d: jiff::civil::Date| {
        crate::clock::earliest(tz, d.at(0, 0, 0, 0))
            .map(|z| z.timestamp())
            .unwrap_or(now)
    };
    (
        midnight(sunday),
        midnight(crate::clock::add_days(sunday, 6)),
    )
}

/// An event's end as Teams' store has it: an all-day event's (a date
/// without a zone here) at that date's UTC midnight.
fn end_of(e: &CalendarEvent) -> Option<Timestamp> {
    crate::clock::parse_instant(&e.end_utc).or_else(|| {
        (e.is_all_day && !e.end_utc.is_empty())
            .then(|| crate::clock::parse_instant(&format!("{}Z", e.end_utc)))
            .flatten()
    })
}

/// The calendar's meetings in Teams' order (`now` splits upcoming from
/// past).
pub fn meetings_from(events: &[CalendarEvent], now: Timestamp) -> Vec<PlaceMeeting> {
    let mut list: Vec<(Timestamp, PlaceMeeting)> = events
        .iter()
        .filter(|e| !e.subject.is_empty())
        .filter_map(|e| {
            let end = end_of(e)?;
            let m = if !e.channel_id.is_empty() {
                if e.channel_message_id.is_empty() {
                    return None;
                }
                PlaceMeeting {
                    channel_id: e.channel_id.clone(),
                    message_id: e.channel_message_id.clone(),
                    ..Default::default()
                }
            } else {
                let thread = crate::calling::breakout::thread_of_join_url(e.join_url.as_deref()?)?;
                PlaceMeeting {
                    chat_id: thread,
                    ..Default::default()
                }
            };
            Some((
                end,
                PlaceMeeting {
                    title: e.subject.clone(),
                    end: crate::clock::iso_ms(end),
                    ..m
                },
            ))
        })
        .collect();
    let (mut past, mut ahead): (Vec<_>, Vec<_>) = list.drain(..).partition(|(end, _)| *end < now);
    ahead.sort_by_key(|(end, _)| *end);
    past.sort_by_key(|(end, _)| std::cmp::Reverse(*end));
    let mut seen = std::collections::HashSet::new();
    ahead
        .into_iter()
        .chain(past)
        .map(|(_, m)| m)
        .filter(|m| {
            seen.insert(if m.chat_id.is_empty() {
                m.message_id.clone()
            } else {
                m.chat_id.clone()
            })
        })
        .collect()
}

/// Your Teams meetings as the dialog lists them (the week in Teams'
/// calendar store).
pub async fn meetings(client: &TeamsClient) -> Result<Vec<PlaceMeeting>> {
    let now = Timestamp::now();
    let (start, end) = store_window(now, &crate::clock::local_zone());
    let fmt = crate::clock::iso_secs;
    let events = super::calendar::calendar_view(client, &fmt(start), &fmt(end)).await?;
    Ok(meetings_from(&events, now))
}

/// Where Teams' meeting search goes (not the search service's address).
const MEETING_SEARCH_URL: &str = "https://substrate.office.com/search/api/v2/query";

/// The flights Teams sends with it (Teams web, 2026-11-29).
const MEETING_SEARCH_FLIGHTS: &str = "SearchV2Flight,SubstrateSearchFanoutFlight,lutmsearchmsg,TMSParseRefiningQueries,DisableTeamsSharedFilesFilter,KeepAliveEnabledFlight,RequestFileMetaDataExtension,EnableCAForTeamsFlight,TCSProperties,QueryMicroservice";

/// The dialog's meeting search as Teams sends it (`searchMeetingsService`'s
/// 3S meeting search, captured in Teams web 2026-11-29): your Exchange
/// events matching the text, 25 at most, that start before midnight 30
/// days ahead and end after midnight 30 days back (local midnights).
pub fn meeting_search_body(
    query: &str,
    now: Timestamp,
    tz: &TimeZone,
    cvid: &str,
    logical_id: &str,
) -> Value {
    let today = now.to_zoned_datetime(tz.clone()).date();
    let midnight = |days: i64| {
        crate::clock::earliest(tz, crate::clock::add_days(today, days).at(0, 0, 0, 0))
            .map(|z| crate::clock::iso_ms(z.timestamp()))
            .unwrap_or_default()
    };
    json!({
        "entityRequests": [{
            "entityType": "Event",
            "contentSources": ["Exchange"],
            "supportedResultSourceFormats": ["EntityData"],
            "preferredResultSourceFormat": "EntityData",
            "fields": [],
            "query": { "queryString": query, "displayQueryString": query },
            "from": 0,
            "size": 25,
            "filter": { "And": { "Filters": [
                { "Range": { "StartTime": { "lt": midnight(30) } } },
                { "Range": { "EndTime": { "gte": midnight(-30) } } },
            ] } },
        }],
        "QueryAlterationOptions": { "EnableAlteration": true, "EnableSuggestion": true },
        "cvid": cvid,
        "logicalId": logical_id,
        "scenario": {
            "Dimensions": [
                { "DimensionName": "QueryType", "DimensionValue": "Meetings" },
                { "DimensionName": "FormFactor", "DimensionValue": "general.cdlworker.reactSearch" },
            ],
            "Name": "powerbar",
        },
        "timezone": tz.iana_name().map(str::to_string).unwrap_or_else(super::find::local_timezone),
    })
}

/// A meeting the search found: a private one's chat, or a channel
/// meeting's channel and post.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MeetingHit {
    pub chat_id: String,
    pub channel_id: String,
    pub message_id: String,
    pub title: String,
}

/// The meetings in a search reply, in its order, as Teams' `oj` reads them
/// (each result's `SkypeTeamsProperties`: a private meeting once per chat,
/// a channel meeting once per post; events that aren't Teams meetings
/// have none and are skipped).
pub fn meeting_hits(reply: &Value) -> Vec<MeetingHit> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    let results = reply["EntitySets"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|e| e["ResultSets"].as_array().cloned().unwrap_or_default())
        .flat_map(|r| r["Results"].as_array().cloned().unwrap_or_default());
    for r in results {
        let src = &r["Source"];
        let Some(props) = src["SkypeTeamsProperties"]
            .as_str()
            .and_then(|p| serde_json::from_str::<Value>(p).ok())
        else {
            continue;
        };
        let cid = props["cid"].as_str().unwrap_or_default().to_string();
        if cid.is_empty() {
            continue;
        }
        let title = src["Subject"].as_str().unwrap_or_default().to_string();
        let private = match &props["private"] {
            Value::Bool(b) => *b,
            Value::Null => false,
            v => !v.as_str().is_some_and(str::is_empty) && v.as_i64() != Some(0),
        };
        if private {
            if seen.insert(cid.clone()) {
                out.push(MeetingHit {
                    chat_id: cid,
                    title,
                    ..Default::default()
                });
            }
            continue;
        }
        let mid = match &props["mid"] {
            Value::String(m) => m.clone(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        if !mid.is_empty() && mid != "0" && seen.insert(mid.clone()) {
            out.push(MeetingHit {
                channel_id: cid,
                message_id: mid,
                title,
                ..Default::default()
            });
        }
    }
    out
}

/// Search your meetings as the dialog does (`anchor` is
/// "OID:{oid}@{tenant}").
pub async fn meeting_search(query: &str, anchor: &str) -> Result<Vec<MeetingHit>> {
    let body = meeting_search_body(
        query,
        Timestamp::now(),
        &crate::clock::local_zone(),
        &uuid::Uuid::new_v4().to_string(),
        &uuid::Uuid::new_v4().to_string(),
    );
    let reply =
        super::find::post_query(MEETING_SEARCH_URL, &body, anchor, MEETING_SEARCH_FLIGHTS).await?;
    Ok(meeting_hits(&reply))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn ev(subject: &str, end: &str, join: &str, channel: &str, post: &str) -> CalendarEvent {
        CalendarEvent {
            subject: subject.into(),
            end_utc: end.into(),
            join_url: (!join.is_empty()).then(|| join.to_string()),
            channel_id: channel.into(),
            channel_message_id: post.into(),
            ..Default::default()
        }
    }

    #[test]
    fn upcoming_first_then_past_each_place_once() {
        let join = |t: &str| {
            format!(
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_{t}%40thread.v2/0?context=x"
            )
        };
        let events = [
            ev("Old sync", "2026-11-20T10:00:00Z", &join("a"), "", ""),
            ev("Design review", "2026-11-30T10:00:00Z", &join("b"), "", ""),
            ev(
                "Weekly team sync",
                "2026-11-28T10:00:00Z",
                &join("c"),
                "",
                "",
            ),
            ev(
                "Weekly team sync",
                "2026-12-05T10:00:00Z",
                &join("c"),
                "",
                "",
            ),
            ev(
                "Channel meet",
                "2026-11-25T10:00:00Z",
                "",
                "19:x@thread.tacv2",
                "1764000000000",
            ),
            ev("No link", "2026-11-29T10:00:00Z", "", "", ""),
        ];
        let now = crate::clock::parse_instant("2026-11-27T12:00:00Z").unwrap();
        let got = meetings_from(&events, now);
        assert_eq!(
            got.iter().map(|m| m.title.as_str()).collect::<Vec<_>>(),
            [
                "Weekly team sync",
                "Design review",
                "Channel meet",
                "Old sync"
            ]
        );
        assert_eq!(got[0].chat_id, "19:meeting_c@thread.v2");
        assert_eq!(got[2].channel_id, "19:x@thread.tacv2");
        assert_eq!(got[2].message_id, "1764000000000");
    }

    #[test]
    fn cancelled_and_all_day_meetings_stay() {
        let join = |t: &str| {
            format!(
                "https://teams.microsoft.com/l/meetup-join/19%3ameeting_{t}%40thread.v2/0?context=x"
            )
        };
        let mut cancelled = ev(
            "Canceled: OST TEST 391 cancelled",
            "2026-11-30T15:30:00Z",
            &join("x"),
            "",
            "",
        );
        cancelled.is_cancelled = true;
        // An all-day event's dates come without a zone (Team offsite).
        let mut offsite = ev("Team offsite", "2026-12-04T00:00:00", &join("o"), "", "");
        offsite.is_all_day = true;
        let late = ev(
            "Server migration",
            "2026-12-04T09:00:00Z",
            &join("s"),
            "",
            "",
        );
        let now = crate::clock::parse_instant("2026-11-29T22:00:00Z").unwrap();
        let got = meetings_from(&[late, offsite, cancelled], now);
        assert_eq!(
            got.iter().map(|m| m.title.as_str()).collect::<Vec<_>>(),
            [
                "Canceled: OST TEST 391 cancelled",
                "Team offsite",
                "Server migration"
            ]
        );
        assert_eq!(got[1].end, "2026-12-04T00:00:00.000Z");
    }

    #[test]
    fn store_window_is_sunday_to_saturday_midnight() {
        let tz = TimeZone::get("America/Los_Angeles").unwrap();
        let at = |t: &str| crate::clock::parse_instant(t).unwrap();
        let iso =
            |(a, b): (Timestamp, Timestamp)| (crate::clock::iso_secs(a), crate::clock::iso_secs(b));
        // Sunday afternoon (Teams web, 2026-11-29): the 29th to the 5th,
        // Saturday left out.
        let want = (
            "2026-11-29T08:00:00Z".to_string(),
            "2026-12-05T08:00:00Z".to_string(),
        );
        assert_eq!(iso(store_window(at("2026-11-29T22:00:00Z"), &tz)), want);
        // Any day of that week, Saturday too, gives the same week.
        assert_eq!(iso(store_window(at("2026-12-02T18:00:00Z"), &tz)), want);
        assert_eq!(iso(store_window(at("2026-12-06T07:59:00Z"), &tz)), want);
        // Sunday's first minute starts the next one.
        assert_eq!(
            iso(store_window(at("2026-12-06T08:00:00Z"), &tz)),
            (
                "2026-12-06T08:00:00Z".to_string(),
                "2026-12-12T08:00:00Z".to_string()
            )
        );
    }

    #[test]
    fn meeting_search_as_teams_sends_it() {
        let tz = TimeZone::get("America/Los_Angeles").unwrap();
        let now = crate::clock::parse_instant("2026-11-29T22:11:37Z").unwrap();
        let b = meeting_search_body("Design", now, &tz, "c", "l");
        let r = &b["entityRequests"][0];
        assert_eq!(r["entityType"], "Event");
        assert_eq!(r["contentSources"], json!(["Exchange"]));
        assert_eq!(r["size"], 25);
        assert_eq!(r["query"]["queryString"], "Design");
        // Teams web's request that afternoon.
        assert_eq!(
            r["filter"],
            json!({ "And": { "Filters": [
                { "Range": { "StartTime": { "lt": "2026-12-29T08:00:00.000Z" } } },
                { "Range": { "EndTime": { "gte": "2026-10-30T07:00:00.000Z" } } },
            ] } })
        );
        assert_eq!(b["scenario"]["Name"], "powerbar");
        assert_eq!(b["scenario"]["Dimensions"][0]["DimensionValue"], "Meetings");
        assert_eq!(b["timezone"], "America/Los_Angeles");
    }

    #[test]
    fn meeting_hits_keep_teams_meetings_once() {
        let result = |subject: &str, props: Option<&str>| {
            let mut src = json!({ "Subject": subject, "UID": "u" });
            if let Some(p) = props {
                src["SkypeTeamsProperties"] = json!(p);
            }
            json!({ "Id": "x", "Source": src })
        };
        // As Substrate answered "Design" for ost-test1 (2026-11-29).
        let reply = json!({ "EntitySets": [{ "ResultSets": [{ "Results": [
            result("Design review", Some(r#"{"cid":"19:ekCP@thread.tacv2","rid":1795643454739,"mid":1795643454739,"private":false}"#)),
            result("Design review", Some(r#"{"cid":"19:meeting_ZDg1@thread.v2","rid":0,"mid":0,"private":true}"#)),
            result("Design review again", Some(r#"{"cid":"19:meeting_ZDg1@thread.v2","mid":0,"private":true}"#)),
            result("OST calendar test: design review", None),
            result("Broken", Some("not json")),
        ] }] }] });
        assert_eq!(
            meeting_hits(&reply),
            [
                MeetingHit {
                    channel_id: "19:ekCP@thread.tacv2".into(),
                    message_id: "1795643454739".into(),
                    title: "Design review".into(),
                    ..Default::default()
                },
                MeetingHit {
                    chat_id: "19:meeting_ZDg1@thread.v2".into(),
                    title: "Design review".into(),
                    ..Default::default()
                },
            ]
        );
    }
}

#[cfg(test)]
#[path = "app_places_net_tests.rs"]
mod net_tests;
