//! A person's profile card, as Teams' Live Persona Card fills it (measured
//! on winpc 2026-11-10): who they are and how to reach them (Graph user),
//! their manager and the people reporting to them, and when they're free
//! with their working hours and time zone (Graph getSchedule).

use anyhow::{Context, Result};

use super::client::TeamsClient;

/// The fields the card shows.
const SELECT: &str = "id,displayName,givenName,surname,jobTitle,department,mail,userPrincipalName,imAddresses,businessPhones,mobilePhone,officeLocation,companyName,city,state,country,streetAddress,postalCode,preferredLanguage";

/// One person in the card's organization section.
fn person(v: &serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": v["id"],
        "name": v["displayName"],
        "jobTitle": v["jobTitle"],
        "mri": v["id"].as_str().map(crate::identity::work_user_mri),
    })
}

/// Where the card's parts come from: Graph (a fake in tests).
trait CardSource {
    async fn get(&self, path: &str) -> Result<serde_json::Value>;
    /// None when Graph says there is none (404).
    async fn get_opt(&self, path: &str) -> Result<Option<serde_json::Value>>;
    async fn post(&self, path: &str, body: &serde_json::Value) -> Result<serde_json::Value>;
}

struct Graph<'a>(&'a TeamsClient);

impl CardSource for Graph<'_> {
    async fn get(&self, path: &str) -> Result<serde_json::Value> {
        self.0
            .graph_get(path)
            .await?
            .json()
            .await
            .context("Profile reply")
    }
    async fn get_opt(&self, path: &str) -> Result<Option<serde_json::Value>> {
        match self.0.graph_get_opt(path).await? {
            Some(r) => Ok(Some(r.json().await?)),
            None => Ok(None),
        }
    }
    async fn post(&self, path: &str, body: &serde_json::Value) -> Result<serde_json::Value> {
        Ok(self.0.graph_post(path, body).await?.json().await?)
    }
}

/// Everything the card shows for the user `oid` (an AAD object id), as
/// JSON: the profile, `manager`, `reports`, and `schedule` (workingHours
/// and the free/busy view for the next day), each left out when Graph
/// won't say.
pub async fn profile_card(client: &TeamsClient, oid: &str) -> Result<serde_json::Value> {
    card_from(&Graph(client), oid).await
}

/// The card from `src`: your mail, their profile, manager and reports are
/// asked for at once (review M-4: one after another they added 300-400
/// ms), then both schedules.
async fn card_from(src: &impl CardSource, oid: &str) -> Result<serde_json::Value> {
    anyhow::ensure!(
        oid.len() == 36 && oid.chars().all(|c| c.is_ascii_hexdigit() || c == '-'),
        "Not a user id: {oid}"
    );
    let user = format!("/users/{oid}?$select={SELECT}");
    let manager = format!("/users/{oid}/manager?$select=id,displayName,jobTitle");
    let reports = format!("/users/{oid}/directReports?$select=id,displayName,jobTitle");
    let (me, profile, manager, reports) = tokio::join!(
        src.get("/me?$select=mail,userPrincipalName"),
        src.get(&user),
        src.get_opt(&manager),
        src.get(&reports),
    );
    let my_mail = me.ok().and_then(|v| {
        v["mail"]
            .as_str()
            .or(v["userPrincipalName"].as_str())
            .map(str::to_string)
    });
    let mut card = profile?;
    if let Ok(Some(m)) = manager {
        card["manager"] = person(&m);
    }
    if let Ok(v) = reports {
        card["reports"] = serde_json::Value::Array(
            v["value"]
                .as_array()
                .into_iter()
                .flatten()
                .map(person)
                .collect(),
        );
    }
    if let Some(mail) = card["mail"].as_str().or(card["userPrincipalName"].as_str()) {
        let now = jiff::Timestamp::now();
        let schedules: Vec<String> = [Some(mail.to_string()), my_mail.clone()]
            .into_iter()
            .flatten()
            .collect();
        let body = serde_json::json!({
            "schedules": schedules,
            "startTime": { "dateTime": crate::clock::format(now, "%Y-%m-%dT%H:%M:%S"), "timeZone": "UTC" },
            "endTime": { "dateTime": crate::clock::format(now + crate::clock::days(2), "%Y-%m-%dT%H:%M:%S"), "timeZone": "UTC" },
            "availabilityViewInterval": 30,
        });
        if let Ok(v) = src.post("/me/calendar/getSchedule", &body).await
            && let Some(s) = v["value"].get(0)
        {
            card["schedule"] = serde_json::json!({
                "start": crate::clock::rfc3339(now),
                "view": s["availabilityView"],
                "workingHours": s["workingHours"],
                "items": s["scheduleItems"],
                // Yours, to say "Same time zone as you".
                "myTimeZone": v["value"].get(1).map(|m| m["workingHours"]["timeZone"]["name"].clone()),
            });
        }
    }
    Ok(card)
}

