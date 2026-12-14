//! Teams' "Meeting info" pane (More ▸ Meeting info, Teams' calling meeting
//! info panel), from the same data Teams uses:
//!
//! - The title, start and end, and location come from the join response's
//!   `meetingDetails` (`meetingChatProperties` subject and location,
//!   `startTime` / `endTime`).
//! - The body is the calendar event's, found by the meeting's `iCalUid`
//!   (Teams' calendar service `userEventUsingICalUId`). Its recurrence
//!   gives the schedule line of a recurring meeting.
//! - "Copy join info" copies the invitation block of that body
//!   (`div.me-email-text`), else the `WordSection1` paragraph holding the
//!   join link, else a "Join Teams meeting" link.
//!
//! The lines read as Teams writes them in en-US:
//! - "3:00 PM - 3:30 PM (30 minutes)"
//! - "November 6, 2026 at 3:00 PM - 3:30 PM" for a single meeting
//! - "Occurs every Mon - Fri @ 9:00 AM until December 31" for a series

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde_json::Value;

/// What the join response says about the meeting.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeetingInfo {
    pub title: String,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    pub location: String,
    pub ical_uid: String,
    /// The join link Teams copies (the short /meet/ link when there is
    /// one) and matches the body's paragraphs against.
    pub join_url: String,
    /// The calendar instance's subject (`meetingDetails.instanceDetails.
    /// subject`): what Teams names the meeting's notes after.
    pub instance_subject: String,
    /// The meeting's full link (`/l/meetup-join/…`, whose context names
    /// the organizer and tenant): `meetingChatProperties.meetingJoinUrl`,
    /// else the details' `joinUrl`. Controls' meeting options come from it
    /// when the meeting was joined by its short link or ID.
    pub full_join_url: String,
    /// The organizer and tenant `meetingChatProperties` names.
    pub organizer_id: String,
    pub tenant_id: String,
}

fn details(json: &Value) -> Option<&Value> {
    [
        "/meetingDetails",
        "/conversationResponse/meetingDetails",
        "/conversation/meetingDetails",
    ]
    .iter()
    .find_map(|p| json.pointer(p))
}

