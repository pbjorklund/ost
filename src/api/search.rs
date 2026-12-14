//! Teams' search results page (Enter in the title bar's search; measured
//! on winpc 2026-11-10): Substrate's search service with the requests Teams
//! sends per tab. The bodies are Teams' own (src/api/search_requests/*.json,
//! `{QUERY}` and `{TZ}` filled in); the filters change their query strings
//! as Teams' do.

use anyhow::{Context, Result};

use super::find::{self, Found, Hit};

/// The page's tabs.
pub const TABS: [&str; 8] = [
    "all",
    "messages",
    "files",
    "people",
    "channels",
    "groupchats",
    "meetings",
    "images",
];

fn template(tab: &str) -> Option<&'static str> {
    Some(match tab {
        "all" => include_str!("search_requests/all.json"),
        "messages" => include_str!("search_requests/messages.json"),
        "files" => include_str!("search_requests/files.json"),
        "people" => include_str!("search_requests/people.json"),
        "channels" => include_str!("search_requests/channels.json"),
        "groupchats" => include_str!("search_requests/groupchats.json"),
        "meetings" => include_str!("search_requests/meetings.json"),
        "images-messages" => include_str!("search_requests/images-messages.json"),
        "images-files" => include_str!("search_requests/images-files.json"),
        _ => return None,
    })
}

/// The page's filters.
#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default)]
pub struct Filters {
    /// Type ▾ (Messages): "chat" or "channel".
    pub kind: String,
    /// In ▾: a chat, channel or team ("chat" / "channel" / "team") and its
    /// thread (and a channel's or team's group id).
    pub in_kind: String,
    pub in_thread: String,
    pub in_group: String,
    /// Person ▾: their address and object id; From (sent by them) or With.
    pub person_mail: String,
    pub person_oid: String,
    pub person_from: bool,
    /// Date ▾ (ISO UTC, start inclusive).
    pub start: String,
    pub end: String,
    /// More ▾: @mentions me, Has attachment, Hide apps & bots.
    pub mentions: bool,
    pub attachment: bool,
    /// Hide apps & bots: the service leaves their messages out (Teams 26304
    /// adds the FilterBotMessagesOnTeamsFlight client flight when
    /// `filters.hideAppBot` is on, 541863).
    pub hide_bots: bool,
    /// File Type ▾ (Files): find::type_extensions' kinds.
    pub file_type: String,
    /// Files in Grid view: Teams asks for 24 a page (25 in List view).
    pub grid: bool,
}

const THREAD_TYPE: &str =
    "Extension_SkypeSpaces_ConversationPost_Extension_ThreadType_String:(topic OR space)";
const SOFT_DELETED: &str = "NOT (isClientSoftDeleted:TRUE)";

/// A Message request's query string, as Teams builds it: the date, More's
/// terms, In or Type, the soft-delete guard, then the person's address and
/// the keywords (the All tab joins the last two with AND).
pub fn message_query(keywords: &str, f: &Filters, my_oid: &str, all_tab: bool) -> String {
    let mut terms: Vec<String> = Vec::new();
    if !f.start.is_empty() && !f.end.is_empty() {
        terms.push(format!("sent >= {} AND sent < {}", f.start, f.end));
    }
    if f.attachment {
        terms.push("hasattachment:yes".into());
    }
    if f.mentions && !my_oid.is_empty() {
        terms.push(format!(
            "mentions:{}",
            my_oid.replace('-', "").to_ascii_lowercase()
        ));
    }
    match (f.in_kind.as_str(), f.kind.as_str()) {
        ("chat", _) if !f.in_thread.is_empty() => {
            terms.push(format!("clientthreadid:{}", f.in_thread));
            terms.push(format!("NOT ({THREAD_TYPE})"));
        }
        // A channel or a team: its thread only (a team's is its General
        // channel's); the team goes in a filter term (both captured from
        // Teams, 2026-11-11 and 2026-11-13).
        ("channel" | "team", _) if !f.in_thread.is_empty() => {
            terms.push(format!("clientthreadid:{}", f.in_thread))
        }
        ("team", _) => terms.push(format!("({THREAD_TYPE})")),
        (_, "chat") => terms.push(format!("NOT ({THREAD_TYPE})")),
        (_, "channel") => terms.push(format!("({THREAD_TYPE})")),
        _ => {}
    }
    terms.push(SOFT_DELETED.into());
    let mut q = terms.join(" AND ");
    if !f.person_mail.is_empty() {
        q.push(' ');
        q.push_str(&f.person_mail);
    }
    if !keywords.is_empty() {
        q.push_str(if all_tab && f.person_mail.is_empty() {
            " AND "
        } else {
            " "
        });
        q.push_str(keywords);
    }
    q
}

/// A File request's query string: the date, the type, the person, then
/// the keywords (as Find in chat's Files).
pub fn file_query(keywords: &str, f: &Filters) -> String {
    let ff = find::Filters {
        files: true,
        start: f.start.clone(),
        end: f.end.clone(),
        from_mail: f.person_mail.clone(),
        file_type: f.file_type.clone(),
        ..Default::default()
    };
    find::query_string("", keywords, &ff, "")
}

/// Teams sends the Meetings tab's time zone by its Windows name.
pub fn windows_zone(iana: &str) -> &'static str {
    match iana {
        "America/Los_Angeles" | "America/Vancouver" | "America/Tijuana" => "Pacific Standard Time",
        "America/Denver" | "America/Edmonton" | "America/Boise" => "Mountain Standard Time",
        "America/Phoenix" => "US Mountain Standard Time",
        "America/Chicago" | "America/Winnipeg" | "America/Mexico_City" => "Central Standard Time",
        "America/New_York" | "America/Toronto" | "America/Detroit" => "Eastern Standard Time",
        "America/Anchorage" => "Alaskan Standard Time",
        "Pacific/Honolulu" => "Hawaiian Standard Time",
        "America/Halifax" => "Atlantic Standard Time",
        "America/Sao_Paulo" => "E. South America Standard Time",
        "Europe/London" | "Europe/Dublin" | "Europe/Lisbon" => "GMT Standard Time",
        "Europe/Berlin" | "Europe/Amsterdam" | "Europe/Rome" | "Europe/Stockholm"
        | "Europe/Vienna" | "Europe/Zurich" | "Europe/Oslo" => "W. Europe Standard Time",
        "Europe/Paris" | "Europe/Brussels" | "Europe/Madrid" | "Europe/Copenhagen" => {
            "Romance Standard Time"
        }
        "Europe/Warsaw" | "Europe/Prague" | "Europe/Budapest" => "Central European Standard Time",
        "Europe/Helsinki" | "Europe/Kyiv" | "Europe/Riga" | "Europe/Vilnius" | "Europe/Tallinn" => {
            "FLE Standard Time"
        }
        "Europe/Athens" | "Europe/Bucharest" => "GTB Standard Time",
        "Europe/Istanbul" => "Turkey Standard Time",
        "Europe/Moscow" => "Russian Standard Time",
        "Asia/Dubai" => "Arabian Standard Time",
        "Asia/Kolkata" | "Asia/Calcutta" => "India Standard Time",
        "Asia/Shanghai" | "Asia/Hong_Kong" => "China Standard Time",
        "Asia/Singapore" => "Singapore Standard Time",
        "Asia/Tokyo" => "Tokyo Standard Time",
        "Asia/Seoul" => "Korea Standard Time",
        "Australia/Sydney" | "Australia/Melbourne" => "AUS Eastern Standard Time",
        "Australia/Perth" => "W. Australia Standard Time",
        "Pacific/Auckland" => "New Zealand Standard Time",
        _ => "UTC",
    }
}

fn entity_requests(body: &mut serde_json::Value) -> Option<&mut Vec<serde_json::Value>> {
    let key = if body.get("EntityRequests").is_some() {
        "EntityRequests"
    } else {
        "entityRequests"
    };
    body.get_mut(key).and_then(|v| v.as_array_mut())
}

fn query_obj(r: &mut serde_json::Value) -> Option<&mut serde_json::Value> {
    let key = if r.get("Query").is_some() {
        "Query"
    } else {
        "query"
    };
    r.get_mut(key)
}

fn people_note(f: &Filters, tenant: &str) -> Option<serde_json::Value> {
    (!f.person_mail.is_empty()).then(|| {
        let mut p = serde_json::json!({ "type": "People", "text": f.person_mail, "userId": f.person_oid, "tenantId": tenant });
        if f.person_from {
            p["subtype"] = serde_json::json!(["Sharer"]);
        }
        p
    })
}

/// Replaces each placeholder in every string value of `v`, in one pass per
/// string, so a value that itself contains a placeholder (a search for
/// `{TZ}`) is copied as is rather than substituted again.
fn fill_placeholders(v: &mut serde_json::Value, subs: &[(&str, &str)]) {
    match v {
        serde_json::Value::String(s) if s.contains('{') => {
            let mut out = String::with_capacity(s.len());
            let mut rest = s.as_str();
            'scan: while let Some(i) = rest.find('{') {
                out.push_str(&rest[..i]);
                rest = &rest[i..];
                for (key, val) in subs {
                    if let Some(after) = rest.strip_prefix(key) {
                        out.push_str(val);
                        rest = after;
                        continue 'scan;
                    }
                }
                out.push('{');
                rest = &rest[1..];
            }
            out.push_str(rest);
            *s = out;
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| fill_placeholders(x, subs)),
        serde_json::Value::Object(o) => o.values_mut().for_each(|x| fill_placeholders(x, subs)),
        _ => {}
    }
}

/// The request bodies for `tab` (Images sends two: messages and files).
#[allow(clippy::too_many_arguments)]
pub fn bodies(
    tab: &str,
    keywords: &str,
    f: &Filters,
    from: usize,
    timezone: &str,
    my_oid: &str,
    tenant: &str,
) -> Vec<serde_json::Value> {
    let names: Vec<&str> = if tab == "images" {
        vec!["images-messages", "images-files"]
    } else {
        vec![tab]
    };
    let mut out = Vec::new();
    for name in names {
        let Some(t) = template(name) else { continue };
        // Parse Teams' template first, then fill the placeholders inside its
        // string values: the keywords never pass through JSON text, so a
        // quote, backslash or `{TZ}` in them stays what the user typed.
        let Ok(mut body) = serde_json::from_str::<serde_json::Value>(t) else {
            continue;
        };
        fill_placeholders(
            &mut body,
            &[
                ("{QUERY}", keywords),
                ("{TZ}", timezone),
                ("{WINTZ}", windows_zone(timezone)),
            ],
        );
        body["cvid"] = uuid::Uuid::new_v4().to_string().into();
        body["logicalId"] = uuid::Uuid::new_v4().to_string().into();
        let all_tab = tab == "all";
        if let Some(reqs) = entity_requests(&mut body) {
            for r in reqs.iter_mut() {
                let kind = r
                    .get("entityType")
                    .or_else(|| r.get("EntityType"))
                    .and_then(|k| k.as_str())
                    .unwrap_or_default()
                    .to_string();
                let qs = match kind.as_str() {
                    "Message" if name == "images-messages" => None,
                    "Message" => Some(message_query(keywords, f, my_oid, all_tab)),
                    "File" if name == "images-files" => None,
                    "File" => Some(file_query(keywords, f)),
                    _ => None,
                };
                if let Some(q) = query_obj(r) {
                    if let Some(qs) = qs {
                        let key = if q.get("QueryString").is_some() {
                            "QueryString"
                        } else {
                            "queryString"
                        };
                        q[key] = qs.into();
                    }
                    if matches!(kind.as_str(), "Message" | "File")
                        && let Some(p) = people_note(f, tenant)
                    {
                        q["queryAnnotations"] = serde_json::json!([p]);
                    }
                }
                if kind == "Message" && name != "images-messages" {
                    if matches!(f.in_kind.as_str(), "team" | "channel") && !f.in_group.is_empty() {
                        r["Filter"] = serde_json::json!({ "Term": { "GroupId": f.in_group } });
                    } else if f.in_thread.is_empty() && f.kind == "chat" {
                        r["Filter"] =
                            serde_json::json!({ "Term": { "ConversationType": "OneToOne" } });
                    }
                    // (Type ▸ Channel sends no filter term, as Teams.)
                }
                if kind == "File" && name == "files" && f.grid {
                    let key = if r.get("Size").is_some() {
                        "Size"
                    } else {
                        "size"
                    };
                    r[key] = 24.into();
                }
                if from > 0 {
                    let key = if r.get("From").is_some() {
                        "From"
                    } else {
                        "from"
                    };
                    r[key] = from.into();
                }
            }
        }
        if let Some(a) = body
            .get_mut("AnswerEntityRequests")
            .and_then(|v| v.as_array_mut())
        {
            for r in a {
                let key = if r.get("From").is_some() {
                    "From"
                } else {
                    "from"
                };
                r[key] = from.into();
            }
        }
        out.push(body);
    }
    out
}

/// A chat found (Group chats).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ChatHit {
    pub thread: String,
    pub name: String,
    pub thread_type: String,
    pub members: Vec<String>,
    pub member_mris: Vec<String>,
    pub member_count: u64,
    pub last_message: String,
}