/// Teams' Live Persona Card org chart query (Loki OrgExplorer,
/// `useOrgExplorerQueryRef_OrganizationQuery`, captured on winpc 2026-11-20),
/// cut to the fields the Organization tab draws.
const ORG_QUERY: &str = "query useOrgExplorerQueryRef_OrganizationQuery($personIds: OneGQL_PersonIdsInput!, $directsToLoad: Int!, $worksWithToLoad: Int!, $isMto: Boolean = false) {
  orgexplorer {
    personInFocusV2(personIds: $personIds, isMto: $isMto) {
      aadObjectId fullName isMe email jobTitle department location directReportsCount transitiveReportsCount id
      presence { availability calendarData { isOutOfOffice } id }
      managerChainTopToBottom(first: 100) { nodes { aadObjectId fullName email jobTitle location directReportsCount transitiveReportsCount presence { availability calendarData { isOutOfOffice } id } id } }
      directs(first: $directsToLoad) { edges { node { aadObjectId fullName email jobTitle location directReportsCount transitiveReportsCount presence { availability calendarData { isOutOfOffice } id } id } } pageInfo { endCursor hasNextPage } }
      workingWith(first: $worksWithToLoad) { nodes { aadObjectId fullName email jobTitle location presence { availability calendarData { isOutOfOffice } id } id } }
    }
  }
}";

/// One person of Loki's org chart as the card draws them.
fn org_person(v: &serde_json::Value) -> serde_json::Value {
    let oid = v["aadObjectId"].as_str().unwrap_or_default();
    serde_json::json!({
        "id": oid,
        "mri": crate::identity::work_user_mri(oid),
        "name": v["fullName"],
        "jobTitle": v["jobTitle"].as_str().unwrap_or_default(),
        "location": v["location"].as_str().unwrap_or_default(),
        "email": v["email"],
        "reports": v["transitiveReportsCount"].as_i64().unwrap_or(0),
        "directs": v["directReportsCount"].as_i64().unwrap_or(0),
        "availability": v["presence"]["availability"].as_str().unwrap_or_default(),
        "outOfOffice": v["presence"]["calendarData"]["isOutOfOffice"].as_bool().unwrap_or(false),
        "isMe": v["isMe"].as_bool().unwrap_or(false),
    })
}