/// The meeting info in a join (conversation) response.
pub fn from_join_response(json: &Value) -> Option<MeetingInfo> {
    let d = details(json)?;
    // A JSON string in a one-request join's response, an object once the
    // call joins the meeting's conversation (as Teams does).
    let props: Value = match d.get("meetingChatProperties") {
        Some(Value::String(s)) => serde_json::from_str(s).unwrap_or_default(),
        Some(o @ Value::Object(_)) => o.clone(),
        _ => Value::Null,
    };
    let s = |v: &Value, k: &str| {
        v.get(k)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let time = |k: &str| {
        [d.get(k), props.get(k)]
            .into_iter()
            .flatten()
            .find_map(|t| t.as_str())
            .and_then(crate::clock::parse_instant)
    };
    Some(MeetingInfo {
        title: s(&props, "subject"),
        start: time("startTime"),
        end: time("endTime"),
        location: s(&props, "location"),
        ical_uid: [s(d, "iCalUid"), s(&props, "iCalUid")]
            .into_iter()
            .find(|u| !u.is_empty())
            .unwrap_or_default(),
        // Teams copies the short /meet/ link when the meeting has one.
        join_url: [
            s(d, "shortJoinUrl"),
            s(&props, "meetingJoinUrl"),
            s(d, "joinUrl"),
        ]
        .into_iter()
        .find(|u| !u.is_empty())
        .unwrap_or_default(),
        instance_subject: ["/instanceDetails/subject", "/eventDetails/subject"]
            .iter()
            .find_map(|p| {
                d.pointer(p)
                    .and_then(Value::as_str)
                    .filter(|t| !t.is_empty())
            })
            .unwrap_or_default()
            .to_string(),
        full_join_url: [s(&props, "meetingJoinUrl"), s(d, "joinUrl")]
            .into_iter()
            .find(|u| u.starts_with("https://teams.microsoft.com/l/meetup-join/"))
            .unwrap_or_default(),
        organizer_id: s(&props, "organizerId"),
        tenant_id: s(&props, "tenantId"),
    })
}

/// The title Teams gives a meeting's notes page (its call-meeting-notes
/// createCollabResource and getOrCreateMeetingNotes: `meetingDetails.
/// instanceDetails.subject`, else "Meeting Notes"); OST also takes the
/// meeting's own subject when the join answer has no instance (a call
/// joined by its link can lack it).
pub fn notes_title(info: &MeetingInfo) -> &str {
    if !info.instance_subject.is_empty() {
        &info.instance_subject
    } else {
        &info.title
    }
}

fn time_of_day(t: Timestamp, tz: &TimeZone) -> String {
    crate::api::regional::short_time(&t.to_zoned_datetime(tz.clone()))
}

/// Teams' `duration_full_mf` without days' seconds: "30 minutes",
/// "1 hour 30 minutes", "1 day 2 hours". Empty when it has no hours or
/// minutes (Teams then shows no hours line). In the app language, each
/// part as Teams' calendar words a meeting's days, hours and minutes
/// (duration_full_mf's several plurals have no Qt form).
fn duration_text(seconds: i64) -> String {
    use crate::i18n::tr_id_n;
    let (days, hours, mins) = (
        seconds / 86_400,
        seconds % 86_400 / 3600,
        seconds % 3600 / 60,
    );
    if hours == 0 && mins == 0 {
        return String::new();
    }
    [
        (days > 0).then(|| tr_id_n("%n days", "calendar:kaltotpef_mf", days)),
        (hours > 0).then(|| tr_id_n("%n hours", "calendar:kbbf4ppcb_mf", hours)),
        (mins > 0).then(|| tr_id_n("%n minutes", "calendar:k7zo3w10z_mf", mins)),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
}

/// "3:00 PM - 3:30 PM (30 minutes)" in `tz`.
pub fn hours_text(start: Timestamp, end: Timestamp, tz: &TimeZone) -> Option<String> {
    let d = duration_text((end - start).as_secs());
    (!d.is_empty()).then(|| {
        format!(
            "{} - {} ({d})",
            time_of_day(start, tz),
            time_of_day(end, tz)
        )
    })
}

const WEEKDAYS: [&str; 7] = [
    "sunday",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
];
const SHORT_DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const LONG_DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Teams' week-day range ("Mon - Fri") for three or more days that run
/// together (wrapping over the weekend), else None.
fn day_range(days: &[usize]) -> Option<String> {
    if days.len() < 3 {
        return None;
    }
    let mut runs = 1;
    let mut gap = false;
    let wraps = days[0] == 0 && days[days.len() - 1] == 6;
    let mut first = days[0];
    let mut last = days[days.len() - 1];
    for j in 0..days.len() - 1 {
        if days[j + 1] == days[j] + 1 {
            if gap {
                runs += 1;
                gap = false;
                first = days[j];
            }
            continue;
        }
        if !gap {
            last = days[j];
        }
        gap = true;
    }
    if (runs > 1 && !wraps) || (wraps && runs != 2) {
        return None;
    }
    Some(format!("{} - {}", SHORT_DAYS[first], SHORT_DAYS[last]))
}

/// "Mon", "Mon and Wed", "Mon, Wed and Fri" (Teams' comma and "and"
/// separators, in the app language).
fn day_list(days: &[usize]) -> String {
    use crate::i18n::{fill, tr_id};
    let names: Vec<&str> = days.iter().map(|&d| SHORT_DAYS[d]).collect();
    match names.len() {
        0 => String::new(),
        1 => names[0].to_string(),
        n => {
            let mut list = names[0].to_string();
            for d in &names[1..n - 1] {
                list = fill(&tr_id("%1, %2", "recurrence:kxaa4ql9"), &[&list, d]);
            }
            fill(
                &tr_id("%1 and %2", "recurrence:kdonowwbn"),
                &[&list, names[n - 1]],
            )
        }
    }
}

fn week_index(i: &str) -> String {
    use crate::i18n::tr_id;
    match i {
        "second" => tr_id("Second", "recurrence:k1s4mfu6g"),
        "third" => tr_id("Third", "recurrence:k9kc2048j"),
        "fourth" => tr_id("Fourth", "recurrence:kt5ryo2a"),
        "last" => tr_id("Last", "recurrence:ka7w0x6ny"),
        _ => tr_id("First", "recurrence:k6h4a5rp0"),
    }
}

/// Teams' recurrence pattern text for a Graph event's `recurrence`
/// (`pattern` and `range`), with its start time and end date: "Occurs
/// every Mon - Fri @ 9:00 AM until December 31". None for no pattern.
/// Teams' recurrence strings in the app language (its weekday and month
/// names come from Intl, here as the code writes them).
pub fn recurrence_text(recurrence: &Value, start: Timestamp, tz: &TimeZone) -> Option<String> {
    use crate::i18n::{fill, tr_id, tr_id_n};
    let p = recurrence.get("pattern")?;
    let interval = p
        .get("interval")
        .and_then(Value::as_i64)
        .filter(|&i| i > 0)
        .unwrap_or(1);
    let day_of = |name: &str| WEEKDAYS.iter().position(|d| d.eq_ignore_ascii_case(name));
    let mut days: Vec<usize> = p
        .get("daysOfWeek")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|d| d.as_str().and_then(day_of))
        .collect();
    days.sort_unstable();
    days.dedup();
    let month = p
        .get("month")
        .and_then(Value::as_u64)
        .filter(|m| (1..=12).contains(m));
    let day_of_month = p.get("dayOfMonth").and_then(Value::as_i64).unwrap_or(1);
    let index = week_index(p.get("index").and_then(Value::as_str).unwrap_or("first"));
    let first_day = days.first().map(|&d| LONG_DAYS[d]).unwrap_or("Sunday");
    let text = match p.get("type").and_then(Value::as_str)? {
        "daily" => tr_id_n("Occurs every %n days", "recurrence:kax6eqmkn_mf", interval),
        "weekly" => {
            let d = day_range(&days).unwrap_or_else(|| day_list(&days));
            fill(
                &tr_id_n(
                    "Occurs every %n weeks on %1",
                    "recurrence:k9cj429mj_mf",
                    interval,
                ),
                &[&d],
            )
        }
        "absoluteMonthly" => fill(
            &tr_id_n(
                "Occurs every %n months on day %1",
                "recurrence:k17bm8z5f_mf",
                interval,
            ),
            &[&day_of_month.to_string()],
        ),
        "relativeMonthly" => fill(
            &tr_id_n(
                "Occurs every %n months on %1 %2",
                "recurrence:k2inp9epr_mf",
                interval,
            ),
            &[&index, first_day],
        ),
        "absoluteYearly" => fill(
            &tr_id("Occurs every %1", "recurrence:k4dxpwamm"),
            &[&format!("{} {day_of_month}", MONTHS[month? as usize - 1])],
        ),
        "relativeYearly" => fill(
            &tr_id("Occurs every %1 %2 of %3", "recurrence:k4fo3tb6i"),
            &[&index, first_day, MONTHS[month? as usize - 1]],
        ),
        _ => return None,
    };
    let starttime = time_of_day(start, tz);
    let until = recurrence
        .pointer("/range/type")
        .and_then(Value::as_str)
        .filter(|t| *t == "endDate")
        .and_then(|_| recurrence.pointer("/range/endDate")?.as_str())
        .and_then(|d| crate::clock::parse_date(d, "%Y-%m-%d"));
    Some(match until {
        Some(u) => fill(
            &tr_id("%1 @ %2 until %3", "recurrence:k25q6lwga"),
            &[
                &text,
                &starttime,
                &format!("{} {}", MONTHS[u.month() as usize - 1], u.day()),
            ],
        ),
        None => fill(
            &tr_id("%1 @ %2", "recurrence:k8avt3h4l"),
            &[&text, &starttime],
        ),
    })
}

/// The schedule line of a meeting that doesn't recur: "November 6, 2026
/// at 3:00 PM - 3:30 PM".
pub fn single_schedule_text(start: Timestamp, end: Timestamp, tz: &TimeZone) -> String {
    let s = start.to_zoned_datetime(tz.clone());
    format!(
        "{} {}, {} at {} - {}",
        MONTHS[s.month() as usize - 1],
        s.day(),
        s.year(),
        time_of_day(start, tz),
        time_of_day(end, tz)
    )
}

/// The HTML between a tag's start and its matching end tag, given the
/// byte offset where its start tag begins.
fn element_inner<'a>(html: &'a str, at: usize, tag: &str) -> Option<(&'a str, usize)> {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}");
    let start = at + lower[at..].find('>')? + 1;
    let mut depth = 1;
    let mut i = start;
    while depth > 0 {
        let next_open = lower[i..].find(&open).map(|p| p + i);
        let next_close = lower[i..].find(&close).map(|p| p + i)?;
        match next_open {
            Some(o) if o < next_close => {
                depth += 1;
                i = o + open.len();
            }
            _ => {
                depth -= 1;
                if depth == 0 {
                    let end = next_close + lower[next_close..].find('>')? + 1;
                    return Some((&html[start..next_close], end));
                }
                i = next_close + close.len();
            }
        }
    }
    None
}