/// A channel or team found.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ChannelHit {
    pub thread: String,
    pub name: String,
    pub team: String,
    pub group: String,
    pub channel_type: String,
}

/// A person found.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PersonHit {
    pub mri: String,
    pub name: String,
    pub mail: String,
    pub title: String,
    pub department: String,
    pub company: String,
}

/// A meeting found (the Event answer).
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct EventHit {
    pub id: String,
    pub subject: String,
    pub start: String,
    pub end: String,
    pub location: String,
    pub organizer: String,
    pub is_organizer: bool,
    pub cancelled: bool,
    pub join_url: String,
    pub web_link: String,
}

/// A page of results.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Page {
    /// The sections in Teams' order (All): "messages", "groupchats",
    /// "channels", "files", "people", "meetings".
    pub order: Vec<String>,
    pub terms: Vec<String>,
    pub messages: Found,
    pub files: Found,
    pub images: Found,
    pub chats: Vec<ChatHit>,
    pub chats_total: u64,
    pub channels: Vec<ChannelHit>,
    pub channels_total: u64,
    pub people: Vec<PersonHit>,
    pub people_total: u64,
    pub events: Vec<EventHit>,
    pub events_total: u64,
    /// Communities (Viva Engage's groups).
    #[serde(default)]
    pub communities: Vec<CommunityHit>,
}

/// A Viva Engage community found by Teams' Communities tab.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct CommunityHit {
    pub id: String,
    pub name: String,
    pub description: String,
    /// The picture's address template ("{width}x{height}" to fill in).
    pub avatar: String,
    pub official: bool,
    /// "MEMBER", "NOT_MEMBER", "PENDING"…
    pub membership: String,
    /// "PUBLIC" / "PRIVATE".
    pub privacy: String,
}

/// Teams' Communities search (captured 2026-11-13): Viva Engage's GraphQL
/// `CommunitySearchTeams` at www.yammer.com/graphql with the user's token for
/// https://web.yammer.com/teams.
pub const COMMUNITY_SEARCH: &str = "\n  query CommunitySearchTeams($query: String!) {\n    search(query: $query) {\n      groups(first: 25) {\n        edges {\n          node {\n            id\n            displayName\n            description\n            avatarUrlTemplate\n            isOfficial\n            viewerMembershipStatus\n            privacy\n            hasDefaultAvatar\n          }\n        }\n        pageInfo {\n          hasNextPage\n          endCursor\n        }\n      }\n    }\n  }\n";

/// The communities in a CommunitySearchTeams reply.
pub fn read_communities(reply: &serde_json::Value) -> Vec<CommunityHit> {
    reply
        .pointer("/data/search/groups/edges")
        .and_then(|e| e.as_array())
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let n = e.get("node")?;
            Some(CommunityHit {
                id: s(&n["id"]),
                name: s(&n["displayName"]),
                description: s(&n["description"]),
                avatar: if n["hasDefaultAvatar"].as_bool() == Some(true) {
                    String::new()
                } else {
                    s(&n["avatarUrlTemplate"])
                },
                official: n["isOfficial"].as_bool().unwrap_or(false),
                membership: s(&n["viewerMembershipStatus"]),
                privacy: s(&n["privacy"]),
            })
        })
        .collect()
}

/// Search Viva Engage's communities as Teams' Communities tab does.
pub async fn communities(keywords: &str) -> Result<Vec<CommunityHit>> {
    let token =
        crate::auth::oauth::access_token_for("https://web.yammer.com/teams/.default").await?;
    let body = serde_json::json!({ "query": COMMUNITY_SEARCH, "operationName": "CommunitySearchTeams", "variables": { "query": keywords } });
    let reply: serde_json::Value = crate::auth::token_hosts::http_client()
        .post("https://www.yammer.com/graphql")
        .bearer_auth(token)
        .header("content-type", "application/json")
        .header("referer", "https://teams.microsoft.com/")
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(read_communities(&reply))
}

fn s(v: &serde_json::Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn section(entity: &str) -> &'static str {
    match entity {
        "Message" => "messages",
        "Chat" => "groupchats",
        "TeamsChannel" => "channels",
        "File" => "files",
        "People" => "people",
        "Event" => "meetings",
        _ => "",
    }
}

/// Merge one reply into `page` (`images` marks the Images tab's replies).
pub fn read_reply(page: &mut Page, reply: &serde_json::Value, images: bool) {
    if page.terms.is_empty() {
        page.terms = reply["SearchTerms"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t.as_str().map(str::to_string))
            .collect();
    }
    for set in reply["EntitySets"].as_array().into_iter().flatten() {
        let kind = s(&set["EntityType"]);
        let one = serde_json::json!({ "EntitySets": [set] });
        let rs = &set["ResultSets"][0];
        let total = rs["Total"].as_u64().unwrap_or_default();
        match kind.as_str() {
            "Message" | "File" if images => {
                let f = find::found_from(&one);
                page.images.total += f.total;
                page.images.more |= f.more;
                page.images.hits.extend(f.hits);
            }
            "Message" => page.messages = find::found_from(&one),
            "File" => page.files = find::found_from(&one),
            "Chat" => {
                page.chats_total = total;
                page.chats = rs["Results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|r| {
                        let src = &r["Source"];
                        ChatHit {
                            thread: s(&src["ThreadId"]),
                            name: s(&src["Name"]),
                            thread_type: s(&src["ThreadType"]),
                            members: src["Members"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|m| m.as_str().map(str::to_string))
                                .collect(),
                            member_mris: src["ChatMembers"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .map(|m| s(&m["MRI"]))
                                .collect(),
                            member_count: src["TotalChatMembersCount"].as_u64().unwrap_or_default(),
                            last_message: s(&src["LastMessageTime"]),
                        }
                    })
                    .collect();
            }
            "TeamsChannel" => {
                page.channels_total = total;
                page.channels = rs["Results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|r| {
                        let src = &r["Source"];
                        ChannelHit {
                            thread: s(&src["ThreadId"]),
                            name: s(&src["Name"]),
                            team: s(&src["TeamName"]),
                            group: s(&src["GroupId"]),
                            channel_type: s(&src["ChannelType"]),
                        }
                    })
                    .collect();
            }
            "People" => {
                page.people_total = total;
                page.people = rs["Results"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|r| {
                        let src = &r["Source"];
                        let mail = src["EmailAddresses"]
                            .as_array()
                            .and_then(|a| a.first())
                            .map(s)
                            .filter(|m| !m.is_empty())
                            .unwrap_or_else(|| s(&src["UserPrincipalName"]));
                        PersonHit {
                            mri: s(&src["MRI"]),
                            name: s(&src["DisplayName"]),
                            mail,
                            title: s(&src["JobTitle"]),
                            department: s(&src["Department"]),
                            company: s(&src["CompanyName"]),
                        }
                    })
                    .collect();
            }
            _ => {}
        }
    }
    for set in reply["AnswerEntitySets"].as_array().into_iter().flatten() {
        let rs = &set["ResultSets"][0];
        let events: Vec<EventHit> = rs["Results"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r["Source"].get("Subject").is_some())
            .map(|r| {
                let src = &r["Source"];
                EventHit {
                    id: s(&src["EventId"]["Id"]),
                    subject: s(&src["Subject"]),
                    start: s(&src["Start"]),
                    end: s(&src["End"]),
                    location: s(&src["Location"]),
                    organizer: s(&src["OrganizerName"]),
                    is_organizer: src["IsOrganizer"].as_bool().unwrap_or_default(),
                    cancelled: src["IsCancelled"].as_bool().unwrap_or_default(),
                    join_url: [
                        &src["OnlineMeeting"]["JoinUrl"],
                        &src["ParsedBodyInfo"]["OnlineMeetingUrl"],
                    ]
                    .iter()
                    .map(|v| s(v))
                    .find(|u| !u.is_empty())
                    .unwrap_or_default(),
                    web_link: s(&src["WebLink"]),
                }
            })
            .collect();
        if !events.is_empty() {
            page.events_total = rs["Total"]
                .as_u64()
                .unwrap_or(events.len() as u64)
                .max(events.len() as u64);
            page.events = events;
        }
    }
    // The All page's order: the ranking's cards, else the sets' positions.
    if page.order.is_empty() {
        let mut order: Vec<String> = reply["WholePageRankings"][0]["Cards"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|c| c["EntityCards"].as_array().cloned().unwrap_or_default())
            .map(|e| section(e["EntityType"].as_str().unwrap_or_default()).to_string())
            .filter(|n| !n.is_empty())
            .collect();
        if order.is_empty() {
            let mut sets: Vec<(u64, String)> = reply["EntitySets"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|e| {
                    (
                        e["Position"].as_u64().unwrap_or(99),
                        section(e["EntityType"].as_str().unwrap_or_default()).to_string(),
                    )
                })
                .filter(|(_, n)| !n.is_empty())
                .collect();
            sets.sort();
            order = sets.into_iter().map(|(_, n)| n).collect();
        }
        order.dedup();
        page.order = order;
    }
}

/// In ▾'s suggestions: Substrate's suggestions for chats, channels and
/// teams (Teams' peoplepicker.newChat scenario); the raw reply.
pub async fn in_suggestions(keyword: &str) -> Result<serde_json::Value> {
    let token =
        crate::auth::oauth::access_token_for("https://substrate.office.com/.default").await?;
    let body = serde_json::json!({
        "EntityRequests": [
            { "Query": { "QueryString": keyword }, "EntityType": "Chat", "Size": 20 },
            { "Query": { "QueryString": keyword }, "EntityType": "Channel", "Size": 20, "Filter": { "Or": [{ "Term": { "ChannelType": "Standard" } }, { "Term": { "ChannelType": "Shared" } }] } },
            { "Query": { "QueryString": keyword }, "EntityType": "Team", "Size": 20 }
        ],
        "Scenario": { "Name": "peoplepicker.newChat" },
        "Cvid": uuid::Uuid::new_v4().to_string(),
        "AppName": "Microsoft Teams",
        "LogicalId": uuid::Uuid::new_v4().to_string(),
    });
    let v = crate::auth::token_hosts::http_client()
        .post(
            "https://substrate.office.com/search/api/v1/suggestions?scenario=peoplepicker.newChat",
        )
        .bearer_auth(token)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(v)
}

/// Teams' share and forward picker ("Add recipients"): Substrate's
/// peoplepicker.newChat suggestions for people, chats, channels and teams,
/// in its best-match order, as {kind, oid, id, name, sub, upn}. People are
/// "person" (their object id); chats, channels and teams are "chat" (the
/// thread to post to). Their second line is Teams': a person's sign-in name
/// before "@" in capitals (with the job title after it in brackets), a
/// channel's team.
pub async fn recipients(keyword: &str, my_oid: &str) -> Result<Vec<serde_json::Value>> {
    let token =
        crate::auth::oauth::access_token_for("https://substrate.office.com/.default").await?;
    let reply: serde_json::Value = crate::auth::token_hosts::http_client()
        .post(
            "https://substrate.office.com/search/api/v1/suggestions?scenario=peoplepicker.newChat",
        )
        .bearer_auth(token)
        .json(&recipients_body(keyword))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(parse_recipients(&reply, my_oid))
}

pub fn recipients_body(keyword: &str) -> serde_json::Value {
    let q = serde_json::json!({ "QueryString": keyword, "DisplayQueryString": keyword });
    serde_json::json!({
        "EntityRequests": [
            {
                "Query": q, "EntityType": "People", "Size": 20,
                "Fields": ["Id", "MRI", "DisplayName", "EmailAddresses", "PeopleType", "PeopleSubtype", "Phones", "UserPrincipalName", "GivenName", "Surname", "Cid", "CompanyName", "JobTitle", "ImAddress", "ExternalDirectoryObjectId", "ConcatenatedId", "Department"],
                "Filter": { "And": [
                    { "Or": [{ "Term": { "PeopleType": "Person" } }, { "Term": { "PeopleType": "Other" } }, { "Term": { "PeopleType": "Group" } }] },
                    { "Or": [{ "Term": { "PeopleSubtype": "OrganizationUser" } }, { "Term": { "PeopleSubtype": "PendingOrgContact" } }, { "Term": { "PeopleSubtype": "OrgContact" } }, { "Term": { "PeopleSubtype": "Guest" } }, { "Term": { "PeopleSubtype": "PublicDistributionList" } }, { "Term": { "PeopleSubtype": "UnifiedGroup" } }] },
                    { "Or": [{ "Term": { "Flags": "NonHidden" } }] }
                ] },
                "Provenances": ["Mailbox", "Directory", "SecurityGroups", "ExtendedDirectory"], "From": 0, "ServeNoEmailContacts": true
            },
            { "Query": { "QueryString": keyword }, "EntityType": "Chat", "Size": 20 },
            { "Query": { "QueryString": keyword }, "EntityType": "Channel", "Size": 20, "Filter": { "Or": [{ "Term": { "ChannelType": "Standard" } }, { "Term": { "ChannelType": "Shared" } }] } },
            { "Query": { "QueryString": keyword }, "EntityType": "Team", "Size": 20 }
        ],
        "Scenario": { "Name": "peoplepicker.newChat" },
        "Cvid": uuid::Uuid::new_v4().to_string(),
        "AppName": "Microsoft Teams",
        "LogicalId": uuid::Uuid::new_v4().to_string(),
    })
}