/// The org chart Teams draws from a Loki answer: the person in focus, their
/// manager chain (top first), the people reporting to them and the people
/// they work with. Multipart (deferred) answers are merged first.
pub fn org_from(body: &str) -> Option<serde_json::Value> {
    let mut root: Option<serde_json::Value> = None;
    // A plain JSON answer, or `multipart/mixed` parts each with a JSON body.
    let parts: Vec<&str> = if body.trim_start().starts_with('{') {
        vec![body]
    } else {
        body.split("\r\n---").chain(std::iter::empty()).collect()
    };
    for part in parts {
        let Some(at) = part.find('{') else { continue };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(
            part[at..]
                .trim_end()
                .trim_end_matches("-----")
                .trim_end_matches("---")
                .trim(),
        ) else {
            continue;
        };
        if let Some(d) = v.get("data") {
            root = Some(d.clone());
        }
        for inc in v["incremental"].as_array().into_iter().flatten() {
            let (Some(r), Some(path)) = (root.as_mut(), inc["path"].as_array()) else {
                continue;
            };
            let mut at = r;
            for p in path {
                at = match p {
                    serde_json::Value::String(k) => &mut at[k.as_str()],
                    serde_json::Value::Number(n) => &mut at[n.as_u64().unwrap_or(0) as usize],
                    _ => at,
                };
            }
            if let (Some(dst), Some(src)) = (at.as_object_mut(), inc["data"].as_object()) {
                for (k, val) in src {
                    dst.insert(k.clone(), val.clone());
                }
            }
        }
    }
    let p = root?.pointer("/orgexplorer/personInFocusV2")?.clone();
    Some(serde_json::json!({
        "focus": org_person(&p),
        "managers": p["managerChainTopToBottom"]["nodes"].as_array().into_iter().flatten().map(org_person).collect::<Vec<_>>(),
        "directs": p["directs"]["edges"].as_array().into_iter().flatten().map(|e| org_person(&e["node"])).collect::<Vec<_>>(),
        "worksWith": p["workingWith"]["nodes"].as_array().into_iter().flatten().map(org_person).collect::<Vec<_>>(),
    }))
}

/// A person's org chart as Teams' card asks Loki for it (`POST https://
/// {region}.loki.delve.office.com/api/v2/graphql?operationName=
/// useOrgExplorerQueryRef_OrganizationQuery`, a Loki token: Teams'
/// lokiTokenResourceUrl https://loki.delve.office.com/).
pub async fn org_chart(client: &TeamsClient, oid: &str, smtp: &str) -> Result<serde_json::Value> {
    anyhow::ensure!(uuid::Uuid::parse_str(oid).is_ok(), "Not a user id: {oid}");
    let token =
        crate::auth::oauth::access_token_for("https://loki.delve.office.com//.default").await?;
    let body = serde_json::json!({
        "operationName": "useOrgExplorerQueryRef_OrganizationQuery",
        "variables": { "personIds": { "aadObjectId": oid, "smtp": smtp }, "directsToLoad": 20, "worksWithToLoad": 25, "isMto": false },
        "query": ORG_QUERY,
    });
    let mut last = None;
    for host in [loki_host(), "https://loki.delve.office.com".to_string()] {
        let r = client
            .http()
            .post(format!(
                "{host}/api/v2/graphql?operationName=useOrgExplorerQueryRef_OrganizationQuery"
            ))
            .bearer_auth(&token)
            .header("accept", "application/json")
            .header("x-clientfeature", "LivePersonaCard")
            .header("x-clienttype", "Teams")
            .header("x-clientscenario", "GetOrgExplorerV2")
            .header(
                "scenariotag",
                "Teams_useOrgExplorerQueryRef_OrganizationQuery",
            )
            .json(&body)
            .send()
            .await;
        match r {
            Ok(r) if r.status().is_success() => {
                let text = r.text().await?;
                return org_from(&text).context("Org chart reply");
            }
            Ok(r) => last = Some(anyhow::anyhow!("Org chart: {}", r.status())),
            Err(e) => last = Some(e.into()),
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("Org chart")))
}

/// Loki's regional host (`https://nam.loki.delve.office.com` for a North
/// American tenant, as Teams' card calls it).
fn loki_host() -> String {
    let region = std::env::var("OST_LOKI_REGION").unwrap_or_else(|_| "nam".to_string());
    format!("https://{region}.loki.delve.office.com")
}