/// The first `<div>` whose class list has `class`.
fn find_div_with_class(html: &str, class: &str) -> Option<usize> {
    let lower = html.to_ascii_lowercase();
    let want = class.to_ascii_lowercase();
    let mut from = 0;
    while let Some(p) = lower[from..].find("<div").map(|p| p + from) {
        let tag_end = p + lower[p..].find('>')?;
        let tag = &lower[p..tag_end];
        if let Some(c) = tag.find("class=") {
            let rest = &tag[c + 6..];
            // Quoted, or (as Word writes it) bare up to a space.
            let classes = match rest.chars().next() {
                Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or(""),
                _ => rest
                    .split(|ch: char| ch.is_whitespace() || ch == '>')
                    .next()
                    .unwrap_or(""),
            };
            if classes.split_whitespace().any(|x| x == want) {
                return Some(p);
            }
        }
        from = tag_end;
    }
    None
}

/// Text with the tags taken out and the entities read (the DOM's
/// textContent; `crate::html_safe::text_content`).
pub fn text_content(html: &str) -> String {
    crate::html_safe::text_content(html)
}

/// What "Copy join info" copies, as (HTML, plain text). The HTML is the
/// organizer's, so it goes on the clipboard only as OST's sanitizer leaves
/// it (`crate::html_safe::sanitize`: no pictures from elsewhere, scripts,
/// event handlers or unsafe links), for whatever it is pasted into (round
/// 5 #9).
pub fn copy_join_info(body: &str, join_url: &str) -> (String, String) {
    let (html, text) = join_info_block(body, join_url);
    (crate::html_safe::sanitize(&html), text)
}