/// The suggestions in Teams' order (LayoutHints.BestMatchSuggestions, then
/// any left over). Groups (Microsoft 365 groups and lists) are left out:
/// OST doesn't post to them.
pub fn parse_recipients(reply: &serde_json::Value, my_oid: &str) -> Vec<serde_json::Value> {
    let s = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    let mut by_ref: Vec<(String, serde_json::Value)> = Vec::new();
    for g in reply["Groups"].as_array().into_iter().flatten() {
        let group = g["Type"].as_str().unwrap_or_default();
        for r in g["Suggestions"].as_array().into_iter().flatten() {
            let item = match group {
                "People"
                    if r["PeopleType"] == "Person"
                        || r["PeopleSubtype"] == "Guest"
                        || crate::identity::work_object_id(&s(&r["MRI"])).is_some() =>
                {
                    // A directory person (guests included); one known only
                    // as a contact by its Teams id.
                    let mut oid = s(&r["ExternalDirectoryObjectId"]).to_ascii_lowercase();
                    if oid.is_empty() {
                        oid = crate::identity::mri_id(&s(&r["MRI"])).to_ascii_lowercase();
                    }
                    let upn = s(&r["UserPrincipalName"]);
                    let alias = upn.split('@').next().unwrap_or_default().to_uppercase();
                    let job = s(&r["JobTitle"]);
                    let guest = r["PeopleSubtype"] == "Guest";
                    let sub = if !job.is_empty() {
                        if alias.is_empty() {
                            job
                        } else {
                            format!("({alias}) {job}")
                        }
                    } else if !guest {
                        alias
                    } else {
                        r["EmailAddresses"][0]
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or(upn.clone())
                    };
                    let plain = s(&r["DisplayName"]);
                    // You: "<name> (You)" (Teams' self tag, in the app
                    // language); `plain_name` is the name alone.
                    if !my_oid.is_empty() && oid == my_oid.to_ascii_lowercase() {
                        let name = format!(
                            "{plain} {}",
                            crate::i18n::tr_id("(You)", "autosuggest:k9m83y7y2")
                        );
                        serde_json::json!({ "kind": "person", "oid": oid, "name": name, "plain_name": plain, "you": true, "sub": sub, "upn": upn, "guest": guest })
                    } else {
                        serde_json::json!({ "kind": "person", "oid": oid, "name": plain, "sub": sub, "upn": upn, "guest": guest })
                    }
                }
                "Chat" => {
                    serde_json::json!({ "kind": "chat", "id": s(&r["ThreadId"]), "name": s(&r["Name"]), "sub": "", "thread_type": s(&r["ThreadType"]) })
                }
                "Channel" => {
                    serde_json::json!({ "kind": "chat", "id": s(&r["ThreadId"]), "name": s(&r["Name"]), "sub": s(&r["TeamName"]), "thread_type": "channel", "group": s(&r["GroupId"]) })
                }
                "Team" => {
                    serde_json::json!({ "kind": "chat", "id": s(&r["ThreadId"]), "name": s(&r["Name"]), "sub": "", "thread_type": "team", "group": s(&r["GroupId"]) })
                }
                _ => continue,
            };
            by_ref.push((s(&r["ReferenceId"]), item));
        }
    }
    let mut out = Vec::new();
    for hint in reply["LayoutHints"]["BestMatchSuggestions"]
        .as_array()
        .into_iter()
        .flatten()
    {
        if let Some(i) = by_ref
            .iter()
            .position(|(r, _)| r == hint["ReferenceId"].as_str().unwrap_or_default())
        {
            let mut v = by_ref.remove(i).1;
            v["best"] = serde_json::Value::Bool(true);
            out.push(v);
        }
    }
    out.extend(by_ref.into_iter().map(|(_, v)| v));
    out
}

/// The new chat form's request (Teams' peoplepicker.newChat as its To: box
/// sends it, captured on winpc 2026-11-20): people (organization users,
/// cross-tenant users, guests, distribution lists and Microsoft 365
/// groups), chats, channels and teams.
pub fn new_chat_body(keyword: &str) -> serde_json::Value {
    let q = serde_json::json!({ "QueryString": keyword, "DisplayQueryString": keyword });
    serde_json::json!({
        "EntityRequests": [
            {
                "Query": q, "EntityType": "People", "Size": 20,
                "Fields": ["Id", "MRI", "DisplayName", "EmailAddresses", "PeopleType", "PeopleSubtype", "Phones", "UserPrincipalName", "GivenName", "Surname", "Cid", "CompanyName", "JobTitle", "ImAddress", "ExternalDirectoryObjectId", "ConcatenatedId", "Department"],
                "Filter": { "And": [
                    { "Or": [{ "Term": { "PeopleType": "Person" } }, { "Term": { "PeopleType": "Other" } }, { "Term": { "PeopleType": "Group" } }] },
                    { "Or": [{ "Term": { "PeopleSubtype": "OrganizationUser" } }, { "Term": { "PeopleSubtype": "MTOUser" } }, { "Term": { "PeopleSubtype": "Guest" } }, { "Term": { "PeopleSubtype": "PublicDistributionList" } }, { "Term": { "PeopleSubtype": "UnifiedGroup" } }] },
                    { "Or": [{ "Term": { "Flags": "NonHidden" } }] }
                ] },
                "Provenances": ["Mailbox", "Directory", "SecurityGroups"], "From": 0, "ServeNoEmailContacts": true
            },
            { "Query": { "QueryString": keyword }, "EntityType": "Chat", "Size": 20 },
            { "Query": { "QueryString": keyword }, "EntityType": "Channel", "Size": 20, "Filter": { "Or": [{ "Term": { "ChannelType": "Standard" } }, { "Term": { "ChannelType": "Shared" } }] } },
            { "Query": { "QueryString": keyword }, "EntityType": "Team", "Size": 20 }
        ],
        "Scenario": { "Name": "peoplepicker.newChat" },
        "Cvid": uuid::Uuid::new_v4().to_string(),
        "AppName": "Microsoft Teams",
        "LogicalId": uuid::Uuid::new_v4().to_string(),
    })
}

/// The x-client-flights Teams sends with the new chat form's suggestions.
pub const NEW_CHAT_FLIGHTS: &str = "EnableSelfSuggestion,TeamsHiddenPeopleDirectorySearch";

/// A chat in your chat list, for the new chat form's local chat search.
#[derive(Debug, Clone, Default)]
pub struct LocalChat {
    pub id: String,
    /// Its own name (a group chat's topic); empty for an unnamed chat.
    pub topic: String,
    pub group: bool,
    pub meeting: bool,
    /// Its last activity (ms), newest first within a rank.
    pub time: i64,
    /// A channel of one of your teams: its team's name ("" for a chat).
    pub channel_team: String,
}

/// The new chat form's typed suggestions, as Teams lists them.
pub async fn new_chat_suggestions(
    keyword: &str,
    my_oid: &str,
    local: &[LocalChat],
) -> Result<Vec<serde_json::Value>> {
    new_chat_suggestions_with(keyword, my_oid, local, &[]).await
}

/// [`new_chat_suggestions`] with your teams' tags (Teams' teamTagResults:
/// [`match_tags`] over `teams/users/me/teams/tagCards`).
pub async fn new_chat_suggestions_with(
    keyword: &str,
    my_oid: &str,
    local: &[LocalChat],
    tags: &[serde_json::Value],
) -> Result<Vec<serde_json::Value>> {
    let token =
        crate::auth::oauth::access_token_for("https://substrate.office.com/.default").await?;
    // Teams' flights for this call (captured on winpc 2026-11-21): with
    // EnableSelfSuggestion Substrate lists you too ("OST Test 1 (You)").
    let reply: serde_json::Value = crate::auth::token_hosts::http_client()
        .post(
            "https://substrate.office.com/search/api/v1/suggestions?scenario=peoplepicker.newChat",
        )
        .bearer_auth(token)
        .header("x-client-flights", NEW_CHAT_FLIGHTS)
        .header("x-client-version", "T2.1")
        .json(&new_chat_body(keyword))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let mut out = new_chat_arrange_with(&reply, my_oid, local, keyword, &match_tags(tags, keyword));
    // An address typed in full: Teams also asks who has it outside the
    // org, Teams free people included, and lists them in its federated
    // slot (after five people) with an External tag.
    if is_email_query(keyword) {
        match external_people(keyword).await {
            Ok(found) => insert_external(&mut out, found),
            Err(e) => tracing::debug!("external people search: {e:#}"),
        }
    }
    Ok(out)
}

/// Teams' tag search for the To: line (worker people-targeting
/// `searchTags`, Teams 26304): your teams' tags with members (the tag cards
/// of `teams/users/me/teams/tagCards?tagType=any`, each `{tagId, tagName,
/// tagType, memberCount, threadId, threadName}`), matched on the text
/// typed without a leading "@", ignoring case: the name equal to it, then
/// starting with it, then containing it, then holding all its words, then
/// the team's name holding all its words. Each group is sorted by
/// tagType (descending), name, team name and team. Items: {kind: tag, id,
/// team (its thread), tag_name, team_name, name: "{tag} ({team})", count}.
pub fn match_tags(cards: &[serde_json::Value], query: &str) -> Vec<serde_json::Value> {
    let q = query.trim();
    let q = q.strip_prefix('@').unwrap_or(q).trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let words: Vec<&str> = q.split_whitespace().collect();
    let all_words = |t: &str| !words.is_empty() && words.iter().all(|w| t.contains(w));
    let s = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_string();
    let mut groups: [Vec<&serde_json::Value>; 5] = Default::default();
    for c in cards {
        if c["memberCount"].as_u64().unwrap_or(0) == 0 {
            continue;
        }
        let name = s(c, "tagName").trim().to_lowercase();
        let team = s(c, "threadName").trim().to_lowercase();
        let g = if name == q {
            0
        } else if name.starts_with(&q) {
            1
        } else if name.contains(&q) {
            2
        } else if all_words(&name) {
            3
        } else if all_words(&team) {
            4
        } else {
            continue;
        };
        groups[g].push(c);
    }
    let mut out = Vec::new();
    for mut g in groups {
        g.sort_by(|a, b| {
            s(b, "tagType")
                .cmp(&s(a, "tagType"))
                .then(s(a, "tagName").cmp(&s(b, "tagName")))
                .then(s(a, "threadName").cmp(&s(b, "threadName")))
                .then(s(a, "threadId").cmp(&s(b, "threadId")))
        });
        for c in g {
            let (tag, team) = (s(c, "tagName"), s(c, "threadName"));
            out.push(serde_json::json!({
                "kind": "tag",
                "id": s(c, "tagId"),
                "team": s(c, "threadId"),
                "tag_name": tag,
                "team_name": team,
                "name": format!("{tag} ({team})"),
                "count": c["memberCount"].as_u64().unwrap_or(0),
            }));
        }
    }
    out
}

/// Whether the picker's text is one whole email address (what Teams'
/// external search takes).
pub fn is_email_query(q: &str) -> bool {
    let q = q.trim();
    let Some((user, domain)) = q.split_once('@') else {
        return false;
    };
    !user.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !q.contains(char::is_whitespace)
        && !domain.contains('@')
        && !q.contains(['/', '?', '#', '%'])
}

/// The people outside your org with an address, as Teams' new chat picker
/// finds them: `GET {mt}/beta/users/{email}/externalsearchv3?includeTFLUsers=true`
/// (`x-ms-client-caller: newChat` and the client's type and version, live
/// capture 2026-11-27). Only Teams
/// free people (`TflConsumer`) are kept: they're who a chat by address
/// reaches without inviting a guest. An address Teams free doesn't let
/// anyone find gives `[]`, and then nobody is listed (Teams would offer to
/// invite the address as a guest of your org; OST doesn't).
pub async fn external_people(email: &str) -> Result<Vec<serde_json::Value>> {
    let email = email.trim();
    anyhow::ensure!(is_email_query(email), "Not an email address");
    let client = super::client::TeamsClient::new().await?;
    let (base, token) = super::tabs::middle_tier(&client).await?;
    let path: String = url::form_urlencoded::byte_serialize(email.as_bytes()).collect();
    let v: serde_json::Value = client
        .http()
        .get(format!(
            "{base}/beta/users/{path}/externalsearchv3?includeTFLUsers=true"
        ))
        .bearer_auth(&token)
        .header("x-ms-client-caller", "newChat")
        // (Without a client type the middle tier's user discovery answers
        // 400 "Workload Unknown"; live check 2026-11-27.)
        .header("x-ms-client-type", "cdlworker")
        .header("x-ms-client-version", "1415/26110100723")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(external_candidates(&v, email))
}