/// Their schedule as Teams' card reads it (Loki `/api/v1/schedule`,
/// captured on winpc 2026-11-30): `nextAvailability` {utcDateTime,
/// currentStatus, nextStatus} and `workingHoursCalendar` {daysOfWeek,
/// startTime, endTime, timeZone {offset, name}}. Teams sends it as a POST
/// with `ConvertGetPost=true` (its CORS form); Loki also answers the GET.
pub async fn loki_schedule(
    client: &TeamsClient,
    oid: &str,
    smtp: &str,
) -> Result<serde_json::Value> {
    anyhow::ensure!(uuid::Uuid::parse_str(oid).is_ok(), "Not a user id: {oid}");
    let token =
        crate::auth::oauth::access_token_for("https://loki.delve.office.com//.default").await?;
    let mri = crate::identity::work_user_mri(oid);
    let persona = serde_json::json!({ "userId": mri, "isSharedChannel": false }).to_string();
    let mut last = None;
    for host in [loki_host(), "https://loki.delve.office.com".to_string()] {
        let mut url = url::Url::parse(&format!("{host}/api/v1/schedule"))?;
        url.query_pairs_mut()
            .append_pair("hostAppPersonaId", &persona)
            .append_pair("teamsMri", &mri)
            .append_pair("smtp", smtp)
            .append_pair("personaType", "User");
        let r = client
            .http()
            .get(url)
            .bearer_auth(&token)
            .header("accept", "application/json")
            .header("x-clientfeature", "LivePersonaCard")
            .header("x-clienttype", "Teams")
            .header("x-clientarchitectureversion", "v2")
            .header("x-clientscenario", "Schedule")
            .header("x-hostappplatform", "Desktop")
            .send()
            .await;
        match r {
            Ok(r) if r.status().is_success() => {
                return r.json().await.context("Schedule reply");
            }
            Ok(r) => last = Some(anyhow::anyhow!("Schedule: {}", r.status())),
            Err(e) => last = Some(e.into()),
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("Schedule")))
}

/// Seconds into the day of "HH:MM[:SS[.fff]]" (Teams' card reads hours
/// 00–23 and minutes 00–59; the seconds' whole part).
fn day_seconds(s: &str) -> Option<i64> {
    let mut p = s.split(':');
    let (h, m) = (p.next()?, p.next()?);
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    if !(0..24).contains(&h) || !(0..60).contains(&m) {
        return None;
    }
    let s = match p.next() {
        Some(x) => x.split('.').next().unwrap_or("0").parse::<i64>().ok()?,
        None => 0,
    };
    Some(h * 3600 + m * 60 + s)
}

fn time_seconds(t: jiff::civil::Time) -> i64 {
    i64::from(t.hour()) * 3600 + i64::from(t.minute()) * 60 + i64::from(t.second())
}

/// A schedule time ("2026-11-30T16:00:00", UTC without its Z).
fn schedule_instant(s: &str) -> Option<jiff::Timestamp> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if s.ends_with('Z') || s.contains('+') {
        crate::clock::parse_instant(s)
    } else {
        crate::clock::parse_instant(&format!("{s}Z"))
    }
}