/// [`copy_join_info`]'s block as the invitation has it.
fn join_info_block(body: &str, join_url: &str) -> (String, String) {
    if let Some(at) = find_div_with_class(body, "me-email-text")
        && let Some((inner, _)) = element_inner(body, at, "div")
        && !inner.trim().is_empty()
    {
        return (inner.to_string(), text_content(inner));
    }
    if !join_url.is_empty()
        && let Some(at) = find_div_with_class(body, "WordSection1")
        && let Some((section, _)) = element_inner(body, at, "div")
    {
        // Its child elements, in order: the one holding the join link.
        let lower = section.to_ascii_lowercase();
        let mut i = 0;
        while let Some(p) = lower[i..].find('<').map(|p| p + i) {
            let name: String = lower[p + 1..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if name.is_empty() {
                i = p + 1;
                continue;
            }
            let Some((inner, end)) = element_inner(section, p, &name) else {
                break;
            };
            if inner.contains(join_url) {
                return (inner.to_string(), text_content(inner));
            }
            i = end;
        }
    }
    if join_url.is_empty() {
        return (String::new(), String::new());
    }
    let html = format!(
        "<div>\n    <a style=\"font-size: 18px; font-weight: 600; font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Apple Color Emoji', 'Segoe UI Emoji', 'Segoe UI Web', sans-serif; text-decoration: underline;color: #6264a7;\" href=\"{join_url}\" target=\"_blank\" rel=\"noreferrer noopener\">Join Teams meeting</a>\n  </div>"
    );
    (html, join_url.to_string())
}

/// The event body as the pane shows it: through the one sanitizer for
/// HTML from outside (`crate::html_safe`: no head, styles, scripts,
/// comments, event handlers or pictures from elsewhere; Teams keeps only
/// images it can load from its own media service, and the calendar's
/// inline ones aren't), with line breaks as spaces (Teams' meeting body
/// rendering).
///
/// The sanitizer runs last, on the result of every rewrite here (font
/// sizes, points, link text), so no rewrite can turn text into markup.
pub fn body_for_display(body: &str) -> String {
    let shaped = glue_link_text(&pt_to_px(&drop_font_sizes(
        &body.replace("\r\n", " ").replace(['\r', '\n'], " "),
    )));
    crate::html_safe::sanitize(&shaped)
}

/// Links' text wraps as Chrome wraps a URL: only after "-" and "?" (and
/// at spaces), else at the edge of the line (Teams' overflow-wrap). Qt's
/// line breaker also breaks after "/" and around "."; a word joiner
/// (U+2060) between the other characters stops that.
fn glue_link_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len() * 2);
    let lower = html.to_ascii_lowercase();
    let (mut in_tag, mut in_link, mut in_entity) = (false, false, false);
    let mut prev: Option<char> = None;
    for (i, c) in html.char_indices() {
        if c == '<' {
            in_tag = true;
            let rest = &lower[i..];
            if rest.starts_with("<a ") || rest.starts_with("<a>") {
                in_link = true;
            } else if rest.starts_with("</a") {
                in_link = false;
            }
            prev = None;
        }
        if in_link && !in_tag {
            // Not inside an entity ("&amp;" stays whole).
            if c == '&' {
                in_entity = true;
            }
            if !in_entity
                && let Some(p) = prev
                && !matches!(p, '-' | '?')
                && !p.is_whitespace()
                && !c.is_whitespace()
            {
                out.push('\u{2060}');
            }
            if c == ';' {
                in_entity = false;
            }
            prev = Some(c);
        }
        out.push(c);
        if c == '>' {
            in_tag = false;
        }
    }
    out
}