/// externalsearchv3's answer (an array, or `{value: […]}`) as picker rows:
/// `{kind: "person", id: <MRI>, name, sub: <address>, external: true}`.
pub fn external_candidates(v: &serde_json::Value, email: &str) -> Vec<serde_json::Value> {
    let list = v
        .as_array()
        .or_else(|| v["value"].as_array())
        .cloned()
        .unwrap_or_default();
    list.iter()
        .filter_map(super::directory::tfl_profile_record)
        .filter(|p| !p["displayName"].as_str().unwrap_or_default().is_empty())
        .map(|p| {
            let mail = Some(p["email"].as_str().unwrap_or_default().to_string())
                .filter(|m| !m.is_empty())
                .unwrap_or_else(|| email.to_string());
            serde_json::json!({
                "kind": "person",
                "id": p["mri"],
                "name": p["displayName"],
                "plain_name": p["displayName"],
                "sub": mail,
                "upn": mail,
                "external": true,
            })
        })
        .collect()
}

/// Put external people in Teams' federated slot: after the first five
/// people, ahead of the rest; the list stays at its 22.
pub fn insert_external(out: &mut Vec<serde_json::Value>, found: Vec<serde_json::Value>) {
    let mut at = 0;
    let mut people = 0;
    for (i, v) in out.iter().enumerate() {
        if v["kind"] == "person" {
            people += 1;
            at = i + 1;
            if people == 5 {
                break;
            }
        }
    }
    for (n, f) in found.into_iter().take(5).enumerate() {
        if !out.iter().any(|v| v["id"] == f["id"]) {
            out.insert((at + n).min(out.len()), f);
        }
    }
    out.truncate(22);
}

/// Teams' local chat match (worker 54954 with the matcher 68583): every
/// word typed starts a word of the chat's name, without case or accents;
/// the rank class (exact 1, the name starting with what was typed 2, the
/// rest 4) or None.
fn local_chat_rank(name: &str, query: &str) -> Option<u8> {
    let fold = |s: &str| s.to_lowercase();
    let words = |s: &str| {
        fold(s)
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let (n, q) = (words(name), words(query));
    if q.is_empty()
        || !q
            .iter()
            .all(|t| n.iter().any(|w| w.starts_with(t.as_str())))
    {
        return None;
    }
    let (fname, fq) = (fold(name.trim()), fold(query.trim()));
    Some(if fname == fq {
        1
    } else if fname.starts_with(&fq) {
        2
    } else {
        4
    })
}

/// Teams' typed suggestions (worker resolver 81199, slots 964128; checked
/// against Teams on winpc 2026-11-20: "OST" gives 22 rows in a 225 px
/// list). People are Substrate's in its order, without anyone lacking an
/// id or a name (you are "<name> (You)"); group chats are Substrate's that
/// are in your chat list (not meeting chats), with your own matching named
/// chats (the first at the third place, the rest after); then channels,
/// teams and distribution lists. The slots, in order: 5 people, 5
/// federated people and bots (none here), 3 group chats, 3 channels, 1
/// team, 2 distribution lists, 15 more people, then what didn't fit, up to
/// 22. Items: {kind: person|chat|channel|team|dl, id, name, sub, …}.
pub fn new_chat_arrange(
    reply: &serde_json::Value,
    my_oid: &str,
    local: &[LocalChat],
    query: &str,
) -> Vec<serde_json::Value> {
    new_chat_arrange_with(reply, my_oid, local, query, &[])
}

/// [`new_chat_arrange`] with tags found ([`match_tags`]): Teams' slot of 5
/// tags (teamTagResults) after the 15 more people.
pub fn new_chat_arrange_with(
    reply: &serde_json::Value,
    my_oid: &str,
    local: &[LocalChat],
    query: &str,
    tags: &[serde_json::Value],
) -> Vec<serde_json::Value> {
    let s = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_string();
    let (mut people, mut dls, mut chats, mut channels, mut teams) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut seen: std::collections::HashSet<String> = Default::default();
    for g in reply["Groups"].as_array().into_iter().flatten() {
        for r in g["Suggestions"].as_array().into_iter().flatten() {
            match g["Type"].as_str().unwrap_or_default() {
                "People" => {
                    let name = s(&r["DisplayName"]);
                    let subtype = r["PeopleSubtype"].as_str().unwrap_or_default();
                    if matches!(subtype, "PublicDistributionList" | "UnifiedGroup") {
                        let mail = r["EmailAddresses"][0]
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or_default();
                        let id = s(&r["ExternalDirectoryObjectId"]).to_ascii_lowercase();
                        let key = if id.is_empty() {
                            mail.to_ascii_lowercase()
                        } else {
                            id.clone()
                        };
                        if name.is_empty() || key.is_empty() || !seen.insert(key.clone()) {
                            continue;
                        }
                        dls.push(serde_json::json!({ "kind": "dl", "id": key, "name": name, "sub": mail, "unified": subtype == "UnifiedGroup" }));
                        continue;
                    }
                    // The person's object id (from their Teams id when
                    // Substrate leaves it out, as it does for you).
                    let mut id = s(&r["ExternalDirectoryObjectId"]).to_ascii_lowercase();
                    if id.is_empty() {
                        id = crate::identity::work_object_id(&s(&r["MRI"]))
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                    }
                    if id.is_empty() || name.is_empty() || !seen.insert(id.clone()) {
                        continue;
                    }
                    let upn = s(&r["UserPrincipalName"]);
                    let alias = upn.split('@').next().unwrap_or_default().to_uppercase();
                    let job = s(&r["JobTitle"]);
                    let guest = subtype == "Guest";
                    let sub = if !job.is_empty() {
                        if alias.is_empty() {
                            job
                        } else {
                            format!("({alias}) {job}")
                        }
                    } else if !guest {
                        alias
                    } else {
                        r["EmailAddresses"][0]
                            .as_str()
                            .map(str::to_string)
                            .unwrap_or(upn.clone())
                    };
                    let you = !my_oid.is_empty() && id == my_oid.to_ascii_lowercase();
                    let shown = if you {
                        format!(
                            "{name} {}",
                            crate::i18n::tr_id("(You)", "autosuggest:k9m83y7y2")
                        )
                    } else {
                        name.clone()
                    };
                    people.push(serde_json::json!({ "kind": "person", "id": id, "name": shown, "plain_name": name, "you": you, "sub": sub, "upn": upn, "guest": guest }));
                }
                "Chat" => {
                    let id = s(&r["ThreadId"]);
                    let known = local.iter().find(|c| c.id == id);
                    let name = known
                        .map(|c| c.topic.clone())
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| s(&r["Name"]));
                    // Only chats in your list (Teams looks them up locally),
                    // not meeting chats, and not nameless ones.
                    if known.is_none_or(|c| c.meeting)
                        || name.is_empty()
                        || !seen.insert(id.clone())
                    {
                        continue;
                    }
                    chats.push(
                        serde_json::json!({ "kind": "chat", "id": id, "name": name, "sub": "" }),
                    );
                }
                "Channel" => {
                    let id = s(&r["ThreadId"]);
                    if s(&r["Name"]).is_empty() || !seen.insert(format!("ch:{id}")) {
                        continue;
                    }
                    channels.push(serde_json::json!({ "kind": "channel", "id": id, "name": s(&r["Name"]), "sub": s(&r["TeamName"]), "group": s(&r["GroupId"]) }));
                }
                "Team" => {
                    let id = s(&r["ThreadId"]);
                    if s(&r["Name"]).is_empty() || !seen.insert(format!("team:{id}")) {
                        continue;
                    }
                    teams.push(serde_json::json!({ "kind": "team", "id": id, "name": s(&r["Name"]), "sub": "", "group": s(&r["GroupId"]) }));
                }
                _ => {}
            }
        }
    }
    // The channels of your teams that match and Substrate didn't give
    // (Teams' local search over its teams store, checked on winpc
    // 2026-11-21: Substrate gave "OST layout test" and "OST test channel",
    // Teams added "OST threads test" and "OST test channel 2"), best match,
    // then latest activity, first.
    let mut more: Vec<(&LocalChat, u8)> = local
        .iter()
        .filter(|c| {
            !c.channel_team.is_empty()
                && !c.topic.is_empty()
                && !channels.iter().any(|v| v["id"] == c.id.as_str())
        })
        .filter_map(|c| local_chat_rank(&c.topic, query).map(|r| (c, r)))
        .collect();
    more.sort_by(|a, b| a.1.cmp(&b.1).then(b.0.time.cmp(&a.0.time)));
    channels.extend(more.into_iter().map(|(c, _)| serde_json::json!({ "kind": "channel", "id": c.id, "name": c.topic, "sub": c.channel_team, "group": "" })));
    // Your own named group chats that match and Substrate didn't give: the
    // best at the third place, the rest after.
    let mut extra: Vec<(&LocalChat, u8)> = local
        .iter()
        .filter(|c| {
            c.group
                && !c.meeting
                && !c.topic.is_empty()
                && !chats.iter().any(|v| v["id"] == c.id.as_str())
        })
        .filter_map(|c| local_chat_rank(&c.topic, query).map(|r| (c, r)))
        .collect();
    extra.sort_by(|a, b| a.1.cmp(&b.1).then(b.0.time.cmp(&a.0.time)));
    let mut extra = extra.into_iter().map(
        |(c, _)| serde_json::json!({ "kind": "chat", "id": c.id, "name": c.topic, "sub": "" }),
    );
    if let Some(first) = extra.next() {
        chats.insert(chats.len().min(2), first);
    }
    chats.extend(extra);

    const SLOTS: [(&str, usize); 8] = [
        ("person", 5),
        ("chat", 3),
        ("channel", 3),
        ("team", 1),
        ("dl", 2),
        ("person", 15),
        ("tag", 5),
        ("", 0),
    ];
    const MAX: usize = 22;
    let tags = tags.to_vec();
    let lists: [(&str, &Vec<serde_json::Value>); 6] = [
        ("person", &people),
        ("chat", &chats),
        ("channel", &channels),
        ("team", &teams),
        ("dl", &dls),
        ("tag", &tags),
    ];
    let mut used = vec![0usize; lists.len()];
    let (mut out, mut overflow) = (Vec::new(), Vec::new());
    for (kind, count) in SLOTS {
        let Some(li) = lists.iter().position(|(k, _)| *k == kind) else {
            continue;
        };
        let list = lists[li].1;
        let take = list.len().saturating_sub(used[li]).min(count);
        out.extend(list[used[li]..used[li] + take].iter().cloned());
        used[li] += take;
        // Teams keeps what didn't fit a slot for the end.
        for v in &list[used[li]..] {
            if !overflow.contains(v) {
                overflow.push(v.clone());
            }
        }
    }
    for v in overflow {
        if out.len() >= MAX {
            break;
        }
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out.truncate(MAX);
    out
}

/// The new chat form's suggestions before anything is typed: Teams' top-N
/// people (its worker's zero-state suggestions, `getTopNSuggestions` over
/// the "peoplecache" scenario: Substrate's people for an empty query, in
/// rank order, ranks 1 to 20). People only, with Teams' second lines
/// ([`parse_recipients`]); you as "<name> (You)".
pub async fn zero_state_people(
    my_oid: &str,
    my_mail: &str,
    my_name: &str,
) -> Result<Vec<serde_json::Value>> {
    let reply = top_n_reply(my_oid).await?;
    let reply = with_me(reply, my_oid, my_mail, my_name);
    let seen: Vec<String> = reply["Groups"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|g| g["Suggestions"].as_array().cloned().unwrap_or_default())
        .map(|s| {
            format!(
                "{}/{}/{}/{}/{}",
                s["DisplayName"].as_str().unwrap_or("?"),
                s["PeopleType"].as_str().unwrap_or("?"),
                s["PeopleSubtype"].as_str().unwrap_or("?"),
                !s["ExternalDirectoryObjectId"]
                    .as_str()
                    .unwrap_or_default()
                    .is_empty(),
                s["MRI"]
                    .as_str()
                    .unwrap_or("-")
                    .chars()
                    .take(20)
                    .collect::<String>()
            )
        })
        .collect();
    tracing::debug!(people = ?seen, "zero-state suggestions");
    if crate::dev_env("OST_PICKER_DEBUG").is_some() {
        for s in reply["Groups"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["Suggestions"].as_array().cloned().unwrap_or_default())
        {
            if s["PeopleSubtype"] == "PersonalContact" {
                eprintln!("PICKER contact {s} me={my_mail}");
            }
        }
        eprintln!(
            "PICKER zero-state {} {:?}",
            reply["Groups"].as_array().map(|g| g.len()).unwrap_or(0),
            seen
        );
    }
    Ok(people_only(
        parse_recipients(&reply, my_oid),
        ZERO_STATE_COUNT,
    ))
}

/// Teams' "Suggested" people in the Transfer the call dialog once its
/// picker loses focus (26304 527114 `r4`, suggestedTransferTargets): up to
/// 4 Teams users (8: MRIs) from your pinned items, in their order. A pinned
/// person is taken as is; a pinned chat gives its members in order. You and
/// the call's people (`excluded`) are never listed, nor anyone twice.
/// `members_of` reads a pinned chat's members. (Teams 26304 reads `pinned`
/// from its calling store's user preferences, whose query never selects it:
/// its list is always empty, as OST's is; the rule is kept for when it
/// does.)
pub fn suggested_transfer_targets(
    pinned: &[String],
    members_of: impl Fn(&str) -> Vec<String>,
    excluded: &[String],
    me: &str,
) -> Vec<String> {
    const MAX: usize = 4;
    let mut out: Vec<String> = Vec::new();
    let add = |mri: &str, out: &mut Vec<String>| {
        if mri.starts_with("8:")
            && mri != me
            && !excluded.iter().any(|x| x == mri)
            && !out.iter().any(|x| x == mri)
        {
            out.push(mri.to_string());
        }
    };
    for key in pinned {
        if out.len() >= MAX {
            break;
        }
        if key.starts_with("8:") {
            add(key, &mut out);
        } else {
            for m in members_of(key) {
                if out.len() >= MAX {
                    break;
                }
                add(&m, &mut out);
            }
        }
    }
    out
}

/// The status message's people for an "@" alone (Teams 26304's status-note
/// editor asks its worker's `zeroStateSuggestions` with
/// zeroStateSuggestionsTopNCacheStartRank/EndRank, 1 and 20, TASK-0439):
/// the people among the top-N list's first 20 places, each as {oid, name,
/// mail}, you under your own name (no "(You)") and each with their
/// address. A room isn't listed (winpc, 2026-12-01: ost-test1's 7th place,
/// OST Test Room, is missing from Teams' 14).
pub async fn zero_state_mentions(
    my_oid: &str,
    my_mail: &str,
    my_name: &str,
) -> Result<Vec<serde_json::Value>> {
    let reply = with_me(top_n_reply(my_oid).await?, my_oid, my_mail, my_name);
    Ok(zero_state_mention_rows(&reply, my_oid))
}

/// [`zero_state_mentions`] from the top-N reply (after [`with_me`]).
pub fn zero_state_mention_rows(reply: &serde_json::Value, my_oid: &str) -> Vec<serde_json::Value> {
    let mail_of = |oid: &str| -> String {
        reply["Groups"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|g| g["Suggestions"].as_array().into_iter().flatten())
            .find(|s| {
                s["ExternalDirectoryObjectId"]
                    .as_str()
                    .is_some_and(|x| x.eq_ignore_ascii_case(oid))
                    || crate::identity::mri_id(s["MRI"].as_str().unwrap_or_default())
                        .eq_ignore_ascii_case(oid)
            })
            .and_then(|s| s["EmailAddresses"][0].as_str().map(str::to_string))
            .unwrap_or_default()
    };
    // The first 20 places (rank counts every suggestion), rooms left out.
    let mut top = reply.clone();
    for g in top["Groups"].as_array_mut().into_iter().flatten() {
        if g["Type"] != "People" {
            continue;
        }
        if let Some(s) = g["Suggestions"].as_array_mut() {
            s.truncate(ZERO_STATE_COUNT);
            s.retain(|p| p["PeopleSubtype"] != "Room");
        }
    }
    people_only(parse_recipients(&top, my_oid), ZERO_STATE_COUNT)
        .into_iter()
        .map(|p| {
            let oid = p["oid"].as_str().unwrap_or_default().to_string();
            let name = p["plain_name"]
                .as_str()
                .or(p["name"].as_str())
                .unwrap_or_default()
                .to_string();
            let mut mail = mail_of(&oid);
            if mail.is_empty() {
                mail = p["upn"].as_str().unwrap_or_default().to_string();
            }
            serde_json::json!({ "oid": oid, "name": name, "mail": mail })
        })
        .collect()
}

/// Teams' top-N people store (its worker's substrate-suggestions-manager,
/// Teams 26304): Substrate's people for an empty query
/// (`scenarioNameForSubstrateTopN`, "peoplecache"; `maxTopNFetchSize`
/// 500), kept with the time it was read and read again only once it is
/// older than `topNSuggestionsCacheExpiry` (a day; Teams checks every hour
/// and when it starts). Teams keeps it across restarts, so its list can be
/// a day old: on winpc (2026-11-28) its second person was OST Guest 02 from
/// the day before while Substrate already answered ost-personal2-0238, and
/// after its next refresh Teams showed ost-personal2-0238 too. OST keeps
/// the reply in the profile's folder the same way.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TopNStore {
    /// Whose list it is (the account's object id): another account signed
    /// in to the same profile doesn't get it.
    #[serde(default)]
    pub account: String,
    /// When the reply was read (ms since the epoch).
    pub updated_at: i64,
    pub reply: serde_json::Value,
}