/// What Teams' card says after their status: "Free at {time}", "Free on
/// {date}", "Free until {time}", "Free all day", "Out of office" or "Out of
/// office until {date}" (the live persona card's rich availability, module
/// 15713 `QL`, read 2026-11-30). `kind` is one of freeAt, freeOn,
/// freeUntil, freeAllDay, outOfOffice, outOfOfficeUntil; `at` is the moment
/// to name, shown as a time when it's today (in `now`'s zone) and as a date
/// otherwise. `schedule` is Loki's answer (see `loki_schedule`).
///
/// - Out of office: until the status changes when they're Oof now, else
///   just "Out of office".
/// - Today not one of their working days: free on the next one.
/// - Before their working hours (their time): free at today's start.
/// - After them: free on the next working day.
/// - In them: busy now, free at the status change (free on the next working
///   day when that is at or after the end of their day); free now, free
///   until the change when they're busy or Oof next, else free all day.
///
/// Which zone each step reads is Teams', on purpose: "today" and the next
/// working day are the viewer's calendar days (`new Date().getDay()`),
/// before/after hours compare the person's own wall time with their hours,
/// and "busy past the end of their day" compares the change's time of day
/// in the viewer's zone (`getHours()` on the change). For two people in
/// different zones that can name another day than the person's own
/// calendar would; the card says what Teams' card says.
pub fn next_availability(
    now: &jiff::ZonedDateTime,
    schedule: &serde_json::Value,
    out_of_office: bool,
) -> Option<(&'static str, Option<jiff::Timestamp>)> {
    let next = &schedule["nextAvailability"];
    let wh = &schedule["workingHoursCalendar"];
    let current = next["currentStatus"].as_str();
    let upcoming = next["nextStatus"].as_str();
    let change = next["utcDateTime"].as_str();
    if out_of_office {
        let until = (current == Some("Oof"))
            .then(|| change.and_then(schedule_instant))
            .flatten();
        return Some(match until {
            Some(t) => ("outOfOfficeUntil", Some(t)),
            None => ("outOfOffice", None),
        });
    }
    if (current == Some("Unknown") && upcoming == Some("Unknown")) || change.is_none() {
        return None;
    }
    let offset = wh["timeZone"]["offset"].as_f64()?;
    let days: Vec<String> = wh["daysOfWeek"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|d| d.as_str().map(str::to_ascii_lowercase))
        .collect();
    if days.is_empty() {
        return None;
    }
    const NAMES: [&str; 7] = [
        "sunday",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
    ];
    let works = |d: jiff::civil::Date| {
        days.iter()
            .any(|x| x == NAMES[d.weekday().to_sunday_zero_offset() as usize])
    };
    let tz = now.time_zone().clone();
    let local = |t: jiff::Timestamp| t.to_zoned_datetime(tz.clone());
    // Their next working day after today, at this time of day.
    let next_day = (1..=7)
        .map(|k| crate::clock::add_days(now.date(), k))
        .find(|d| works(*d))
        .and_then(|d| crate::clock::earliest(&tz, d.to_datetime(now.time())))
        .map(|z| z.timestamp());
    if !works(now.date()) {
        return Some(("freeOn", next_day));
    }
    let theirs = jiff::tz::Offset::from_seconds((offset * 3600.0).round() as i32).ok()?;
    let their_now = theirs.to_datetime(now.timestamp());
    let their_secs = time_seconds(their_now.time());
    let start = wh["startTime"].as_str().and_then(day_seconds);
    let end = wh["endTime"].as_str().and_then(day_seconds);
    // Today's start (their date), as a moment.
    let start_at = start.and_then(|s| {
        let t = jiff::civil::Time::new((s / 3600) as i8, (s % 3600 / 60) as i8, (s % 60) as i8, 0)
            .ok()?;
        theirs.to_timestamp(their_now.date().to_datetime(t)).ok()
    });
    if let (Some(s), Some(at)) = (start, start_at)
        && their_secs < s
    {
        let kind = if local(at).date() == now.date() {
            "freeAt"
        } else {
            "freeOn"
        };
        return Some((kind, Some(at)));
    }
    if end.is_some_and(|e| their_secs >= e) {
        // Teams' card compares only weekdays here (`D.getDay() ===
        // e.getDay()`): someone who works one day a week, looked at after
        // that day's hours, reads "Free at {today's start}" in Teams too.
        let same_weekday = next_day.is_some_and(|d| local(d).weekday() == now.weekday());
        return Some(match start_at {
            Some(at) if same_weekday => ("freeAt", Some(at)),
            _ => ("freeOn", next_day),
        });
    }
    let at = change.and_then(schedule_instant);
    match current {
        Some("Busy") => {
            let at = at?;
            Some(
                if end.is_some_and(|e| time_seconds(local(at).time()) >= e) {
                    ("freeOn", next_day)
                } else {
                    ("freeAt", Some(at))
                },
            )
        }
        Some("Free") if matches!(upcoming, Some("Busy" | "Oof")) => Some(("freeUntil", Some(at?))),
        Some("Free") => Some(("freeAllDay", None)),
        _ => None,
    }
}