/// `<font size=…>` without its size: Outlook wraps its 11pt spans in
/// `<font size="2">`, which a browser overrides with the span's size but
/// Qt's rich text applies on top of it (as "small").
fn drop_font_sizes(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(p) = rest.to_ascii_lowercase().find("<font") {
        out.push_str(&rest[..p]);
        let end = rest[p..].find('>').map(|e| p + e + 1).unwrap_or(rest.len());
        let tag = &rest[p..end];
        let lower = tag.to_ascii_lowercase();
        match lower.find(" size=") {
            Some(a) => {
                let v = &tag[a + 6..];
                let len = match v.chars().next() {
                    Some(q @ ('"' | '\'')) => v[1..].find(q).map(|e| e + 2).unwrap_or(v.len()),
                    _ => v
                        .find(|c: char| c.is_whitespace() || c == '>')
                        .unwrap_or(v.len()),
                };
                out.push_str(&tag[..a]);
                out.push_str(&tag[a + 6 + len..]);
            }
            None => out.push_str(tag),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// Font sizes in points as CSS pixels (96 per inch), as the browser
/// renders Outlook's `font-size:11pt` (14.67 px; 15 in whole pixels).
fn pt_to_px(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(p) = rest.to_ascii_lowercase().find("font-size:") {
        let after = p + "font-size:".len();
        out.push_str(&rest[..after]);
        let tail = &rest[after..];
        let ws = tail.len() - tail.trim_start().len();
        let num: String = tail[ws..]
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let unit_at = ws + num.len();
        match num.parse::<f64>() {
            Ok(n) if tail[unit_at..].to_ascii_lowercase().starts_with("pt") => {
                // Qt's rich text takes whole pixels.
                let px = (n * 96.0 / 72.0).round();
                out.push_str(&format!("{px}px"));
                rest = &tail[unit_at + 2..];
            }
            _ => rest = tail,
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    fn utc(s: &str) -> Timestamp {
        crate::clock::parse_instant(s).unwrap()
    }

    #[test]
    fn reads_the_join_response() {
        let props = serde_json::json!({"subject":"OST calendar test: created from OST","startTime":"2026-11-06T23:00:00Z","location":"Microsoft Teams Meeting","endTime":"2026-11-06T23:30:00Z","iCalUid":"040000","meetingJoinUrl":"https://teams.microsoft.com/l/meetup-join/x"});
        let mut v = serde_json::json!({"meetingDetails":{"startTime":"2026-11-06T23:00:00Z","endTime":"2026-11-06T23:30:00Z","iCalUid":"040000","meetingChatProperties": props.to_string()}});
        let m = from_join_response(&v).unwrap();
        assert_eq!(m.title, "OST calendar test: created from OST");
        assert_eq!(m.location, "Microsoft Teams Meeting");
        assert_eq!(m.ical_uid, "040000");
        assert_eq!(m.start, Some(utc("2026-11-06T23:00:00Z")));
        assert_eq!(m.join_url, "https://teams.microsoft.com/l/meetup-join/x");
        v["meetingDetails"]["shortJoinUrl"] = "https://teams.microsoft.com/meet/29?p=a".into();
        assert_eq!(
            from_join_response(&v).unwrap().join_url,
            "https://teams.microsoft.com/meet/29?p=a"
        );
        // Joined through the meeting's conversation the properties come as
        // an object (Teams on the web, 2026-11-16).
        v["meetingDetails"]["meetingChatProperties"] = props;
        assert_eq!(
            from_join_response(&v).unwrap().title,
            "OST calendar test: created from OST"
        );
        // The notes are named after the calendar instance's subject.
        assert_eq!(
            notes_title(&from_join_response(&v).unwrap()),
            "OST calendar test: created from OST"
        );
        // The full link and the organizer (Controls' meeting options).
        assert_eq!(
            m.full_join_url,
            "https://teams.microsoft.com/l/meetup-join/x"
        );
        v["meetingDetails"]["joinUrl"] = "https://teams.microsoft.com/l/meetup-join/y".into();
        v["meetingDetails"]["meetingChatProperties"] =
            serde_json::json!({"organizerId": "o1", "tenantId": "t1"});
        let m = from_join_response(&v).unwrap();
        assert_eq!(
            (
                m.full_join_url.as_str(),
                m.organizer_id.as_str(),
                m.tenant_id.as_str()
            ),
            ("https://teams.microsoft.com/l/meetup-join/y", "o1", "t1")
        );
        // (Only a meetup-join link: the short one names no organizer.)
        v["meetingDetails"]["joinUrl"] = "https://teams.microsoft.com/meet/29?p=a".into();
        assert_eq!(from_join_response(&v).unwrap().full_join_url, "");
        v["meetingDetails"]["meetingChatProperties"] = serde_json::json!({});
        v["meetingDetails"]["instanceDetails"] =
            serde_json::json!({"subject": "OST TEST 248 agenda", "iCalUid": "040000"});
        let m = from_join_response(&v).unwrap();
        assert_eq!(
            (m.title.as_str(), notes_title(&m)),
            ("", "OST TEST 248 agenda")
        );
    }

    #[test]
    fn lines_as_teams_writes_them() {
        let pst = TimeZone::fixed(jiff::tz::offset(-8));
        let (s, e) = (utc("2026-11-06T23:00:00Z"), utc("2026-11-06T23:30:00Z"));
        assert_eq!(
            hours_text(s, e, &pst).as_deref(),
            Some("3:00 PM - 3:30 PM (30 minutes)")
        );
        assert_eq!(
            single_schedule_text(s, e, &pst),
            "November 6, 2026 at 3:00 PM - 3:30 PM"
        );
        assert_eq!(
            hours_text(s, utc("2026-11-07T00:30:00Z"), &pst).as_deref(),
            Some("3:00 PM - 4:30 PM (1 hour 30 minutes)")
        );
        assert_eq!(
            hours_text(s, utc("2026-11-08T00:00:00Z"), &pst).as_deref(),
            Some("3:00 PM - 4:00 PM (1 day 1 hour)")
        );
        // A whole day has no hours line.
        assert_eq!(hours_text(s, utc("2026-11-07T23:00:00Z"), &pst), None);
    }

    #[test]
    fn recurrence_as_teams_writes_it() {
        let pst = TimeZone::fixed(jiff::tz::offset(-8));
        let s = utc("2026-11-09T17:00:00Z");
        let r = |p: Value, range: Value| {
            recurrence_text(&serde_json::json!({"pattern": p, "range": range}), s, &pst)
        };
        let none = serde_json::json!({"type":"noEnd"});
        let weekdays = serde_json::json!({"type":"weekly","interval":1,"daysOfWeek":["monday","tuesday","wednesday","thursday","friday"]});
        assert_eq!(
            r(weekdays.clone(), none.clone()).as_deref(),
            Some("Occurs every Mon - Fri @ 9:00 AM")
        );
        assert_eq!(
            r(
                weekdays,
                serde_json::json!({"type":"endDate","endDate":"2026-12-31"})
            )
            .as_deref(),
            Some("Occurs every Mon - Fri @ 9:00 AM until December 31")
        );
        assert_eq!(r(serde_json::json!({"type":"weekly","interval":2,"daysOfWeek":["wednesday","monday"]}), none.clone()).as_deref(), Some("Occurs every other Mon and Wed @ 9:00 AM"));
        assert_eq!(
            r(
                serde_json::json!({"type":"weekly","interval":3,"daysOfWeek":["monday","tuesday"]}),
                none.clone()
            )
            .as_deref(),
            Some("Occurs every 3 weeks on Mon and Tue @ 9:00 AM")
        );
        assert_eq!(r(serde_json::json!({"type":"weekly","interval":1,"daysOfWeek":["monday","tuesday","thursday","friday"]}), none.clone()).as_deref(), Some("Occurs every Mon, Tue, Thu and Fri @ 9:00 AM"));
        // Teams' range check (197544 `O`) only lists days when it finds a
        // second run of consecutive days; three days with no two in a row
        // read as a range from the first, as Teams' code has it.
        assert_eq!(r(serde_json::json!({"type":"weekly","interval":1,"daysOfWeek":["monday","wednesday","friday"]}), none.clone()).as_deref(), Some("Occurs every Mon - Mon @ 9:00 AM"));
        // Days across the weekend need two runs to read as a range.
        assert_eq!(r(serde_json::json!({"type":"weekly","interval":1,"daysOfWeek":["saturday","sunday","monday"]}), none.clone()).as_deref(), Some("Occurs every Sun, Mon and Sat @ 9:00 AM"));
        assert_eq!(
            r(
                serde_json::json!({"type":"daily","interval":1}),
                none.clone()
            )
            .as_deref(),
            Some("Occurs daily @ 9:00 AM")
        );
        assert_eq!(
            r(
                serde_json::json!({"type":"daily","interval":4}),
                none.clone()
            )
            .as_deref(),
            Some("Occurs every 4 days @ 9:00 AM")
        );
        assert_eq!(
            r(
                serde_json::json!({"type":"absoluteMonthly","interval":1,"dayOfMonth":15}),
                none.clone()
            )
            .as_deref(),
            Some("Occurs every month on day 15 @ 9:00 AM")
        );
        assert_eq!(r(serde_json::json!({"type":"relativeMonthly","interval":2,"daysOfWeek":["tuesday"],"index":"last"}), none.clone()).as_deref(), Some("Occurs every other month on Last Tuesday @ 9:00 AM"));
        assert_eq!(
            r(
                serde_json::json!({"type":"absoluteYearly","interval":1,"month":11,"dayOfMonth":9}),
                none.clone()
            )
            .as_deref(),
            Some("Occurs every November 9 @ 9:00 AM")
        );
        assert_eq!(r(serde_json::json!({"type":"relativeYearly","interval":1,"month":11,"daysOfWeek":["monday"],"index":"second"}), none).as_deref(), Some("Occurs every Second Monday of November @ 9:00 AM"));
        assert_eq!(recurrence_text(&Value::Null, s, &pst), None);
    }

    #[test]
    fn copies_the_invitation_block() {
        let body = r#"<html><head><style>p{}</style></head><body><div class="x"><div style="max-width: 1024px" class="me-email-text" lang="en-US"><div>Microsoft Teams meeting</div><div>Join: <a href="https://teams.microsoft.com/meet/1">link</a></div></div></div></body></html>"#;
        let (html, text) = copy_join_info(body, "https://teams.microsoft.com/meet/1");
        assert_eq!(
            html,
            r#"<div>Microsoft Teams meeting</div><div>Join: <a href="https://teams.microsoft.com/meet/1">link</a></div>"#
        );
        assert_eq!(text, "Microsoft Teams meetingJoin: link");
        let word = r#"<div class=WordSection1><p>Agenda</p><p>Join: <a href="https://j/1">https://j/1</a></p></div>"#;
        assert_eq!(copy_join_info(word, "https://j/1").1, "Join: https://j/1");
        let (html, text) = copy_join_info("<p>no invite</p>", "https://j/2");
        assert!(html.contains(">Join Teams meeting</a>") && html.contains("href=\"https://j/2\""));
        assert_eq!(text, "https://j/2");
        assert_eq!(copy_join_info("", ""), (String::new(), String::new()));
        // The organizer's markup is sanitized before it is copied:
        // pictures from elsewhere, handlers and script links go; the text
        // and the join link stay.
        let hostile = r#"<div class="me-email-text"><div onmouseover="x()">Join: <a href="https://teams.microsoft.com/meet/1">link</a><img src="https://tracker.example/p.png" alt="logo"><a href="javascript:alert(1)">bad</a><script>evil()</script></div></div>"#;
        let (html, text) = copy_join_info(hostile, "https://teams.microsoft.com/meet/1");
        assert!(
            html.contains(r#"<a href="https://teams.microsoft.com/meet/1">link</a>"#),
            "{html}"
        );
        for gone in [
            "tracker.example",
            "onmouseover",
            "javascript:",
            "<script",
            "evil()",
        ] {
            assert!(!html.contains(gone), "{gone}: {html}");
        }
        assert!(text.contains("Join: link"), "{text}");
        // A join address that would close the attribute stays inside it.
        let (html, _) = copy_join_info("", "https://j/3\" onclick=\"x");
        assert!(!html.contains("onclick"), "{html}");
    }

    #[test]
    fn body_shown_without_styles_or_pictures() {
        let body = "<html><head><style>.a{}</style></head><body><!-- c --><font size=\"2\"><span style=\"font-size:11pt;\">Hi<br>\r\nthere<img src=\"cid:1\"></span></font></body></html>";
        assert_eq!(
            body_for_display(body),
            "<font><span style=\"font-size:15px\">Hi<br> there</span></font>"
        );
        // H-04: a comment splitting `style` made a live style block, and
        // attributes were never stripped.
        let crafted = "<st<!--x-->yle>p{background:url(https://e.example/s)}</style>\
                       <table background=\"https://e.example/t\"><tr><td style=\"background-image:url(file:///etc/x)\" onclick=\"x\">a</td></tr></table>\
                       <img src=\"https://e.example/i\"><a href=\"javascript:alert(1)\">j</a><svg><image href=\"https://e.example/v\"/></svg>";
        let shown = body_for_display(crafted);
        for bad in [
            "url(file",
            "background-image",
            "background=",
            "onclick",
            "<img",
            "javascript",
            "<svg",
            "<style",
            "e.example/v",
        ] {
            assert!(!shown.contains(bad), "{bad} in {shown}");
        }
        assert!(
            shown.contains("<table><tr><td>a</td></tr></table>"),
            "{shown}"
        );
        assert_eq!(
            glue_link_text("Join: <a href=\"https://x/1\">h/1-a?b&amp;c</a> c/d"),
            "Join: <a href=\"https://x/1\">h\u{2060}/\u{2060}1\u{2060}-a\u{2060}?b&amp;\u{2060}c</a> c/d"
        );
        assert_eq!(
            drop_font_sizes("<font size=2 color=\"red\">a</font>"),
            "<font color=\"red\">a</font>"
        );
        assert_eq!(
            pt_to_px("<p style=\"font-size: 10.5pt\">a</p><p style=\"font-size:12px\">"),
            "<p style=\"font-size:14px\">a</p><p style=\"font-size:12px\">"
        );
    }

    /// A rewrite of the body (here the font size's) can't turn the body's
    /// text into markup: the sanitizer runs on the rewritten result
    /// (TASK-0582). The title's ` size="` once took the title's closing
    /// quote and the tag's `>` with it, and the text after became a style
    /// that loaded a picture from anywhere.
    #[test]
    fn rewritten_body_text_stays_text() {
        for body in [
            r#"<p><font title="a size=">" style="background-image:url(https://attacker.example/t.png)" b=<br>x</font></p>"#,
            r#"<p><font data-x="a size=">" style="background:url(https://attacker.example/t.png)" b=<br>x</font></p>"#,
            r#"<p><font title='a size='>' style='background-image:url(https://attacker.example/t.png)' b=<br>x</font></p>"#,
            r#"<p><font face="Arial" size=">" style="background-image:url(https://attacker.example/t.png)" b=<br>x</font></p>"#,
            r#"<p><font title="font-size:1pt size=">" style="background-image:url(https://attacker.example/t.png)" b=<br>x</font></p>"#,
        ] {
            let shown = body_for_display(body);
            for bad in ["attacker.example", "url(", "background"] {
                assert!(!shown.contains(bad), "{bad} in {shown} (from {body})");
            }
            // As the sanitizer leaves it, it stays the same.
            assert_eq!(crate::html_safe::sanitize(&shown), shown, "{body}");
        }
    }
}