/// Teams' top-N expiry (`SearchCommon.topNSuggestionsCacheExpiry`, live
/// default 864e5 ms).
const TOP_N_EXPIRY_MS: i64 = 86_400_000;

/// Whether the store is due a refresh (Teams' `shouldRefreshTopN`: no data
/// yet, or older than the expiry; an expiry of 0 keeps it).
pub fn top_n_due(updated_at: i64, now_ms: i64, expiry_ms: i64) -> bool {
    if updated_at <= 0 {
        return true;
    }
    expiry_ms > 0 && now_ms - updated_at > expiry_ms
}

fn top_n_file() -> Option<std::path::PathBuf> {
    // (A test's store stays in memory, out of the user's profile.)
    #[cfg(any(test, feature = "test-support"))]
    if crate::config::test_config::get().is_some() {
        return None;
    }
    let profile = crate::config::profile().unwrap_or_default();
    crate::config::profile_dir(&profile)
        .ok()
        .map(|d| d.join("topn-people.json"))
}

static TOP_N: std::sync::Mutex<Option<TopNStore>> = std::sync::Mutex::new(None);
/// One refresh at a time.
static TOP_N_FETCH_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Teams' top-N reply as stored: the kept one while it is fresh, else
/// Substrate's answer now (kept for next time). A failed refresh keeps the
/// old list, as Teams' store does. `account` is the signed-in account's
/// object id; a list kept for another account isn't used.
pub async fn top_n_reply(account: &str) -> Result<serde_json::Value> {
    let account = account.to_ascii_lowercase();
    let _one = TOP_N_FETCH_LOCK.lock().await;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let expiry = super::ecs::setting("searchCommon", "topNSuggestionsCacheExpiry")
        .and_then(|v| v.as_i64())
        .unwrap_or(TOP_N_EXPIRY_MS);
    let kept = {
        let mut mem = TOP_N.lock().unwrap_or_else(|e| e.into_inner());
        if mem.is_none() {
            *mem = top_n_file()
                .and_then(|f| std::fs::read(f).ok())
                .and_then(|b| serde_json::from_slice::<TopNStore>(&b).ok());
        }
        mem.clone()
            .filter(|k| !account.is_empty() && k.account == account)
    };
    if let Some(k) = &kept
        && !top_n_due(k.updated_at, now, expiry)
    {
        return Ok(k.reply.clone());
    }
    let scenario = super::ecs::setting("searchCommon", "scenarioNameForSubstrateTopN")
        .and_then(|v| v.as_str().map(str::to_string))
        .filter(|s| s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'))
        .unwrap_or_else(|| "peoplecache".into());
    let fetched = async {
        let token =
            crate::auth::oauth::access_token_for("https://substrate.office.com/.default").await?;
        let mut body = zero_state_body();
        body["Scenario"]["Name"] = serde_json::json!(scenario);
        let reply: serde_json::Value = crate::auth::token_hosts::http_client()
            .post(format!(
                "https://substrate.office.com/search/api/v1/suggestions?scenario={scenario}"
            ))
            .bearer_auth(token)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        anyhow::Ok(reply)
    }
    .await;
    match fetched {
        Ok(reply) => {
            let store = TopNStore {
                account: account.clone(),
                updated_at: now,
                reply: reply.clone(),
            };
            // (Owner-only: the people you work with most.)
            if let Some(f) = top_n_file()
                && let Ok(b) = serde_json::to_vec(&store)
            {
                let _ = crate::private_fs::write_private(&f, &b);
            }
            *TOP_N.lock().unwrap_or_else(|e| e.into_inner()) = Some(store);
            tracing::info!(
                people = top_n_store(&reply).len(),
                "top-N people store refreshed"
            );
            Ok(reply)
        }
        Err(e) => match kept {
            Some(k) => {
                tracing::warn!("top-N refresh failed, keeping the stored list: {e:#}");
                Ok(k.reply)
            }
            None => Err(e),
        },
    }
}

/// Teams' top-N store from its reply: the People group's suggestions in
/// the order Substrate sent them, each given its place (`ItemRank`, 1 for
/// the first). The store is keyed by Teams id (`MRI`), so suggestions
/// without one (a personal contact, your own mailbox card) aren't kept
/// and leave their rank unused; a second suggestion for the same person
/// replaces the first.
pub fn top_n_store(reply: &serde_json::Value) -> Vec<serde_json::Value> {
    let people = reply["Groups"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|g| g["Type"] == "People")
        .and_then(|g| g["Suggestions"].as_array())
        .cloned()
        .unwrap_or_default();
    let mut out: Vec<serde_json::Value> = Vec::new();
    for (i, mut p) in people.into_iter().enumerate() {
        let mri = p["MRI"].as_str().unwrap_or_default().to_ascii_lowercase();
        if mri.is_empty() {
            continue;
        }
        p["ItemRank"] = serde_json::json!(i + 1);
        out.retain(|q| {
            !q["MRI"]
                .as_str()
                .unwrap_or_default()
                .eq_ignore_ascii_case(&mri)
        });
        out.push(p);
    }
    out.sort_by_key(|p| p["ItemRank"].as_u64().unwrap_or(u64::MAX));
    out
}

/// Go-to's top people: Teams' stored top-N in ItemRank order, as person
/// rows (their name, address and second line, and Teams id).
pub fn goto_people(reply: &serde_json::Value, my_oid: &str) -> Vec<serde_json::Value> {
    top_n_store(reply)
        .into_iter()
        .filter_map(|r| {
            let mri = r["MRI"].as_str().unwrap_or_default().to_string();
            let rank = r["ItemRank"].clone();
            let mut p = parse_recipients(
                &serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": [r] }] }),
                my_oid,
            )
            .pop()?;
            (p["kind"] == "person").then(|| {
                p["mri"] = serde_json::json!(mri);
                p["rank"] = rank;
                if p["mail"].is_null() {
                    p["mail"] = p["upn"].clone();
                }
                p
            })
        })
        .collect()
}

/// The top-N list has you as a personal contact (no Teams id, your
/// address): Teams turns it into you, "<name> (You)", in that place.
pub fn with_me(
    mut reply: serde_json::Value,
    my_oid: &str,
    my_mail: &str,
    my_name: &str,
) -> serde_json::Value {
    if my_oid.is_empty() || my_mail.is_empty() {
        return reply;
    }
    for g in reply["Groups"].as_array_mut().into_iter().flatten() {
        for r in g["Suggestions"].as_array_mut().into_iter().flatten() {
            // Your address, or (as ost-test1's list has it) a personal
            // contact with no name and no address: the mailbox's own card.
            let emails: Vec<&str> = r["EmailAddresses"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e.as_str())
                .collect();
            let unnamed = r["DisplayName"].as_str().unwrap_or_default().is_empty();
            let mine = r["ExternalDirectoryObjectId"]
                .as_str()
                .unwrap_or_default()
                .is_empty()
                && r["MRI"].as_str().unwrap_or_default().is_empty()
                && r["PeopleSubtype"] == "PersonalContact"
                && (emails.iter().any(|e| e.eq_ignore_ascii_case(my_mail))
                    || (emails.is_empty() && unnamed));
            if mine {
                r["ExternalDirectoryObjectId"] = serde_json::json!(my_oid);
                r["PeopleType"] = serde_json::json!("Person");
                r["PeopleSubtype"] = serde_json::json!("OrganizationUser");
                if r["DisplayName"].as_str().unwrap_or_default().is_empty() {
                    r["DisplayName"] = serde_json::json!(my_name);
                }
                if r["UserPrincipalName"]
                    .as_str()
                    .unwrap_or_default()
                    .is_empty()
                {
                    r["UserPrincipalName"] = serde_json::json!(my_mail);
                }
            }
        }
    }
    reply
}

/// Teams' zeroStateSuggestionsTopNCacheEndRank (live 20).
pub const ZERO_STATE_COUNT: usize = 20;

/// Teams' maxTopNFetchSize (live 500): the top-N store's size.
pub const TOP_N_FETCH: usize = 500;

pub fn zero_state_body() -> serde_json::Value {
    let mut body = recipients_body("");
    let mut people = body["EntityRequests"][0].clone();
    // The top-N store holds everyone the service ranks (no picker filter).
    if let Some(m) = people.as_object_mut() {
        m.remove("Filter");
        m.remove("Provenances");
        m.remove("ServeNoEmailContacts");
    }
    body["EntityRequests"] = serde_json::json!([people]);
    body["EntityRequests"][0]["Size"] = serde_json::json!(TOP_N_FETCH);
    body["Scenario"]["Name"] = serde_json::json!("peoplecache");
    body
}

/// People among picker suggestions (no groups, chats, channels or teams),
/// the first `max`.
pub fn people_only(items: Vec<serde_json::Value>, max: usize) -> Vec<serde_json::Value> {
    items
        .into_iter()
        .filter(|v| v["kind"] == "person" && !v["oid"].as_str().unwrap_or_default().is_empty())
        .take(max)
        .collect()
}

/// The x-client-flights for a results page's request: Teams' own, and
/// its bot filter's when Hide apps & bots is on.
pub fn flights_for(f: &Filters) -> String {
    if f.hide_bots {
        format!("{},FilterBotMessagesOnTeamsFlight", find::FLIGHTS)
    } else {
        find::FLIGHTS.to_string()
    }
}

/// Search `tab` as Teams' results page does.
#[allow(clippy::too_many_arguments)]
pub async fn search(
    tab: &str,
    keywords: &str,
    f: &Filters,
    from: usize,
    timezone: &str,
    my_oid: &str,
    tenant: &str,
) -> Result<Page> {
    let anchor = if my_oid.is_empty() || tenant.is_empty() {
        String::new()
    } else {
        format!("OID:{my_oid}@{tenant}")
    };
    let mut page = Page::default();
    if tab == "communities" {
        page.communities = communities(keywords).await?;
        return Ok(page);
    }
    for body in bodies(tab, keywords, f, from, timezone, my_oid, tenant) {
        let reply = find::search_raw_flights(&body, &anchor, &flights_for(f)).await?;
        read_reply(&mut page, &reply, tab == "images");
    }
    Ok(page)
}

/// Rows show whole messages (the service cuts its summaries short): each
/// message and picture result read from its conversation. The page can be
/// shown before (TASK-0496: the service's rows show at once).
pub async fn fill(client: &super::client::TeamsClient, page: &mut Page) {
    fill_by_thread(client, &mut page.messages).await;
    fill_by_thread(client, &mut page.images).await;
}

/// Read each result's message from its own conversation (results span
/// chats and channels).
async fn fill_by_thread(client: &super::client::TeamsClient, found: &mut Found) {
    use futures::StreamExt;
    let jobs: Vec<(usize, String, String)> = found
        .hits
        .iter()
        .enumerate()
        .filter(|(_, h)| !h.id.is_empty() && !h.thread.is_empty() && h.file_name.is_empty())
        .map(|(i, h)| (i, h.thread.clone(), h.id.clone()))
        .collect();
    type Read = (String, String, Option<(String, String)>);
    let read: Vec<(usize, Option<Read>)> = futures::stream::iter(jobs)
        .map(|(i, thread, id)| async move {
            let m = super::messages::read_message(client, &thread, &id)
                .await
                .ok();
            (
                i,
                m.map(|m| {
                    (
                        find::row_text(&m),
                        m.subject.clone(),
                        m.images.first().map(|im| (im.id.clone(), im.url.clone())),
                    )
                }),
            )
        })
        .buffer_unordered(6)
        .collect()
        .await;
    for (i, r) in read {
        let Some((text, subject, image)) = r else {
            continue;
        };
        let h: &mut Hit = &mut found.hits[i];
        if let Some((id, url)) = image {
            h.image_id = id;
            h.image_ams = url;
        }
        if !subject.is_empty() {
            h.text = if text.is_empty() {
                subject.clone()
            } else {
                format!("{subject} - {text}")
            };
            h.subject = subject;
        } else if !text.is_empty() {
            h.text = text;
        }
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// Teams' rule (527114 `r4`): up to 4 Teams users from your pinned
    /// items in order, a chat's members in order, never you, the call's
    /// people or anyone twice; nothing pinned, nothing suggested.
    #[test]
    fn transfer_suggestions_are_your_pinned_people() {
        let me = "8:orgid:me";
        let chats = |id: &str| -> Vec<String> {
            match id {
                "19:chat1@thread.v2" => vec![
                    "8:orgid:me".into(),
                    "8:orgid:b".into(),
                    "28:bot".into(),
                    "8:orgid:c".into(),
                ],
                "19:chat2@thread.v2" => {
                    vec!["8:orgid:d".into(), "8:orgid:e".into(), "8:orgid:f".into()]
                }
                _ => Vec::new(),
            }
        };
        let pinned: Vec<String> = [
            "8:orgid:a",
            "19:chat1@thread.v2",
            "8:orgid:b",
            "4:+15551234",
            "8:orgid:peer",
            "19:chat2@thread.v2",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let got = suggested_transfer_targets(&pinned, chats, &["8:orgid:peer".to_string()], me);
        assert_eq!(got, ["8:orgid:a", "8:orgid:b", "8:orgid:c", "8:orgid:d"]);
        assert!(suggested_transfer_targets(&[], chats, &[], me).is_empty());
    }

    #[test]
    fn hide_apps_and_bots_adds_teams_flight() {
        let off: Filters = serde_json::from_str(r#"{"kind": ""}"#).unwrap();
        assert_eq!(flights_for(&off), find::FLIGHTS);
        let on: Filters = serde_json::from_str(r#"{"hide_bots": true}"#).unwrap();
        let f = flights_for(&on);
        assert!(
            f.starts_with(find::FLIGHTS) && f.ends_with(",FilterBotMessagesOnTeamsFlight"),
            "{f}"
        );
    }

    #[test]
    fn tags_match_as_teams_searches_them() {
        let card = |id: &str, name: &str, team: &str, n: u64| serde_json::json!({"tagId": id, "tagName": name, "threadName": team, "threadId": format!("19:{id}@thread.tacv2"), "memberCount": n, "tagType": "team"});
        let cards = vec![
            card("a", "OST test tag", "OST Test Team", 1),
            card("b", "Testers", "Other", 2),
            card("c", "ost", "Zeta", 3),
            card("d", "Empty ost", "OST Test Team", 0),
            card("e", "Designers", "OST Test Team", 4),
            card("f", "my ost tag", "Alpha", 1),
        ];
        let ids = |q: &str| {
            match_tags(&cards, q)
                .iter()
                .map(|t| t["id"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        // Equal, then starting with it, then containing it; then the team's
        // name; none without members.
        assert_eq!(ids("OST"), ["c", "a", "f", "e"]);
        assert_eq!(ids("@ost"), ids("ost"));
        assert_eq!(ids("tag ost"), ["a", "f"]);
        assert!(ids("").is_empty());
        // A bare "@" finds none; "@ ost" is "ost".
        assert!(ids("@").is_empty() && ids(" @  ").is_empty());
        assert_eq!(ids("@ ost"), ids("ost"));
        let t = &match_tags(&cards, "ost test")[0];
        assert_eq!(t["kind"], "tag");
        assert_eq!(t["name"], "OST test tag (OST Test Team)");
        assert_eq!(t["count"], 1);
    }

    #[test]
    fn tags_take_their_slot_after_the_people() {
        let reply = serde_json::json!({"Groups": []});
        let tags = vec![serde_json::json!({"kind": "tag", "id": "t1", "name": "x (y)"})];
        let out = new_chat_arrange_with(&reply, "", &[], "x", &tags);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["kind"], "tag");
    }

    #[test]
    fn teams_free_people_found_by_address_go_in_the_federated_slot() {
        assert!(is_email_query("ost-personal1-5135@outlook.com"));
        assert!(!is_email_query("ost personal"));
        assert!(!is_email_query("a@b") && !is_email_query("@outlook.com"));
        assert!(!is_email_query("a@b.com/x") && !is_email_query("a b@c.com"));
        let found = external_candidates(
            &serde_json::json!([
                {"mri": "8:live:.cid.abc", "displayName": "OST Personal 1", "type": "TflConsumer", "emailsInfo": []},
                {"mri": "8:orgid:x", "displayName": "Someone federated", "type": "Federated"}
            ]),
            "ost-personal1-5135@outlook.com",
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["id"], "8:live:.cid.abc");
        assert_eq!(found[0]["sub"], "ost-personal1-5135@outlook.com");
        assert_eq!(found[0]["external"], true);
        let person = |i: usize| serde_json::json!({"kind": "person", "id": format!("p{i}")});
        let mut out: Vec<serde_json::Value> = (0..7).map(person).collect();
        out.insert(2, serde_json::json!({"kind": "chat", "id": "c"}));
        insert_external(&mut out, found.clone());
        // After five people (and the chat among them), ahead of the rest.
        assert_eq!(out[6]["id"], "8:live:.cid.abc");
        let mut few = vec![person(0)];
        insert_external(&mut few, found);
        assert_eq!(few[1]["id"], "8:live:.cid.abc");
    }

    #[test]
    fn new_chat_arranges_as_teams() {
        // Substrate's answer for "OST" (shape as captured 2026-11-20).
        let person = |n: &str, id: &str, sub: &str| serde_json::json!({"DisplayName": n, "ExternalDirectoryObjectId": id, "PeopleSubtype": sub, "UserPrincipalName": format!("{id}@x.com"), "EmailAddresses": [format!("{id}@x.com")]});
        let mut ppl: Vec<serde_json::Value> = vec![
            person("OST Test 2", "t2", "OrganizationUser"),
            person("OST Guest 02", "g2", "Guest"),
            person("OST Guest 01", "g1", "Guest"),
            person("OST Test 1", "me", "OrganizationUser"),
            person("OST Test 3", "t3", "OrganizationUser"),
            person("OST Test Team", "team", "UnifiedGroup"),
            person("No id", "", "OrganizationUser"),
        ];
        for i in 3..10 {
            ppl.push(person(
                &format!("OST Guest 0{i}"),
                &format!("g{i}"),
                "Guest",
            ));
        }
        ppl.push(person("OST Test Community", "comm", "UnifiedGroup"));
        let chat = |n: &str, id: &str| serde_json::json!({"Name": n, "ThreadId": id});
        let chan = |n: &str, id: &str| serde_json::json!({"Name": n, "ThreadId": id, "TeamName": "OST Test Team", "GroupId": "gid"});
        let reply = serde_json::json!({"Groups": [
            {"Type": "People", "Suggestions": ppl},
            {"Type": "Chat", "Suggestions": [chat("OST group test", "19:a"), chat("OST TEST group call", "19:b"), chat("Meeting", "19:meeting_m"), chat("Not mine", "19:z")]},
            {"Type": "Channel", "Suggestions": [chan("OST layout test", "19:c1"), chan("OST test channel", "19:c2")]},
        ]});
        let lc = |id: &str, t: &str, time: i64| LocalChat {
            id: id.into(),
            topic: t.into(),
            group: true,
            meeting: id.starts_with("19:meeting_"),
            time,
            channel_team: String::new(),
        };
        let lch = |id: &str, t: &str, time: i64| LocalChat {
            id: id.into(),
            topic: t.into(),
            time,
            channel_team: "OST Test Team".into(),
            ..Default::default()
        };
        let local = [
            lc("19:a", "OST group test", 9),
            lc("19:b", "OST TEST group call", 8),
            lc("19:meeting_m", "Meeting", 7),
            lc("19:e", "OST empty chat test", 6),
            lc("19:l", "OST large chat test", 5),
            lc("19:o", "Other", 4),
            lch("19:c1", "OST layout test", 1),
            lch("19:c3", "OST threads test", 3),
            lch("19:c4", "OST test channel 2", 2),
            lch("19:c5", "OST test channel 3", 1),
            lch("19:g", "General", 9),
        ];
        let out = new_chat_arrange(&reply, "me", &local, "OST");
        let names: Vec<&str> = out
            .iter()
            .map(|v| v["plain_name"].as_str().or(v["name"].as_str()).unwrap())
            .collect();
        assert_eq!(
            names,
            [
                "OST Test 2",
                "OST Guest 02",
                "OST Guest 01",
                "OST Test 1",
                "OST Test 3",
                "OST group test",
                "OST TEST group call",
                "OST empty chat test",
                "OST layout test",
                "OST test channel",
                "OST threads test",
                "OST Test Team",
                "OST Test Community",
                "OST Guest 03",
                "OST Guest 04",
                "OST Guest 05",
                "OST Guest 06",
                "OST Guest 07",
                "OST Guest 08",
                "OST Guest 09",
                "OST large chat test",
                "OST test channel 2"
            ]
        );
        assert_eq!(out[3]["you"], true);
        assert_eq!(out[1]["sub"], "g2@x.com");
        assert_eq!(out[8]["sub"], "OST Test Team");
        // "OST group": no one matches, the chats do.
        let reply = serde_json::json!({"Groups": [{"Type": "Chat", "Suggestions": [chat("OST group test", "19:a")]}]});
        let out = new_chat_arrange(&reply, "me", &local, "OST group");
        assert_eq!(
            out.iter()
                .map(|v| v["name"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["OST group test", "OST TEST group call"]
        );
        assert_eq!(local_chat_rank("OST group test", "ost gr"), Some(2));
        assert_eq!(local_chat_rank("OST group test", "group"), Some(4));
        assert_eq!(local_chat_rank("OST group test", "roup"), None);
    }

    #[test]
    fn communities_read_engages_reply() {
        let reply = serde_json::json!({"data": {"search": {"groups": {"edges": [
            {"node": {"id": "g1", "displayName": "OST community", "description": "A test", "avatarUrlTemplate": "https://x/{width}x{height}", "isOfficial": true, "viewerMembershipStatus": "MEMBER", "privacy": "PUBLIC", "hasDefaultAvatar": false}},
            {"node": {"id": "g2", "displayName": "Other", "description": "", "avatarUrlTemplate": "https://x/d", "isOfficial": false, "viewerMembershipStatus": "NOT_MEMBER", "privacy": "PRIVATE", "hasDefaultAvatar": true}}
        ], "pageInfo": {"hasNextPage": false, "endCursor": null}}}}});
        let c = read_communities(&reply);
        assert_eq!(c.len(), 2);
        assert_eq!(
            (c[0].name.as_str(), c[0].avatar.as_str(), c[0].official),
            ("OST community", "https://x/{width}x{height}", true)
        );
        assert_eq!(c[1].avatar, "");
        assert!(
            read_communities(&serde_json::json!({"data": {"search": {"groups": {"edges": []}}}}))
                .is_empty()
        );
        assert!(COMMUNITY_SEARCH.contains("query CommunitySearchTeams($query: String!)"));
    }

    /// Every string in `v` (to find where the keywords landed).
    fn strings(v: &serde_json::Value, out: &mut Vec<String>) {
        match v {
            serde_json::Value::String(s) => out.push(s.clone()),
            serde_json::Value::Array(a) => a.iter().for_each(|x| strings(x, out)),
            serde_json::Value::Object(o) => o.values().for_each(|x| strings(x, out)),
            _ => {}
        }
    }

    #[test]
    fn keywords_with_quotes_backslashes_and_placeholders_survive() {
        // H2: a query ending in `"` used to leave a dangling backslash in the
        // template text, so every tab's body failed to parse (0 results).
        for q in [
            r#""quarterly report""#,
            r#"say "hi" there"#,
            r"C:\temp\",
            r"trailing\\",
            "{TZ} and {QUERY} and {WINTZ}",
        ] {
            for tab in TABS {
                let b = bodies(
                    tab,
                    q,
                    &Filters::default(),
                    0,
                    "America/Los_Angeles",
                    "o",
                    "t",
                );
                assert!(!b.is_empty(), "{tab} {q}");
                let mut all = Vec::new();
                b.iter().for_each(|x| strings(x, &mut all));
                assert!(all.iter().any(|s| s == q), "{tab}: {q} not sent as is");
            }
        }
        // The time zone still fills its own placeholder.
        let m = bodies(
            "messages",
            "{TZ}",
            &Filters::default(),
            0,
            "Europe/Oslo",
            "",
            "",
        );
        let mut all = Vec::new();
        strings(&m[0], &mut all);
        assert!(all.iter().any(|s| s == "Europe/Oslo"));
        assert!(all.iter().any(|s| s == "{TZ}"));
    }

    #[test]
    fn fill_placeholders_is_one_pass() {
        let mut v = serde_json::json!({"a": ["x {QUERY} y {TZ}", "{", "{Q", 3], "b": "{WINTZ}"});
        fill_placeholders(
            &mut v,
            &[("{QUERY}", "{TZ}\\\""), ("{TZ}", "UTC"), ("{WINTZ}", "W")],
        );
        assert_eq!(
            v,
            serde_json::json!({"a": ["x {TZ}\\\" y UTC", "{", "{Q", 3], "b": "W"})
        );
    }

    #[test]
    fn every_tab_has_teams_request() {
        for tab in TABS {
            let b = bodies(
                tab,
                "OST test",
                &Filters::default(),
                0,
                "America/Los_Angeles",
                "o",
                "t",
            );
            assert!(!b.is_empty(), "{tab}");
            let text = serde_json::to_string(&b).unwrap();
            assert!(
                !text.contains("{QUERY}") && !text.contains("{TZ}") && !text.contains("{WINTZ}"),
                "{tab}"
            );
        }
        assert_eq!(
            bodies("images", "x", &Filters::default(), 0, "UTC", "", "").len(),
            2
        );
        let m = bodies(
            "meetings",
            "x",
            &Filters::default(),
            0,
            "America/Los_Angeles",
            "",
            "",
        );
        assert_eq!(m[0]["timezone"], "Pacific Standard Time");
    }

    #[test]
    fn recipients_come_in_teams_order_with_teams_lines() {
        // As the service answered "OST T" (Share this file, 2026-11-11).
        let reply = serde_json::json!({
            "Groups": [
                { "Type": "People", "Suggestions": [
                    { "DisplayName": "OST Test 2", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test2@x.com", "ExternalDirectoryObjectId": "9EDCC62F", "ReferenceId": "r1" },
                    { "DisplayName": "OST Test 1", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test1@x.com", "ExternalDirectoryObjectId": "4287e791", "JobTitle": "Tester", "ReferenceId": "r2" },
                    { "DisplayName": "OST Test Team", "PeopleType": "Group", "PeopleSubtype": "UnifiedGroup", "ReferenceId": "r3" }
                ] },
                { "Type": "Team", "Suggestions": [{ "Name": "OST Test Team", "ThreadId": "19:team@thread.tacv2", "GroupId": "g", "ReferenceId": "r14" }] },
                { "Type": "Channel", "Suggestions": [{ "Name": "OST test channel", "ThreadId": "19:c@thread.tacv2", "TeamName": "OST Test Team", "GroupId": "g", "ReferenceId": "r9" }] },
                { "Type": "Chat", "Suggestions": [{ "Name": "OST group test", "ThreadId": "19:g@thread.v2", "ThreadType": "Chat", "ReferenceId": "r8" }] }
            ],
            "LayoutHints": { "BestMatchSuggestions": [
                { "ReferenceId": "r1" }, { "ReferenceId": "r2" }, { "ReferenceId": "r3" }, { "ReferenceId": "r8" }, { "ReferenceId": "r14" }, { "ReferenceId": "r9" }
            ] }
        });
        let r = parse_recipients(&reply, "4287E791");
        let lines: Vec<(String, String)> = r
            .iter()
            .map(|v| {
                (
                    v["name"].as_str().unwrap().to_string(),
                    v["sub"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        assert_eq!(
            lines,
            [
                ("OST Test 2".to_string(), "OST-TEST2".to_string()),
                (
                    "OST Test 1 (You)".to_string(),
                    "(OST-TEST1) Tester".to_string()
                ),
                ("OST group test".to_string(), String::new()),
                ("OST Test Team".to_string(), String::new()),
                ("OST test channel".to_string(), "OST Test Team".to_string()),
            ]
        );
        assert_eq!(r[0]["oid"], "9edcc62f");
        assert_eq!(r[4]["id"], "19:c@thread.tacv2");
        // The new chat form keeps the people only.
        let people = people_only(r, 20);
        assert_eq!(people.len(), 2);
        assert_eq!(people[1]["name"], "OST Test 1 (You)");
    }

    #[test]
    fn guests_show_their_email_and_are_marked() {
        // As Teams' new chat form shows them (winpc, 2026-11-16).
        let reply = serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": [
            { "DisplayName": "OST Guest 08", "PeopleType": "Person", "PeopleSubtype": "Guest", "UserPrincipalName": "ostguest08_x.com#EXT#@y.onmicrosoft.com", "EmailAddresses": ["ostguest08@x.com"], "ExternalDirectoryObjectId": "e7dbe546", "ReferenceId": "r1" },
            { "DisplayName": "Randy Northrup", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "Randy@x.com", "ExternalDirectoryObjectId": "5050c9d6", "ReferenceId": "r2" }
        ] }] });
        let r = parse_recipients(&reply, "");
        assert_eq!(r[0]["sub"], "ostguest08@x.com");
        assert_eq!(r[0]["guest"], true);
        assert_eq!(r[1]["sub"], "RANDY");
        assert_eq!(r[1]["guest"], false);
        // You, as the top-N list has you (a personal contact).
        let top = serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": [
            { "DisplayName": "OST Test 2", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test2@x.com", "ExternalDirectoryObjectId": "9edcc62f", "ReferenceId": "a" },
            { "DisplayName": "OST Test Team", "PeopleType": "Group", "PeopleSubtype": "UnifiedGroup", "ReferenceId": "b" },
            { "PeopleType": "Person", "PeopleSubtype": "PersonalContact", "EmailAddresses": ["OST-test1@x.com"], "ReferenceId": "c" },
            { "DisplayName": "OST Guest 08", "PeopleType": "Other", "PeopleSubtype": "Guest", "MRI": "8:orgid:e7dbe546", "EmailAddresses": ["g8@y.com"], "ReferenceId": "d" }
        ] }] });
        let names: Vec<String> = people_only(
            parse_recipients(
                &with_me(top, "4287e791", "ost-test1@x.com", "OST Test 1"),
                "4287e791",
            ),
            20,
        )
        .iter()
        .map(|p| {
            format!(
                "{} | {}",
                p["name"].as_str().unwrap(),
                p["sub"].as_str().unwrap()
            )
        })
        .collect();
        assert_eq!(
            names,
            [
                "OST Test 2 | OST-TEST2",
                "OST Test 1 (You) | OST-TEST1",
                "OST Guest 08 | g8@y.com"
            ]
        );
        // The status message's @ alone (TASK-0439): the same people, you
        // under your name, each with their address (Teams on winpc,
        // 2026-12-01: "OST Test 1 | ost-test1@…").
        let top = serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": [
            { "DisplayName": "OST Test 2", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test2@x.com", "EmailAddresses": ["ost-test2@x.com"], "ExternalDirectoryObjectId": "9edcc62f", "ReferenceId": "a" },
            { "DisplayName": "OST Test Room", "PeopleType": "Other", "PeopleSubtype": "Room", "MRI": "8:orgid:42401e65", "ExternalDirectoryObjectId": "42401e65", "ReferenceId": "r" },
            { "DisplayName": "OST Test Team", "PeopleType": "Group", "PeopleSubtype": "UnifiedGroup", "ReferenceId": "b" },
            { "PeopleType": "Person", "PeopleSubtype": "PersonalContact", "ReferenceId": "c" },
            { "DisplayName": "OST Guest 08", "PeopleType": "Other", "PeopleSubtype": "Guest", "MRI": "8:orgid:e7dbe546", "UserPrincipalName": "g8_y.com#EXT#@x.com", "EmailAddresses": ["g8@y.com"], "ReferenceId": "d" }
        ] }] });
        let rows: Vec<String> = zero_state_mention_rows(
            &with_me(top, "4287e791", "ost-test1@x.com", "OST Test 1"),
            "4287e791",
        )
        .iter()
        .map(|p| {
            format!(
                "{} {} {}",
                p["oid"].as_str().unwrap(),
                p["name"].as_str().unwrap(),
                p["mail"].as_str().unwrap()
            )
        })
        .collect();
        assert_eq!(
            rows,
            [
                "9edcc62f OST Test 2 ost-test2@x.com",
                "4287e791 OST Test 1 ost-test1@x.com",
                "e7dbe546 OST Guest 08 g8@y.com"
            ]
        );
        // Only the first 20 places count, whatever they hold.
        let many: Vec<serde_json::Value> = (0..22)
            .map(|i| {
                if i < 3 {
                    serde_json::json!({ "DisplayName": format!("Team {i}"), "PeopleType": "Group", "PeopleSubtype": "UnifiedGroup", "ReferenceId": format!("g{i}") })
                } else {
                    serde_json::json!({ "DisplayName": format!("P{i}"), "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "ExternalDirectoryObjectId": format!("o{i}"), "UserPrincipalName": format!("p{i}@x.com"), "ReferenceId": format!("p{i}") })
                }
            })
            .collect();
        let rows = zero_state_mention_rows(
            &serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": many }] }),
            "",
        );
        assert_eq!(rows.len(), 17);
        assert_eq!(rows[16]["name"], "P19");
        assert_eq!(rows[16]["mail"], "p19@x.com");
        let z = zero_state_body();
        assert_eq!(z["Scenario"]["Name"], "peoplecache");
        assert_eq!(z["EntityRequests"].as_array().unwrap().len(), 1);
        assert_eq!(z["EntityRequests"][0]["EntityType"], "People");
        assert_eq!(z["EntityRequests"][0]["Query"]["QueryString"], "");
    }

    #[test]
    fn top_n_store_is_teams_people_store() {
        // As winpc's store had it (2026-11-28): ranks are places in the
        // reply; a suggestion without a Teams id isn't kept.
        let reply = serde_json::json!({ "Groups": [{ "Type": "People", "Suggestions": [
            { "DisplayName": "OST Test 2", "MRI": "8:orgid:b", "ExternalDirectoryObjectId": "b", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test2@x.com" },
            { "DisplayName": "ost-personal2-0238", "MRI": "8:orgid:c", "ExternalDirectoryObjectId": "c", "PeopleType": "Other", "PeopleSubtype": "Guest", "EmailAddresses": ["p2@outlook.com"], "UserPrincipalName": "p2_outlook.com#EXT#@x.onmicrosoft.com" },
            { "DisplayName": "", "PeopleType": "Person", "PeopleSubtype": "PersonalContact", "EmailAddresses": [] },
            { "DisplayName": "OST Test 1", "MRI": "8:orgid:a", "ExternalDirectoryObjectId": "a", "PeopleType": "Person", "PeopleSubtype": "OrganizationUser", "UserPrincipalName": "ost-test1@x.com" }
        ] }], "LayoutHints": { "BestMatchSuggestions": [] } });
        let store = top_n_store(&reply);
        let ranks: Vec<(String, u64)> = store
            .iter()
            .map(|p| {
                (
                    p["DisplayName"].as_str().unwrap().to_string(),
                    p["ItemRank"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            ranks,
            [
                ("OST Test 2".to_string(), 1),
                ("ost-personal2-0238".to_string(), 2),
                ("OST Test 1".to_string(), 4)
            ]
        );
        let rows = goto_people(&reply, "a");
        let names: Vec<String> = rows
            .iter()
            .map(|p| {
                format!(
                    "{} {} {}",
                    p["name"].as_str().unwrap(),
                    p["mri"].as_str().unwrap(),
                    p["sub"].as_str().unwrap()
                )
            })
            .collect();
        assert_eq!(
            names,
            [
                "OST Test 2 8:orgid:b OST-TEST2",
                "ost-personal2-0238 8:orgid:c p2@outlook.com",
                "OST Test 1 (You) 8:orgid:a OST-TEST1"
            ]
        );
        // Refreshed once a day; a kept list with an expiry of 0 stays.
        let day = 86_400_000;
        assert!(top_n_due(0, 5, day));
        assert!(!top_n_due(1_000, 1_000 + day, day));
        assert!(top_n_due(1_000, 1_001 + day, day));
        assert!(!top_n_due(1_000, 1_000 + 10 * day, 0));
    }

    #[test]
    fn files_grid_asks_for_teams_page() {
        let list = bodies("files", "x", &Filters::default(), 0, "UTC", "", "");
        assert_eq!(list[0]["entityRequests"][0]["size"], 25);
        let grid = bodies(
            "files",
            "x",
            &Filters {
                grid: true,
                ..Default::default()
            },
            0,
            "UTC",
            "",
            "",
        );
        assert_eq!(grid[0]["entityRequests"][0]["size"], 24);
    }

    #[test]
    fn message_filters_are_teams_terms() {
        // As Teams sent them (Messages tab, "OST test").
        let none = Filters::default();
        assert_eq!(
            message_query("OST test", &none, "", false),
            "NOT (isClientSoftDeleted:TRUE) OST test"
        );
        assert_eq!(
            message_query("OST test", &none, "", true),
            "NOT (isClientSoftDeleted:TRUE) AND OST test"
        );
        let chat = Filters {
            kind: "chat".into(),
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &chat, "", false),
            "NOT (Extension_SkypeSpaces_ConversationPost_Extension_ThreadType_String:(topic OR space)) AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        let b = bodies("messages", "OST test", &chat, 0, "UTC", "", "");
        assert_eq!(
            b[0]["entityRequests"][0]["Filter"],
            serde_json::json!({"Term": {"ConversationType": "OneToOne"}})
        );
        // Type ▸ Channel: the thread-type clause only, no filter term.
        let chan = Filters {
            kind: "channel".into(),
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &chan, "", false),
            "(Extension_SkypeSpaces_ConversationPost_Extension_ThreadType_String:(topic OR space)) AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        assert!(
            bodies("messages", "OST test", &chan, 0, "UTC", "", "")[0]["entityRequests"][0]
                .get("Filter")
                .is_none()
        );
        let mention = Filters {
            mentions: true,
            ..Default::default()
        };
        assert_eq!(
            message_query(
                "OST test",
                &mention,
                "4287e791-1b98-4963-8b94-281c50472683",
                false
            ),
            "mentions:4287e7911b9849638b94281c50472683 AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        let att = Filters {
            attachment: true,
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &att, "", false),
            "hasattachment:yes AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        let inchat = Filters {
            in_kind: "chat".into(),
            in_thread: "19:ef2@thread.v2".into(),
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &inchat, "", false),
            "clientthreadid:19:ef2@thread.v2 AND NOT (Extension_SkypeSpaces_ConversationPost_Extension_ThreadType_String:(topic OR space)) AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        // In ▸ a channel (as Teams sent it).
        let inchan = Filters {
            in_kind: "channel".into(),
            in_thread: "19:7826@thread.tacv2".into(),
            in_group: "1fac3ae3".into(),
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &inchan, "", false),
            "clientthreadid:19:7826@thread.tacv2 AND NOT (isClientSoftDeleted:TRUE) OST test"
        );
        assert_eq!(
            bodies("messages", "OST test", &inchan, 0, "UTC", "", "")[0]["entityRequests"][0]["Filter"],
            serde_json::json!({"Term": {"GroupId": "1fac3ae3"}})
        );
        // In ▸ a team (as Teams sent it for OST Test Team, 2026-11-13).
        let inteam = Filters {
            in_kind: "team".into(),
            in_thread: "19:ekCPvoD9@thread.tacv2".into(),
            in_group: "1fac3ae3".into(),
            ..Default::default()
        };
        assert_eq!(
            message_query("channel reply", &inteam, "", false),
            "clientthreadid:19:ekCPvoD9@thread.tacv2 AND NOT (isClientSoftDeleted:TRUE) channel reply"
        );
        assert_eq!(
            bodies("messages", "channel reply", &inteam, 0, "UTC", "", "")[0]["entityRequests"][0]
                ["Filter"],
            serde_json::json!({"Term": {"GroupId": "1fac3ae3"}})
        );
        let from = Filters {
            person_mail: "a@b.c".into(),
            person_oid: "o1".into(),
            person_from: true,
            ..Default::default()
        };
        assert_eq!(
            message_query("OST test", &from, "", false),
            "NOT (isClientSoftDeleted:TRUE) a@b.c OST test"
        );
        let b = bodies("messages", "OST test", &from, 0, "UTC", "", "t1");
        assert_eq!(
            b[0]["entityRequests"][0]["query"]["queryAnnotations"],
            serde_json::json!([{"type": "People", "text": "a@b.c", "userId": "o1", "tenantId": "t1", "subtype": ["Sharer"]}])
        );
    }

    #[test]
    fn replies_fill_the_page_in_teams_order() {
        let reply = serde_json::json!({
            "SearchTerms": ["ost", "test"],
            "EntitySets": [
                {"EntityType": "Chat", "Position": 2, "ResultSets": [{"Total": 2, "Results": [{"Source": {"Name": "OST group test", "ThreadId": "19:a@thread.v2", "ThreadType": "Chat", "Members": ["R N", "OST Test 1"], "TotalChatMembersCount": 2, "LastMessageTime": "2026-11-09T11:32:21Z", "ChatMembers": [{"MRI": "8:orgid:x"}]}}]}]},
                {"EntityType": "TeamsChannel", "Position": 3, "ResultSets": [{"Total": 1, "Results": [{"Source": {"Name": "OST test channel", "ThreadId": "19:c@thread.tacv2", "TeamName": "OST Test Team", "GroupId": "g"}}]}]}
            ],
            "AnswerEntitySets": [{"ResultSets": [{"Results": [{"Source": {"Subject": "OST calendar test", "Start": "2026-11-06T23:00:00Z", "End": "2026-11-06T23:30:00Z", "IsOrganizer": true, "OnlineMeeting": {"JoinUrl": "https://teams/l/meetup-join/x"}, "EventId": {"Id": "e1"}}}]}]}],
            "WholePageRankings": [{"Cards": [{"EntityCards": [{"EntityType": "Message"}, {"EntityType": "Chat"}, {"EntityType": "TeamsChannel"}, {"EntityType": "File"}, {"EntityType": "Event"}]}]}]
        });
        let mut p = Page::default();
        read_reply(&mut p, &reply, false);
        assert_eq!(
            p.order,
            ["messages", "groupchats", "channels", "files", "meetings"]
        );
        assert_eq!(p.terms, ["ost", "test"]);
        assert_eq!(
            (p.chats[0].name.as_str(), p.chats[0].member_count),
            ("OST group test", 2)
        );
        assert_eq!(p.channels[0].team, "OST Test Team");
        assert_eq!(p.events[0].join_url, "https://teams/l/meetup-join/x");
        assert!(p.events[0].is_organizer);
    }
}

/// Teams free's people search, as its new chat picker asks (captured on
/// teams.live.com 2026-11-28): `POST {mt}/beta/users/searchUsers` with
/// the bearer and Skype token and `x-ms-client-caller: people-picker`. A
/// whole email address is looked up as one (`{"emails": [it]}`), anything
/// else (a name, a phone number) as a keyword
/// (`{"emails": [], "phones": [], "searchKeyWord": …}`, `resultCount=20`).
/// The answer is keyed by the query: `{<q>: {"userProfiles": […], "status":
/// "Success"|"NotFound"}}`.
pub async fn personal_people(
    client: &super::client::TeamsClient,
    keyword: &str,
) -> Result<Vec<serde_json::Value>> {
    let q = keyword.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let (base, token) = super::tabs::middle_tier(client).await?;
    let email = is_email_query(q);
    let (path, body) = if email {
        (
            "searchUsers?ggEnabled=true",
            serde_json::json!({ "emails": [q], "phones": [] }),
        )
    } else {
        (
            "searchUsers?ggEnabled=true&resultCount=20",
            serde_json::json!({ "emails": [], "phones": [], "searchKeyWord": q }),
        )
    };
    let req = client
        .http()
        .post(format!("{base}/beta/users/{path}"))
        .header("x-ms-client-caller", "people-picker")
        .header("x-ms-client-type", "cdlworker");
    let v: serde_json::Value = client
        .middle_tier_auth(req, &token)
        .json(&body)
        .send()
        .await?
        .error_for_status()
        .context("People search")?
        .json()
        .await?;
    Ok(personal_candidates(
        &v,
        client.self_mri().as_deref().unwrap_or_default(),
    ))
}

/// searchUsers' answer as picker rows (`{kind: "person", id: <MRI>, name,
/// sub, external}`): Teams free people, and work users (`"Federated"`,
/// External, with their address); you as "{name} (You)", first, as Teams
/// lists you.
pub fn personal_candidates(v: &serde_json::Value, me: &str) -> Vec<serde_json::Value> {
    let mut out: Vec<serde_json::Value> = v
        .as_object()
        .into_iter()
        .flat_map(|o| o.values())
        .flat_map(|r| r["userProfiles"].as_array().cloned().unwrap_or_default())
        .filter_map(|p| {
            let p = super::directory::with_listed_email(p);
            let mri = p["mri"]
                .as_str()
                .filter(|m| crate::identity::is_person_mri(m))?;
            let name = p["displayName"].as_str().filter(|n| !n.trim().is_empty())?;
            let mail = p["email"].as_str().unwrap_or_default();
            let external = p["type"].as_str() == Some("Federated");
            let mine = mri.eq_ignore_ascii_case(me);
            // (A work user's second line is their organization, as Teams
            // free lists them.)
            let org = p["tenantName"].as_str().unwrap_or_default();
            Some(serde_json::json!({
                "kind": "person",
                "id": mri,
                "name": if mine { format!("{name} (You)") } else { name.to_string() },
                "plain_name": name,
                "sub": if external { org } else { "" },
                "upn": mail,
                "external": external,
                "me": mine,
            }))
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    out.retain(|p| seen.insert(p["id"].as_str().unwrap_or_default().to_ascii_lowercase()));
    out.sort_by_key(|p| p["me"].as_bool() != Some(true));
    out
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod personal_people_tests {
    use super::*;

    #[test]
    fn teams_free_search_answers_as_picker_rows() {
        // searchUsers for "OST" and for a work address, from OST Personal 1
        // (2026-11-28; trimmed).
        let v = serde_json::json!({"ost":{"userProfiles":[
            {"displayName":"OST Personal 2","type":"TFLUser","mri":"8:live:.cid.ca2738c364862c6","emailsInfo":[]},
            {"displayName":"RND_OST 111","type":"TFLUser","mri":"8:csd_111"},
            {"displayName":"OST Personal 1","type":"TFLUser","mri":"8:live:.cid.77ac230600c33285"},
            {"displayName":"","type":"TFLUser","mri":"8:live:x"}
        ],"status":"Success"}});
        let rows = personal_candidates(&v, "8:live:.cid.77ac230600c33285");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["name"], "OST Personal 1 (You)");
        assert_eq!(rows[1]["id"], "8:live:.cid.ca2738c364862c6");
        assert_eq!(rows[2]["id"], "8:csd_111");
        assert_eq!(rows[1]["external"], false);
        let w = serde_json::json!({"ost-test3@scnetsolutions.com":{"userProfiles":[
            {"displayName":"OST Test 3","type":"Federated","mri":"8:orgid:01c4860d-5776-4b16-8736-6a739fcc8b34","email":"ost-test3@scnetsolutions.com","tenantName":"Secure Coast Network Solutions"}
        ],"status":"Success"}});
        let rows = personal_candidates(&w, "8:live:.cid.77ac230600c33285");
        assert_eq!(rows[0]["external"], true);
        assert_eq!(rows[0]["sub"], "Secure Coast Network Solutions");
        assert_eq!(rows[0]["upn"], "ost-test3@scnetsolutions.com");
        let none = serde_json::json!({"a@b.com":{"userProfiles":[],"status":"NotFound"}});
        assert!(personal_candidates(&none, "").is_empty());
    }
}

#[cfg(test)]
#[path = "search_net_tests.rs"]
mod net_tests;

#[cfg(test)]
#[path = "search_people_tests.rs"]
mod people_tests;

#[cfg(test)]
#[path = "search_zone_tests.rs"]
mod zone_tests;

#[cfg(test)]
#[path = "search_query_tests.rs"]
mod query_tests;