/// When someone is next free, from a getSchedule availability view (one
/// digit per 30 minutes from `start`: 0 free, 1 tentative, 2 busy, 3 out of
/// office, 4 working elsewhere): the start of the first free slot after a
/// busy one, or None when free now or never in the window.
pub fn next_free(view: &str, start: jiff::Timestamp) -> Option<jiff::Timestamp> {
    if view.starts_with('0') {
        return None;
    }
    view.find('0')
        .map(|i| start + jiff::SignedDuration::from_mins(30 * i as i64))
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// A fake Graph whose four first requests only answer once all four
    /// are waiting (so the card can only finish if it asks at once).
    struct Fake {
        gate: tokio::sync::Barrier,
        posted: std::sync::Mutex<Vec<serde_json::Value>>,
    }

    impl CardSource for Fake {
        async fn get(&self, path: &str) -> Result<serde_json::Value> {
            self.gate.wait().await;
            Ok(if path.starts_with("/me?") {
                serde_json::json!({ "mail": "me@contoso.com" })
            } else if path.contains("/directReports") {
                serde_json::json!({ "value": [{ "id": "r1", "displayName": "Report" }] })
            } else {
                serde_json::json!({ "id": "x", "displayName": "Them", "mail": "them@contoso.com" })
            })
        }
        async fn get_opt(&self, _: &str) -> Result<Option<serde_json::Value>> {
            self.gate.wait().await;
            Ok(Some(
                serde_json::json!({ "id": "m1", "displayName": "Boss" }),
            ))
        }
        async fn post(&self, _: &str, body: &serde_json::Value) -> Result<serde_json::Value> {
            self.posted.lock().unwrap().push(body.clone());
            Ok(serde_json::json!({ "value": [{ "availabilityView": "00", "workingHours": {} }] }))
        }
    }

    /// The card's independent requests run together (review M-4), and the
    /// card still has every part.
    #[tokio::test]
    async fn profile_card_asks_at_once() {
        let fake = Fake {
            gate: tokio::sync::Barrier::new(4),
            posted: Default::default(),
        };
        let oid = "11111111-2222-3333-4444-555555555555";
        let card = tokio::time::timeout(std::time::Duration::from_secs(5), card_from(&fake, oid))
            .await
            .expect("the requests ran one after another")
            .unwrap();
        assert_eq!(card["displayName"], "Them");
        assert_eq!(card["manager"]["name"], "Boss");
        assert_eq!(card["reports"][0]["name"], "Report");
        assert_eq!(card["schedule"]["view"], "00");
        let schedules = fake.posted.lock().unwrap()[0]["schedules"].clone();
        assert_eq!(
            schedules,
            serde_json::json!(["them@contoso.com", "me@contoso.com"])
        );
        // Not a user id: refused before any request.
        assert!(card_from(&fake, "x").await.is_err());
    }

    #[test]
    fn org_chart_merges_lokis_deferred_parts() {
        // Shaped as Loki answered for OST Test 1 (2026-11-20).
        let body = "\r\n---\r\nContent-Type: application/json; charset=utf-8\r\n\r\n{\"data\":{\"orgexplorer\":{\"personInFocusV2\":{\"aadObjectId\":\"a1\",\"fullName\":\"OST Test 1\",\"transitiveReportsCount\":0,\"directReportsCount\":0,\"managerChainTopToBottom\":{\"nodes\":[{\"aadObjectId\":\"b2\",\"fullName\":\"OST Test 2\",\"transitiveReportsCount\":1,\"directReportsCount\":1}]},\"directs\":{\"edges\":[]}}}},\"hasNext\":true}\r\n---\r\nContent-Type: application/json; charset=utf-8\r\n\r\n{\"incremental\":[{\"data\":{\"presence\":{\"availability\":\"Offline\"}},\"path\":[\"orgexplorer\",\"personInFocusV2\",\"managerChainTopToBottom\",\"nodes\",0]},{\"data\":{\"workingWith\":{\"nodes\":[{\"aadObjectId\":\"c3\",\"fullName\":\"OST Test 3\"}]}},\"path\":[\"orgexplorer\",\"personInFocusV2\"]}],\"hasNext\":false}\r\n-----\r\n";
        let o = org_from(body).unwrap();
        assert_eq!(o["focus"]["name"], "OST Test 1");
        assert_eq!(o["managers"][0]["name"], "OST Test 2");
        assert_eq!(o["managers"][0]["availability"], "Offline");
        assert_eq!(o["managers"][0]["reports"], 1);
        assert_eq!(o["worksWith"][0]["mri"], "8:orgid:c3");
        assert_eq!(o["directs"].as_array().unwrap().len(), 0);
        let plain = org_from("{\"data\":{\"orgexplorer\":{\"personInFocusV2\":{\"aadObjectId\":\"a1\",\"fullName\":\"X\"}}}}").unwrap();
        assert_eq!(plain["focus"]["name"], "X");
    }

    /// Loki's schedule as it answered for OST Test 2 (2026-11-30), with the
    /// status fields given.
    fn loki(current: &str, next: &str, change: &str) -> serde_json::Value {
        serde_json::json!({
            "nextAvailability": { "utcDateTime": change, "currentStatus": current, "nextStatus": next },
            "workingHoursCalendar": {
                "daysOfWeek": ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"],
                "startTime": "08:00:00.0000000", "endTime": "17:00:00.0000000",
                "timeZone": { "offset": -8.0, "name": "Pacific Standard Time" },
            }
        })
    }

    /// A Pacific (UTC-8) wall time.
    fn pst(s: &str) -> jiff::ZonedDateTime {
        let tz = jiff::tz::TimeZone::fixed(jiff::tz::Offset::from_seconds(-8 * 3600).unwrap());
        crate::clock::earliest(&tz, crate::clock::parse_naive(s, "%Y-%m-%dT%H:%M").unwrap())
            .unwrap()
    }

    fn next(now: &str, s: &serde_json::Value, ooo: bool) -> Option<(&'static str, Option<String>)> {
        let now = pst(now);
        next_availability(&now, s, ooo).map(|(k, at)| {
            (
                k,
                at.map(|t| {
                    crate::clock::format(
                        &t.to_zoned_datetime(now.time_zone().clone()),
                        "%a %Y-%m-%d %H:%M",
                    )
                }),
            )
        })
    }

    #[test]
    fn next_availability_is_teams_rich_availability() {
        let free = loki("Free", "Free", "0001-01-01T00:00:00");
        // Sunday evening (the audit's case): free on Monday, shown as a date.
        assert_eq!(
            next("2026-11-29T21:11", &free, false),
            Some(("freeOn", Some("Mon 2026-11-30 21:11".into())))
        );
        // Monday before 8: free at today's start.
        assert_eq!(
            next("2026-11-30T00:08", &free, false),
            Some(("freeAt", Some("Mon 2026-11-30 08:00".into())))
        );
        // Monday after 5 and Friday after 5: the next working day.
        assert_eq!(
            next("2026-11-30T18:00", &free, false),
            Some(("freeOn", Some("Tue 2026-12-01 18:00".into())))
        );
        assert_eq!(
            next("2026-12-04T17:00", &free, false),
            Some(("freeOn", Some("Mon 2026-12-07 17:00".into())))
        );
        // In working hours, free now and later: free all day.
        assert_eq!(
            next("2026-11-30T12:00", &free, false),
            Some(("freeAllDay", None))
        );
        // Free now, busy at 2 PM: free until then.
        let until = loki("Free", "Busy", "2026-11-30T22:00:00");
        assert_eq!(
            next("2026-11-30T12:00", &until, false),
            Some(("freeUntil", Some("Mon 2026-11-30 14:00".into())))
        );
        // Busy until 1 PM: free at 1; busy past the end of the day: free tomorrow.
        let busy = loki("Busy", "Free", "2026-11-30T21:00:00");
        assert_eq!(
            next("2026-11-30T12:00", &busy, false),
            Some(("freeAt", Some("Mon 2026-11-30 13:00".into())))
        );
        let late = loki("Busy", "Free", "2026-12-01T02:00:00");
        assert_eq!(
            next("2026-11-30T12:00", &late, false),
            Some(("freeOn", Some("Tue 2026-12-01 12:00".into())))
        );
        // Out of office: until the change when Oof now.
        let oof = loki("Oof", "Free", "2026-12-02T16:00:00");
        assert_eq!(
            next("2026-11-30T12:00", &oof, true),
            Some(("outOfOfficeUntil", Some("Wed 2026-12-02 08:00".into())))
        );
        assert_eq!(
            next("2026-11-30T12:00", &free, true),
            Some(("outOfOffice", None))
        );
        // Nothing known: nothing said.
        assert_eq!(
            next(
                "2026-11-30T12:00",
                &loki("Unknown", "Unknown", "0001-01-01T00:00:00"),
                false
            ),
            None
        );
        let mut no_zone = free.clone();
        no_zone["workingHoursCalendar"]["timeZone"] = serde_json::json!({});
        assert_eq!(next("2026-11-30T12:00", &no_zone, false), None);
    }

    #[test]
    fn next_availability_reads_their_working_hours_in_their_zone() {
        // They work 8–5 Eastern (UTC-5): at 6 AM Pacific (9 Eastern) they're
        // in working hours; at 3 PM Pacific (6 Eastern) they're done.
        let mut east = loki("Free", "Free", "0001-01-01T00:00:00");
        east["workingHoursCalendar"]["timeZone"]["offset"] = serde_json::json!(-5.0);
        assert_eq!(
            next("2026-11-30T06:00", &east, false),
            Some(("freeAllDay", None))
        );
        assert_eq!(
            next("2026-11-30T15:00", &east, false),
            Some(("freeOn", Some("Tue 2026-12-01 15:00".into())))
        );
        // At 4 AM Pacific (7 Eastern): free at 8 Eastern, 5 AM here.
        assert_eq!(
            next("2026-11-30T04:00", &east, false),
            Some(("freeAt", Some("Mon 2026-11-30 05:00".into())))
        );
        // Only Mondays, after hours on a Monday: Teams' weekday-only check
        // names today's start.
        let mut mondays = loki("Free", "Free", "0001-01-01T00:00:00");
        mondays["workingHoursCalendar"]["daysOfWeek"] = serde_json::json!(["Monday"]);
        assert_eq!(
            next("2026-11-30T18:00", &mondays, false),
            Some(("freeAt", Some("Mon 2026-11-30 08:00".into())))
        );
        // Teams reads "today" on the viewer's calendar: on Sunday afternoon
        // Pacific it's already Monday 9 AM in Tokyo, yet the card (like
        // Teams') says free on the viewer's Monday.
        let mut tokyo = loki("Free", "Free", "0001-01-01T00:00:00");
        tokyo["workingHoursCalendar"]["timeZone"]["offset"] = serde_json::json!(9.0);
        assert_eq!(
            next("2026-11-29T16:00", &tokyo, false),
            Some(("freeOn", Some("Mon 2026-11-30 16:00".into())))
        );
    }

    #[test]
    fn day_seconds_reads_teams_times() {
        assert_eq!(day_seconds("08:00:00.0000000"), Some(8 * 3600));
        assert_eq!(day_seconds("17:30:15"), Some(17 * 3600 + 30 * 60 + 15));
        assert_eq!(day_seconds("17:30"), Some(17 * 3600 + 30 * 60));
        assert_eq!(day_seconds("8:00"), None);
        assert_eq!(day_seconds("24:00:00"), None);
    }

    #[test]
    fn next_free_is_the_first_free_slot_after_busy() {
        let start = crate::clock::parse_instant("2026-11-10T11:00:00Z").unwrap();
        assert_eq!(next_free("000", start), None);
        assert_eq!(
            crate::clock::rfc3339(next_free("2200", start).unwrap()),
            "2026-11-10T12:00:00+00:00"
        );
        assert_eq!(next_free("3333", start), None);
    }
}

#[cfg(test)]
#[path = "profile_net_tests.rs"]
mod net_tests;
