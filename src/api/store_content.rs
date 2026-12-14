//! Teams' Store data: its collections (the store content doc on the CDN,
//! over the burnt-in collection list), the ranked catalog, and the
//! in-context Store that "Add agent to the chat/channel" opens.
//! docs/spec/store.md has the measurements and sources.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result};
use serde::Serialize;

use super::app_details;
use super::client::TeamsClient;
use super::ecs;

const CDN: &str = "https://res.cdn.office.net/teamsappdata/evergreen-assets/storecontent";

/// Teams' burnt-in defaults for the settings the Store reads, its
/// collection list and the en-us strings of their titles.
fn defaults() -> &'static serde_json::Value {
    static D: OnceLock<serde_json::Value> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(include_str!("store_defaults.json")).unwrap_or_default())
}

/// An extensibility setting: ECS, else Teams' burnt-in default.
fn setting(key: &str) -> serde_json::Value {
    let base = defaults().pointer(&format!("/settings/{key}")).cloned();
    match (ecs::setting("extensibility", key), base) {
        // An object from ECS is laid over the default object, key by key,
        // as Teams merges its settings (BotTeam stays when ECS sends Bot).
        (Some(serde_json::Value::Object(over)), Some(serde_json::Value::Object(mut b))) => {
            b.extend(over);
            serde_json::Value::Object(b)
        }
        (Some(v), _) => v,
        (None, Some(b)) => b,
        (None, None) => serde_json::Value::Null,
    }
}

fn flag(key: &str) -> bool {
    setting(key).as_bool().unwrap_or(false)
}

/// A title key's English text (keys start with "_"); other titles as they are.
pub fn text(key: &str) -> String {
    if key.starts_with('_') {
        defaults()
            .pointer("/strings")
            .and_then(|s| s.get(key))
            .and_then(|v| v.as_str())
            .unwrap_or(key)
            .to_string()
    } else {
        key.to_string()
    }
}

/// Teams' activeFlags rule: every flag set, every "!flag" unset.
fn active(flags: Option<&serde_json::Value>) -> bool {
    flags
        .and_then(|f| f.as_array())
        .into_iter()
        .flatten()
        .filter_map(|f| f.as_str())
        .all(|f| match f.strip_prefix('!') {
            Some(off) => !flag(off),
            None => flag(f),
        })
}

/// The store content doc's path: `apps[/smb|/edu]/{doc}.json{?query}`.
pub fn content_path(doc: &str, license: Option<&serde_json::Value>, ts: u64) -> String {
    let sku = license
        .map(|l| {
            let cat = l
                .get("eduLicenseSkuAndCategory")
                .and_then(|c| c.as_str())
                .unwrap_or_default();
            if cat.contains("Student") || cat.contains("Teacher") {
                "/edu"
            } else if l
                .get("isTeamsSmb")
                .and_then(|b| b.as_bool())
                .unwrap_or(false)
            {
                "/smb"
            } else {
                ""
            }
        })
        .unwrap_or("");
    let (path, query) = match doc.find('?') {
        Some(i) => (&doc[..i], &doc[i..]),
        None => (doc, ""),
    };
    let file = if path.to_lowercase().ends_with(".json") {
        path.to_string()
    } else {
        format!("{path}.json")
    };
    let sep = if query.is_empty() { '?' } else { '&' };
    format!("apps{sku}/{file}{query}{sep}ts={ts}")
}

/// A collection as Teams merges it: the burnt-in entry (when its flags
/// hold) under the content doc's entry of the same id.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Collection {
    pub id: String,
    pub title: String,
    /// Catalog categories it lists (linkedEntities).
    pub linked: Vec<String>,
    /// Apps it lists by id (itemsList), when it isn't a category.
    pub items: Vec<String>,
    pub hidden: bool,
    /// A category's featured apps (a doc collection whose first item links
    /// this one, then "featured" items: Teams shows them first), and the
    /// id of that featured collection (its rank list orders them).
    pub featured: Vec<String>,
    pub featured_by: String,
    /// On the Store's home feed, in `feed_order` (Teams' isInFeed /
    /// feedOrder), with its description.
    pub in_feed: bool,
    pub feed_order: Option<i64>,
    pub description: String,
    /// A category group's collections (its childCollectionId items).
    pub children: Vec<String>,
    /// Where the Store's header menus list it: "featured" or "category",
    /// grouped by `nav_sub` (dividers) in `nav_order`.
    pub nav_section: String,
    pub nav_sub: String,
    pub nav_order: Option<i64>,
    /// Teams hides its apps' ratings (disableRatings: your org's apps).
    pub no_ratings: bool,
}

/// Merge the burnt-in collections with the content doc's.
pub fn collections_from(content: &serde_json::Value) -> Vec<Collection> {
    let s = |v: &serde_json::Value, k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let list = |v: &serde_json::Value, k: &str| -> Vec<String> {
        v.get(k)
            .and_then(|x| x.as_array())
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect()
    };
    let mut out: Vec<Collection> = defaults()
        .pointer("/collections")
        .and_then(|c| c.as_array())
        .into_iter()
        .flatten()
        .filter(|c| active(c.get("activeFlags")))
        .map(|c| Collection {
            id: s(c, "collectionId"),
            title: s(c, "title"),
            linked: list(c, "linkedEntities"),
            items: Vec::new(),
            hidden: c.get("isHidden").and_then(|h| h.as_bool()).unwrap_or(false),
            in_feed: c.get("isInFeed").and_then(|h| h.as_bool()).unwrap_or(false),
            feed_order: c.get("feedOrder").and_then(|h| h.as_i64()),
            description: s(c, "description"),
            nav_section: s(c, "navSection"),
            nav_sub: s(c, "navSubSection"),
            nav_order: c.get("navSectionOrder").and_then(|h| h.as_i64()),
            no_ratings: c
                .get("disableRatings")
                .and_then(|h| h.as_bool())
                .unwrap_or(false),
            ..Default::default()
        })
        .collect();
    let mut featured: Vec<(String, String, Vec<String>)> = Vec::new();
    for c in content
        .get("collectionsList")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
    {
        let id = s(c, "id");
        let typed: Vec<(String, String)> = c
            .get("itemsList")
            .and_then(|l| l.as_array())
            .into_iter()
            .flatten()
            .filter_map(|i| Some((i.get("id")?.as_str()?.to_string(), s(i, "type"))))
            .collect();
        let children: Vec<String> = typed
            .iter()
            .filter(|(_, k)| k == "childCollectionId")
            .map(|(i, _)| i.clone())
            .collect();
        if let Some((target, kind)) = typed.first()
            && kind == "linkedCollectionId"
        {
            let picks = typed
                .iter()
                .skip(1)
                .filter(|(_, k)| k == "featured")
                .map(|(i, _)| i.clone())
                .collect();
            featured.push((target.clone(), id.clone(), picks));
        }
        let items: Vec<String> = c
            .get("itemsList")
            .and_then(|l| l.as_array())
            .into_iter()
            .flatten()
            .filter_map(|i| i.get("id")?.as_str().map(str::to_string))
            .collect();
        // A single item named as the collection links that category.
        let self_link = items.len() == 1 && items[0].eq_ignore_ascii_case(&id);
        let hidden = c.get("isHidden").and_then(|h| h.as_bool());
        match out.iter_mut().find(|o| o.id == id) {
            // Teams' merge keeps the burnt-in title (the doc sets order,
            // description, visibility and, for an empty entry, its items).
            Some(o) => {
                if let Some(h) = hidden {
                    o.hidden = o.hidden || h;
                }
                // The doc's feed placement and description win.
                if let Some(f) = c.get("isInFeed").and_then(|x| x.as_bool()) {
                    o.in_feed = f;
                }
                if let Some(f) = c.get("feedOrder").and_then(|x| x.as_i64()) {
                    o.feed_order = Some(f);
                }
                if let Some(d) = c
                    .get("description")
                    .and_then(|x| x.as_str())
                    .filter(|d| !d.is_empty())
                {
                    o.description = d.to_string();
                }
                if let Some(n) = c
                    .get("navSection")
                    .and_then(|x| x.as_str())
                    .filter(|n| !n.is_empty())
                {
                    o.nav_section = n.to_string();
                }
                if o.linked.is_empty() && o.items.is_empty() && !self_link {
                    o.items = items;
                }
            }
            None => out.push(Collection {
                title: s(c, "title"),
                linked: if self_link {
                    vec![id.clone()]
                } else {
                    Vec::new()
                },
                hidden: hidden.unwrap_or(false),
                in_feed: c.get("isInFeed").and_then(|x| x.as_bool()).unwrap_or(false),
                feed_order: c.get("feedOrder").and_then(|x| x.as_i64()),
                description: s(c, "description"),
                nav_section: s(c, "navSection"),
                nav_sub: s(c, "navSubSection"),
                nav_order: c.get("navSectionOrder").and_then(|x| x.as_i64()),
                items: if self_link || !children.is_empty() {
                    Vec::new()
                } else {
                    items
                },
                children,
                id,
                ..Default::default()
            }),
        }
    }
    for (target, by, picks) in featured {
        if let Some(o) = out.iter_mut().find(|o| o.id.eq_ignore_ascii_case(&target)) {
            o.featured = picks;
            o.featured_by = by;
        }
    }
    for c in &mut out {
        c.title = text(&c.title);
        c.description = text(&c.description);
    }
    out
}

async fn content(client: &TeamsClient) -> Result<serde_json::Value> {
    static CACHE: Mutex<Option<(serde_json::Value, std::time::Instant)>> = Mutex::new(None);
    if let Some((v, at)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        && at.elapsed() < std::time::Duration::from_secs(480 * 60)
        // (tests each serve their own store data: process-wide caches
        // would hand one test's to another)
        && cfg!(not(test))
    {
        return Ok(v.clone());
    }
    let doc = setting("storeAppsCollectionsDoc");
    let doc = doc.as_str().unwrap_or("storev2?v=2");
    let ts = (crate::clock::now_ms() / 7_200_000) as u64;
    let url = format!(
        "{CDN}/{}",
        content_path(doc, ecs::license(client).await.as_ref(), ts)
    );
    let v: serde_json::Value = client
        .http()
        .get(&url)
        .send()
        .await?
        .error_for_status()
        .context("Store content")?
        .json()
        .await?;
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((v.clone(), std::time::Instant::now()));
    Ok(v)
}

/// A ranked app as the Store API gives it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ranked {
    pub id: String,
    pub caps: Vec<String>,
    pub average: f64,
    pub count: u64,
}

pub fn ranked_from(v: &serde_json::Value) -> HashMap<String, Vec<Ranked>> {
    v.get("appCategoriesDictionary")
        .and_then(|d| d.as_object())
        .into_iter()
        .flatten()
        .map(|(cat, c)| {
            let apps = c
                .get("apps")
                .and_then(|a| a.as_array())
                .into_iter()
                .flatten()
                .filter_map(|a| {
                    Some(Ranked {
                        id: a.get("id")?.as_str()?.to_string(),
                        caps: a
                            .get("metaCapabilities")
                            .and_then(|m| m.as_array())
                            .into_iter()
                            .flatten()
                            .filter_map(|m| m.as_str().map(str::to_string))
                            .collect(),
                        average: a
                            .pointer("/rating/average")
                            .and_then(|x| x.as_f64())
                            .unwrap_or(0.0),
                        count: a
                            .pointer("/rating/count")
                            .and_then(|x| x.as_u64())
                            .unwrap_or(0),
                    })
                })
                .collect();
            (cat.to_lowercase(), apps)
        })
        .collect()
}

/// The Store API's ranked lists for these categories (Teams' store data
/// request, RankedByLocale), by lowercase category.
pub async fn ranked(
    client: &TeamsClient,
    categories: &[String],
) -> Result<HashMap<String, Vec<Ranked>>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let body = serde_json::json!({
        "appCategories": categories,
        "defaultAppsSortType": "RankedByLocale",
        "appsStoreOptions": {
            "includeIndustries": true,
            "includeSuggestedApps": false,
            "includeSubscriptionApps": flag("enableSubscriptionAppsCategory"),
            "includeTotalAppsCount": true,
            "includeFrequentCollaboratorsApps": flag("enableFrequentCollaborators"),
            "includePluginsForCopilot": flag("enableCopilotExtensions") || flag("includeOpenAIPlugins"),
            "includePreinstalledApps": flag("enablePreinstalledApps"),
            "includeAgentBlueprints": flag("enableStoreAgentBlueprints"),
        },
    });
    let v: serde_json::Value = client
        .http()
        .post(format!("{base}/beta/users/apps/store"))
        .bearer_auth(token)
        .header("x-client-ui-language", "en-us")
        .header("x-ms-client-caller", "StoreAppsStoreDataSync")
        .header(
            "x-ringoverride",
            ecs::segment("TeamsRing").unwrap_or_default(),
        )
        .json(&body)
        .send()
        .await?
        .error_for_status()
        .context("Store data")?
        .json()
        .await?;
    Ok(ranked_from(&v))
}

/// Teams' collection item ranking (`POST {suggestions}/api/v2/apps/rank`).
pub async fn items_rank(
    client: &TeamsClient,
    collections: &HashMap<String, Vec<String>>,
) -> HashMap<String, Vec<String>> {
    if !flag("enableStoreAppsContentCollectionsItemsRank") || collections.is_empty() {
        return HashMap::new();
    }
    let r = async {
        let url = format!(
            "{}/api/v2/apps/rank",
            app_details::suggestions_base(client)?
        );
        let token = app_details::suggestions_token().await?;
        let v: serde_json::Value = client
            .http()
            .post(url)
            .bearer_auth(token)
            .header("clientInfo", app_details::client_info())
            .header("X-Client-UI-Language", "en-us")
            .json(&serde_json::json!({ "collections": collections }))
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        anyhow::Ok(
            v.get("collections")
                .and_then(|c| c.as_object())
                .into_iter()
                .flatten()
                .map(|(k, l)| {
                    (
                        k.clone(),
                        l.as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|i| i.as_str().map(str::to_string))
                            .collect(),
                    )
                })
                .collect(),
        )
    }
    .await;
    r.unwrap_or_default()
}

/// What Teams asks the rank service about: every doc collection's item
/// ids (its worker's `entityId -> itemsIdList` map).
pub fn rank_input(content: &serde_json::Value) -> HashMap<String, Vec<String>> {
    content
        .get("collectionsList")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|c| {
            let id = c.get("id")?.as_str()?.to_string();
            let items: Vec<String> = c
                .get("itemsList")
                .and_then(|l| l.as_array())
                .into_iter()
                .flatten()
                .filter_map(|i| i.get("id")?.as_str().map(str::to_string))
                .collect();
            Some((id, items))
        })
        .collect()
}

/// Teams' sort of a collection's items by the rank list: ranked items
/// first in rank order, the rest after in their own order.
pub fn sort_by_rank(items: &[String], rank: &[String]) -> Vec<String> {
    let pos: HashMap<&str, usize> = rank
        .iter()
        .enumerate()
        .map(|(i, r)| (r.as_str(), i))
        .collect();
    let mut v: Vec<(usize, usize, String)> = items
        .iter()
        .enumerate()
        .map(|(i, x)| {
            (
                pos.get(x.as_str()).copied().unwrap_or(rank.len()),
                i,
                x.clone(),
            )
        })
        .collect();
    v.sort();
    v.into_iter().map(|(_, _, x)| x).collect()
}

/// An app as the Store draws it.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StoreApp {
    pub id: String,
    /// The app's privacy statement and terms of use (its definition's
    /// `privacyUrl`, `termsOfUseUrl`; https only): the app picker's
    /// "Privacy | Terms of use | Permissions" line links them.
    pub privacy_url: String,
    pub terms_url: String,
    /// It has a meeting side panel tab here (`meeting_side_panel`): the
    /// in-meeting Apps pane shows only these in its top grid.
    pub meeting: bool,
    pub name: String,
    pub developer: String,
    pub short: String,
    pub icon: String,
    pub average: f64,
    pub count: u64,
    /// As Teams writes them: "4.1" and "73.5K".
    pub average_text: String,
    pub count_text: String,
    /// Teams' agent mark (sparkle) after the name.
    pub agent: bool,
    /// You have it (Teams' check on the icon).
    pub installed: bool,
    /// Its configurable tab's configuration page (what Teams' Add a tab
    /// dialog embeds), placeholders as written; empty when it has none.
    pub config_url: String,
    /// Its meeting side panel in a meeting chat (groupchat scope) and in a
    /// channel meeting (team scope): what the call's Apps pane sets up or
    /// opens there ([`MeetingPanel`]).
    pub chat_panel: MeetingPanel,
    pub team_panel: MeetingPanel,
    /// What the See all filter matches it on (Teams' item features, worker
    /// `KDr`): Available / Blocked, Free / Paid, Certified /
    /// PublisherAttested, SharedChannelTypeSupported /
    /// PrivateChannelTypeSupported, Bot, Connector, CopilotPlugin, Meeting,
    /// MessageExtension, Personal, Tab.
    pub features: Vec<&'static str>,
}

/// An app's filter features from its definition and its Store
/// capabilities, as Teams' worker computes them (KDr and its helpers).
pub fn app_features(def: &serde_json::Value, caps: &[String]) -> Vec<&'static str> {
    let list = |k: &str| {
        def.get(k)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let mut f: Vec<&'static str> = Vec::new();
    let mut add = |x: &'static str| {
        if !f.contains(&x) {
            f.push(x)
        }
    };
    let statics = list("staticTabs");
    let scoped = |t: &serde_json::Value, s: &str| {
        t.get("scopes").and_then(|v| v.as_array()).is_some_and(|l| {
            l.iter()
                .any(|x| x.as_str().is_some_and(|x| x.eq_ignore_ascii_case(s)))
        })
    };
    if !statics.is_empty() && statics.iter().all(|t| scoped(t, "personal")) {
        add("Personal");
    }
    if !list("connectors").is_empty() {
        add("Connector");
    }
    let channel_types: Vec<String> = list("supportedChannelTypes")
        .iter()
        .filter_map(|v| v.as_str().map(str::to_lowercase))
        .collect();
    if channel_types.iter().any(|c| c == "sharedchannels") {
        add("SharedChannelTypeSupported");
    }
    if channel_types.iter().any(|c| c == "privatechannels") {
        add("PrivateChannelTypeSupported");
    }
    if def
        .get("isBlocked")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        add("Blocked");
    } else {
        add("Available");
    }
    if !list("bots").is_empty() {
        add("Bot");
    }
    if !list("inputExtensions").is_empty() || !list("extensions").is_empty() {
        add("MessageExtension");
    }
    let gallery = list("galleryTabs");
    if !gallery.is_empty() {
        add("Tab");
        // Meeting: a tab for a meeting's side panel or stage in a group chat.
        let meeting = gallery.iter().any(|t| {
            scoped(t, "groupchat")
                && t.get("context")
                    .and_then(|v| v.as_array())
                    .is_some_and(|c| {
                        c.iter().any(|x| {
                            x.as_str().is_some_and(|x| {
                                x.eq_ignore_ascii_case("meetingSidePanel")
                                    || x.eq_ignore_ascii_case("meetingStage")
                            })
                        })
                    })
        });
        if meeting {
            add("Meeting");
        }
    }
    add(
        if def
            .pointer("/subscriptionOffer/offerId")
            .and_then(|v| v.as_str())
            .is_some_and(|o| !o.is_empty())
        {
            "Paid"
        } else {
            "Free"
        },
    );
    match def
        .pointer("/securityComplianceInfo/status")
        .and_then(|v| v.as_str())
        .map(str::to_lowercase)
        .as_deref()
    {
        Some("m365certified") => add("Certified"),
        Some("attested") => add("PublisherAttested"),
        _ => {}
    }
    if is_agent(caps)
        || def
            .get("metaCapabilities")
            .and_then(|m| m.as_object())
            .is_some_and(|m| {
                m.contains_key("copilotPlugins") || m.contains_key("copilotExtensions")
            })
    {
        add("CopilotPlugin");
    }
    f
}

/// One of the in-context Store's collections.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct IcCollection {
    pub id: String,
    pub title: String,
    pub apps: Vec<StoreApp>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct InContext {
    /// Bots already in the conversation (the top grid).
    pub installed: Vec<StoreApp>,
    pub collections: Vec<IcCollection>,
}

/// Whether an app's bot works in this scope ("groupchat" or "team").
pub fn bot_supports(def: &serde_json::Value, scope: &str) -> bool {
    def.get("bots")
        .and_then(|b| b.as_array())
        .into_iter()
        .flatten()
        .any(|b| {
            b.get("scopes")
                .and_then(|s| s.as_array())
                .into_iter()
                .flatten()
                .any(|s| s.as_str().is_some_and(|s| s.eq_ignore_ascii_case(scope)))
        })
}

const COPILOT_CAPS: [&str; 3] = ["CopilotPlugins", "CopilotExtensions", "PowerPlatform"];

fn is_agent(caps: &[String]) -> bool {
    caps.iter()
        .any(|c| COPILOT_CAPS.iter().any(|k| k.eq_ignore_ascii_case(c)))
}

pub(crate) fn store_app(def: &serde_json::Value, r: Option<&Ranked>) -> StoreApp {
    let s = |k: &str| {
        def.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    StoreApp {
        id: s("id"),
        privacy_url: super::tabs::https_only(&s("privacyUrl")),
        terms_url: super::tabs::https_only(&s("termsOfUseUrl")),
        meeting: false,
        name: s("name"),
        developer: s("developerName"),
        short: s("shortDescription"),
        icon: super::tabs::https_only(&s("largeImageUrl")),
        average: r.map(|r| r.average).unwrap_or(0.0),
        count: r.map(|r| r.count).unwrap_or(0),
        // The Store's cards keep one decimal ("3.0").
        average_text: format!("{:.1}", r.map(|r| r.average).unwrap_or(0.0)),
        count_text: app_details::compact(r.map(|r| r.count).unwrap_or(0)),
        agent: r.is_some_and(|r| is_agent(&r.caps)),
        installed: false,
        config_url: ["configurableTabs", "galleryTabs"]
            .iter()
            .find_map(|k| {
                def.get(*k)?
                    .as_array()?
                    .iter()
                    .find_map(|t| t.get("configurationUrl")?.as_str())
                    .map(str::to_string)
            })
            .unwrap_or_default(),
        chat_panel: meeting_panel(def, "groupchat"),
        team_panel: meeting_panel(def, "team"),
        features: app_features(def, r.map(|r| r.caps.as_slice()).unwrap_or_default()),
    }
}

/// An app's meeting side panel in one install scope: the configuration page
/// of its configurable tab for the side panel (what's set up first), else
/// its static side panel tab (opened as it is), each in that scope.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MeetingPanel {
    /// The configurable side panel tab's configurationUrl, as written.
    pub config_url: String,
    /// The static side panel tab's contentUrl (https, as written) and
    /// entityId.
    pub url: String,
    pub entity: String,
}

/// An app's meeting side panel in `scope` ("groupchat" or "team"): a
/// gallery (configurable) tab in that scope whose context includes
/// meetingSidePanel or whose meetingSurfaces include sidePanel, else a
/// static tab in that scope whose context includes meetingSidePanel (the
/// tabs `meeting_side_panel` admits the app for).
pub fn meeting_panel(def: &serde_json::Value, scope: &str) -> MeetingPanel {
    let has = |t: &serde_json::Value, k: &str, v: &str| {
        t.get(k)
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .any(|c| c.as_str().is_some_and(|c| c.eq_ignore_ascii_case(v)))
    };
    let s = |t: &serde_json::Value, k: &str| {
        t.get(k)
            .and_then(|x| x.as_str())
            .unwrap_or_default()
            .to_string()
    };
    let tabs = |k: &str| {
        def.get(k)
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let config_url = ["configurableTabs", "galleryTabs"]
        .iter()
        .flat_map(|k| tabs(k))
        .find(|t| {
            has(t, "scopes", scope)
                && (has(t, "context", "meetingSidePanel") || has(t, "meetingSurfaces", "sidePanel"))
        })
        .map(|t| s(&t, "configurationUrl"))
        .unwrap_or_default();
    let (url, entity) = tabs("staticTabs")
        .iter()
        .find(|t| has(t, "scopes", scope) && has(t, "context", "meetingSidePanel"))
        .map(|t| {
            (
                super::tabs::https_template(&s(t, "contentUrl")),
                s(t, "entityId"),
            )
        })
        .filter(|(url, _)| !url.is_empty())
        .unwrap_or_default();
    MeetingPanel {
        config_url,
        url,
        entity,
    }
}

/// The ids in a collection, before filtering: a linked category's ranked
/// list (Agents is the ranked catalog's copilot apps), or its own items.
pub fn collection_ids(
    c: &Collection,
    ranked: &HashMap<String, Vec<Ranked>>,
    rank: &HashMap<String, Vec<String>>,
) -> Vec<String> {
    if let Some(cat) = c.linked.first() {
        // A category's featured apps lead (ranked by their collection).
        let lead = match rank.get(&c.featured_by) {
            Some(r) => sort_by_rank(&c.featured, r),
            None => c.featured.clone(),
        };
        let cat = cat.to_lowercase();
        if cat.starts_with("cp_copilot") || cat == "copilotplugins" {
            return lead
                .into_iter()
                .chain(
                    ranked
                        .get("popularapps")
                        .into_iter()
                        .flatten()
                        .filter(|r| is_agent(&r.caps))
                        .map(|r| r.id.clone()),
                )
                .collect();
        }
        return lead
            .into_iter()
            .chain(ranked.get(&cat).into_iter().flatten().map(|r| r.id.clone()))
            .collect();
    }
    match rank.get(&c.id) {
        Some(r) => sort_by_rank(&c.items, r),
        None => c.items.clone(),
    }
}

/// What an in-context Store offers: Teams' `appCapability` with the
/// conversation's install scope (and, for tabs, the tab context Teams
/// matches an app's tab `context` against).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcKind {
    /// "Add agent to the chat": bots for group chats.
    BotGroupChat,
    /// "Add agent to the channel": bots for teams.
    BotTeam,
    /// Add a tab in a chat (`privateChatTab`).
    TabChat,
    /// Add a tab in a meeting's chat (`meetingChatTab`).
    TabMeeting,
    /// Add a tab in a channel (`channelTab`).
    TabChannel,
    /// Add a tab on a channel meeting's page (Teams' ChannelMeetingSchedulingForm
    /// entry: team scope, its `storeItemFeatures` the team-scope tabs with
    /// no context or a meeting's, and the meeting apps first).
    TabChannelMeeting,
    /// The in-meeting Apps pane (Teams' meetingAddTabPanelConfig): the
    /// meeting chat's apps with a meeting side panel tab (`Se`/`ze` give
    /// the call the MeetingSidePanel context), every section.
    TabMeetingPanel,
    /// The same in a channel meeting (team scope, on its post).
    TabChannelMeetingPanel,
}

impl IcKind {
    /// The `inContextStoreCollectionIdsOverwrite` keys Teams tries, in order
    /// (`{capability}{scope}`, then the capability alone).
    fn overwrite_keys(self) -> [&'static str; 2] {
        match self {
            IcKind::BotGroupChat => ["botgroupchat", "bot"],
            IcKind::BotTeam => ["botteam", "bot"],
            IcKind::TabChat | IcKind::TabMeeting | IcKind::TabMeetingPanel => {
                ["tabgroupchat", "tab"]
            }
            IcKind::TabChannel | IcKind::TabChannelMeeting | IcKind::TabChannelMeetingPanel => {
                ["tabteam", "tab"]
            }
        }
    }
    /// The install scope ("groupchat" or "team").
    pub fn scope(self) -> &'static str {
        match self {
            IcKind::BotTeam
            | IcKind::TabChannel
            | IcKind::TabChannelMeeting
            | IcKind::TabChannelMeetingPanel => "team",
            _ => "groupchat",
        }
    }
    pub fn is_tab(self) -> bool {
        matches!(
            self,
            IcKind::TabChat
                | IcKind::TabMeeting
                | IcKind::TabChannel
                | IcKind::TabChannelMeeting
                | IcKind::TabMeetingPanel
                | IcKind::TabChannelMeetingPanel
        )
    }
    /// The tab context an app's tab must list (when it lists any).
    pub fn tab_context(self) -> &'static str {
        match self {
            IcKind::TabChannel => "channeltab",
            IcKind::TabMeeting | IcKind::TabChannelMeeting => "meetingchattab",
            IcKind::TabMeetingPanel | IcKind::TabChannelMeetingPanel => "meetingsidepanel",
            _ => "privatechattab",
        }
    }
    /// Whether an app definition offers this capability here: a bot in the
    /// scope, or a tab (configurable or static) in the scope and context
    /// (Teams' `V`/`ie` filter, module 143369).
    pub fn supports(self, def: &serde_json::Value) -> bool {
        if matches!(
            self,
            IcKind::TabMeetingPanel | IcKind::TabChannelMeetingPanel
        ) {
            return meeting_side_panel(def, self.scope());
        }
        // (Teams' storeItemFeatures for the meeting form name the chat,
        // details, side panel and stage contexts, but its filter maps only
        // the chat and details ones to a tab context (module 143369 `me`
        // and `R`), so a tab only for the side panel or the stage isn't
        // offered: its picker on "Design review" left Loop out, whose team
        // tab is for ChannelTab and MeetingStage.)
        if self == IcKind::TabChannelMeeting {
            return MEETING_TAB_CONTEXTS[..2]
                .iter()
                .any(|c| tab_supports(def, self.scope(), c));
        }
        if self.is_tab() {
            tab_supports(def, self.scope(), self.tab_context())
        } else {
            bot_supports(def, self.scope())
        }
    }
}

/// A meeting's tab contexts (Teams' module 266405: MeetingChatTab,
/// MeetingDetailsTab, MeetingSidePanel, MeetingStage).
pub const MEETING_TAB_CONTEXTS: [&str; 4] = [
    "meetingchattab",
    "meetingdetailstab",
    "meetingsidepanel",
    "meetingstage",
];

/// Whether an app is one Teams puts first on a meeting's Add a tab picker
/// (module 266405 `Uu`, "meeting optimized"): a gallery (configurable) tab
/// in `scope` with a meeting context or the side panel among its
/// `meetingSurfaces`, or a static tab in `scope` with a meeting context
/// that includes meetingChatTab.
pub fn meeting_optimized(def: &serde_json::Value, scope: &str) -> bool {
    let list = |t: &serde_json::Value, k: &str| -> Vec<String> {
        t.get(k)
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_str().map(str::to_lowercase))
            .collect()
    };
    let in_scope = |t: &serde_json::Value| {
        list(t, "scopes")
            .iter()
            .any(|s| s.eq_ignore_ascii_case(scope))
    };
    let meeting = |t: &serde_json::Value| {
        list(t, "context")
            .iter()
            .any(|c| MEETING_TAB_CONTEXTS.contains(&c.as_str()))
    };
    let tabs = |k: &str| {
        def.get(k)
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let gallery = ["galleryTabs", "configurableTabs"]
        .iter()
        .flat_map(|k| tabs(k))
        .any(|t| {
            in_scope(&t)
                && (meeting(&t) || list(&t, "meetingSurfaces").iter().any(|s| s == "sidepanel"))
        });
    gallery
        || tabs("staticTabs").iter().any(|t| {
            in_scope(t) && meeting(t) && list(t, "context").iter().any(|c| c == "meetingchattab")
        })
}

/// Whether an app shows in an in-meeting app picker (Teams' worker, Teams
/// 26334: `ze` picks the tab context "MeetingSidePanel" whenever the picker
/// has a call, and `Se` then finds the app's tab): a gallery
/// (configurable) tab in `scope` whose context includes meetingSidePanel or
/// whose `meetingSurfaces` include sidePanel, or a static tab in `scope`
/// whose context includes meetingSidePanel. A tab without contexts doesn't
/// count here (it does everywhere else).
pub fn meeting_side_panel(def: &serde_json::Value, scope: &str) -> bool {
    let list = |t: &serde_json::Value, k: &str| -> Vec<String> {
        t.get(k)
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_str().map(str::to_lowercase))
            .collect()
    };
    let in_scope = |t: &serde_json::Value| {
        list(t, "scopes")
            .iter()
            .any(|s| s.eq_ignore_ascii_case(scope))
    };
    let side_panel =
        |t: &serde_json::Value| list(t, "context").iter().any(|c| c == "meetingsidepanel");
    let tabs = |k: &str| {
        def.get(k)
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default()
    };
    ["galleryTabs", "configurableTabs"]
        .iter()
        .flat_map(|k| tabs(k))
        .any(|t| {
            in_scope(&t)
                && (side_panel(&t) || list(&t, "meetingSurfaces").iter().any(|s| s == "sidepanel"))
        })
        || tabs("staticTabs")
            .iter()
            .any(|t| in_scope(t) && side_panel(t))
}

/// Whether an app has a tab for this scope and context: a configurable
/// (gallery) tab or a static tab whose scopes include the scope and whose
/// context, when it has one, includes the context (Teams' `ie`).
pub fn tab_supports(def: &serde_json::Value, scope: &str, context: &str) -> bool {
    let fits = |t: &serde_json::Value| {
        let in_scope = t
            .get("scopes")
            .and_then(|s| s.as_array())
            .into_iter()
            .flatten()
            .any(|s| s.as_str().is_some_and(|s| s.eq_ignore_ascii_case(scope)));
        let ctx: Vec<&str> = t
            .get("context")
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_str())
            .collect();
        in_scope && (ctx.is_empty() || ctx.iter().any(|c| c.eq_ignore_ascii_case(context)))
    };
    ["galleryTabs", "configurableTabs", "staticTabs"]
        .iter()
        .any(|k| {
            def.get(*k)
                .and_then(|l| l.as_array())
                .is_some_and(|l| l.iter().any(fits))
        })
}

/// Teams' "Add agent to the chat/channel" Store: `team` for a channel.
/// `apps` are the conversation's apps and states: its installed bots make
/// the top grid, and none of its apps is offered again.
pub async fn in_context(
    client: &TeamsClient,
    team: bool,
    apps: &[(String, String)],
) -> Result<InContext> {
    let kind = if team {
        IcKind::BotTeam
    } else {
        IcKind::BotGroupChat
    };
    // Apps already added (the grid's) aren't offered again.
    let excluded: HashSet<String> = apps
        .iter()
        .filter(|(_, state)| state == "Installed")
        .map(|(i, _)| i.to_lowercase())
        .collect();
    let (collections, defs, by_id) = ic_collections(client, kind, &excluded).await?;
    // The grid: bots added to this conversation ("Installed"; Teams'
    // pre-consented and permanent apps don't show).
    let mut installed: Vec<StoreApp> = apps
        .iter()
        .filter(|(_, state)| state == "Installed")
        .filter_map(|(id, _)| {
            let d = defs.get(&id.to_lowercase())?;
            kind.supports(d)
                .then(|| store_app(d, by_id.get(&id.to_lowercase())))
        })
        .collect();
    // By name, as Teams lists them (Forms, Power BI, Updates).
    installed.sort_by_key(|a| a.name.to_lowercase());
    Ok(InContext {
        installed,
        collections,
    })
}

/// The in-context Store's collections for `kind` (Teams'
/// `inContextStoreCollectionIdsOverwrite`, each collection's apps that
/// offer the capability here, without `excluded`, and only collections
/// with enough apps), with the catalog by lowercase id and the ranked
/// apps (ratings, agent marks) by lowercase id.
pub async fn ic_collections(
    client: &TeamsClient,
    kind: IcKind,
    excluded: &HashSet<String>,
) -> Result<(
    Vec<IcCollection>,
    HashMap<String, serde_json::Value>,
    HashMap<String, Ranked>,
)> {
    // Teams looks up `{capability}{scope}` ("botteam", "tabgroupchat"),
    // then the capability alone ("bot", "tab"), ignoring case.
    let overwrite = setting("inContextStoreCollectionIdsOverwrite");
    let lists: HashMap<String, &serde_json::Value> = overwrite
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(_, v)| v.as_array().is_some_and(|a| !a.is_empty()))
        .map(|(k, v)| (k.to_lowercase(), v))
        .collect();
    let [first, second] = kind.overwrite_keys();
    let ids: Vec<String> = lists
        .get(first)
        .or_else(|| lists.get(second))
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str()?.strip_prefix("app:co:").map(str::to_string))
        .collect();
    let doc = content(client).await?;
    let all = collections_from(&doc);
    let chosen: Vec<Collection> = ids
        .iter()
        .filter_map(|id| all.iter().find(|c| &c.id == id).cloned())
        .collect();
    let mut cats: Vec<String> = vec!["popularApps".into()];
    for c in &chosen {
        if let Some(l) = c.linked.first()
            && !l.to_lowercase().starts_with("cp_")
            && !cats.iter().any(|x| x.eq_ignore_ascii_case(l))
        {
            cats.push(l.clone());
        }
    }
    let ranked = ranked(client, &cats).await?;
    let rank = items_rank(client, &rank_input(&doc)).await;
    let catalog = app_details::catalog(client).await?;
    let defs: HashMap<String, serde_json::Value> = catalog
        .iter()
        .filter_map(|d| Some((d.get("id")?.as_str()?.to_lowercase(), d.clone())))
        .collect();
    let by_id: HashMap<String, Ranked> = ranked
        .values()
        .flatten()
        .map(|r| (r.id.to_lowercase(), r.clone()))
        .collect();
    let mut excluded = excluded.clone();
    for h in setting("inContextStoreHiddenApps")
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str())
    {
        excluded.insert(h.to_lowercase());
    }
    let min_apps = defaults()
        .get("inContextStoreMinAppsCategory")
        .and_then(|v| v.as_u64())
        .unwrap_or(6) as usize;
    let min_agents = setting("inContextStoreMinAgentsCategory")
        .as_u64()
        .unwrap_or(1) as usize;
    let mut collections = Vec::new();
    for c in &chosen {
        let mut seen = HashSet::new();
        let apps: Vec<StoreApp> = collection_ids(c, &ranked, &rank)
            .into_iter()
            .filter(|id| seen.insert(id.to_lowercase()) && !excluded.contains(&id.to_lowercase()))
            .filter_map(|id| {
                let d = defs.get(&id.to_lowercase())?;
                kind.supports(d)
                    .then(|| store_app(d, by_id.get(&id.to_lowercase())))
            })
            .collect();
        let min = if c.id == "copilotplugins" {
            min_agents
        } else {
            min_apps
        };
        if apps.len() >= min {
            collections.push(IcCollection {
                id: c.id.clone(),
                title: c.title.clone(),
                apps,
            });
        }
    }
    Ok((collections, defs, by_id))
}

/// One collection on the Store's home feed.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct FeedCollection {
    pub id: String,
    pub title: String,
    pub description: String,
    pub apps: Vec<StoreApp>,
    pub no_ratings: bool,
}

/// Teams' feed order: collections with a feedOrder first, by it; the rest
/// after, as listed.
pub fn feed(collections: &[Collection]) -> Vec<Collection> {
    let mut v: Vec<(usize, Collection)> = collections
        .iter()
        .filter(|c| c.in_feed)
        .cloned()
        .enumerate()
        .collect();
    v.sort_by_key(|(i, c)| (c.feed_order.is_none(), c.feed_order.unwrap_or(0), *i));
    v.into_iter().map(|(_, c)| c).collect()
}

/// An entry of the Store's Featured or Categories menu.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct NavItem {
    pub id: String,
    pub title: String,
    /// The Fluent icon (Teams' storeGroupCollectionIconMap), as OST's
    /// kebab name ("star-emphasis").
    pub icon: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StoreHome {
    pub feed: Vec<FeedCollection>,
    /// Featured: groups (divided in the menu) of entries.
    pub featured: Vec<Vec<NavItem>>,
    pub categories: Vec<NavItem>,
}

/// "StarEmphasis" -> "star-emphasis".
fn kebab(name: &str) -> String {
    let mut out = String::new();
    for (i, ch) in name.chars().enumerate() {
        if ch.is_ascii_uppercase() && i > 0 {
            out.push('-');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

/// A collection's menu icon: Teams' icon map by "app:co:{id}", else by
/// title key.
fn nav_icon(c: &Collection, title_key: &str) -> String {
    let map = setting("storeGroupCollectionIconMap");
    let list = map.as_array().cloned().unwrap_or_default();
    let key = format!("app:co:{}", c.id);
    list.iter()
        .find(|e| e.get("collectionId").and_then(|x| x.as_str()) == Some(key.as_str()))
        .or_else(|| {
            list.iter().find(|e| {
                !title_key.is_empty() && e.get("title").and_then(|x| x.as_str()) == Some(title_key)
            })
        })
        .and_then(|e| e.get("icon")?.as_str().map(kebab))
        .unwrap_or_default()
}

/// The Store's header menus from the collections (Teams'
/// getCollectionIdsForNavSection): Featured grouped by sub-section in
/// navSectionOrder; Categories alphabetically.
pub fn nav(
    collections: &[Collection],
    raw_titles: &HashMap<String, String>,
) -> (Vec<Vec<NavItem>>, Vec<NavItem>) {
    let item = |c: &Collection| NavItem {
        id: c.id.clone(),
        title: c.title.clone(),
        icon: nav_icon(
            c,
            raw_titles
                .get(&c.id)
                .map(String::as_str)
                .unwrap_or_default(),
        ),
    };
    let mut seen = HashSet::new();
    let mut featured: Vec<&Collection> = collections
        .iter()
        .filter(|c| c.nav_section == "featured" && seen.insert(c.id.clone()))
        .collect();
    featured.sort_by_key(|c| c.nav_order.unwrap_or(i64::MAX));
    let mut groups: Vec<(String, Vec<NavItem>)> = Vec::new();
    for c in featured {
        match groups.iter_mut().find(|(g, _)| *g == c.nav_sub) {
            Some((_, v)) => v.push(item(c)),
            None => groups.push((c.nav_sub.clone(), vec![item(c)])),
        }
    }
    let mut categories: Vec<NavItem> = collections
        .iter()
        .filter(|c| c.nav_section == "category")
        .map(item)
        .collect();
    categories.sort_by_key(|n| n.title.to_lowercase());
    (groups.into_iter().map(|(_, v)| v).collect(), categories)
}

/// Everything needed to resolve collections into apps.
struct Resolver {
    collections: Vec<Collection>,
    ranked: HashMap<String, Vec<Ranked>>,
    rank: HashMap<String, Vec<String>>,
    catalog: std::sync::Arc<Vec<serde_json::Value>>,
    raw_titles: HashMap<String, String>,
    /// Your apps' states, by lowercase id.
    mine: HashMap<String, String>,
}

impl Resolver {
    async fn new(client: &TeamsClient, wanted: impl Fn(&Collection) -> bool) -> Result<Self> {
        let doc = content(client).await?;
        let collections = collections_from(&doc);
        let mut cats: Vec<String> = vec!["popularApps".into()];
        for c in collections.iter().filter(|c| wanted(c)) {
            if let Some(l) = c.linked.first()
                && !l.to_lowercase().starts_with("cp_")
                && !cats.iter().any(|x| x.eq_ignore_ascii_case(l))
            {
                cats.push(l.clone());
            }
        }
        let ranked = ranked(client, &cats).await?;
        let rank = items_rank(client, &rank_input(&doc)).await;
        let catalog = app_details::catalog(client).await?;
        // The title keys before translation (the icon map matches them).
        let raw_titles = defaults()
            .pointer("/collections")
            .and_then(|c| c.as_array())
            .into_iter()
            .flatten()
            .chain(
                doc.get("collectionsList")
                    .and_then(|l| l.as_array())
                    .into_iter()
                    .flatten(),
            )
            .filter_map(|c| {
                let id = c.get("collectionId").or(c.get("id"))?.as_str()?.to_string();
                Some((id, c.get("title")?.as_str()?.to_string()))
            })
            .collect();
        let mine = app_details::entitlements(client).await.unwrap_or_default();
        Ok(Self {
            collections,
            ranked,
            rank,
            catalog,
            raw_titles,
            mine,
        })
    }

    fn apps(&self, c: &Collection) -> Vec<StoreApp> {
        let defs: HashMap<String, &serde_json::Value> = self
            .catalog
            .iter()
            .filter_map(|d| Some((d.get("id")?.as_str()?.to_lowercase(), d)))
            .collect();
        let by_id: HashMap<String, &Ranked> = self
            .ranked
            .values()
            .flatten()
            .map(|r| (r.id.to_lowercase(), r))
            .collect();
        let mut seen = HashSet::new();
        collection_ids(c, &self.ranked, &self.rank)
            .into_iter()
            .filter(|id| seen.insert(id.to_lowercase()))
            .filter_map(|id| {
                let mut a = store_app(
                    defs.get(&id.to_lowercase())?,
                    by_id.get(&id.to_lowercase()).copied(),
                );
                a.installed = self
                    .mine
                    .get(&id.to_lowercase())
                    .is_some_and(|s| s.starts_with("Installed"));
                Some(a)
            })
            .collect()
    }

    fn feed_collection(&self, c: &Collection, top: Option<usize>) -> FeedCollection {
        let mut apps = self.apps(c);
        if let Some(n) = top {
            apps.truncate(n);
        }
        FeedCollection {
            id: c.id.clone(),
            title: c.title.clone(),
            description: c.description.clone(),
            apps,
            no_ratings: c.no_ratings,
        }
    }
}

/// The Store's home: its feed collections (up to nine apps each, as Teams
/// shows them) and the header menus.
pub async fn store_home(client: &TeamsClient) -> Result<StoreHome> {
    let r = Resolver::new(client, |c| c.in_feed).await?;
    let feed_cols = feed(&r.collections);
    let feed = feed_cols
        .iter()
        .map(|c| r.feed_collection(c, Some(9)))
        .filter(|f| !f.apps.is_empty())
        .collect();
    let (featured, categories) = nav(&r.collections, &r.raw_titles);
    Ok(StoreHome {
        feed,
        featured,
        categories,
    })
}

/// A Store page: a collection with all its apps, or a category group with
/// its collections (nine apps each).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StorePage {
    pub id: String,
    pub title: String,
    pub description: String,
    pub apps: Vec<StoreApp>,
    pub sections: Vec<FeedCollection>,
    pub no_ratings: bool,
}

pub async fn store_page(client: &TeamsClient, id: &str) -> Result<StorePage> {
    let r = Resolver::new(client, |_| true).await?;
    let c = r
        .collections
        .iter()
        .find(|c| c.id == id)
        .cloned()
        .context("No such collection")?;
    if c.children.is_empty() {
        let f = r.feed_collection(&c, None);
        return Ok(StorePage {
            id: c.id,
            title: c.title,
            description: c.description,
            apps: f.apps,
            sections: Vec::new(),
            no_ratings: c.no_ratings,
        });
    }
    let sections = c
        .children
        .iter()
        .filter_map(|ch| r.collections.iter().find(|x| &x.id == ch))
        .map(|x| r.feed_collection(x, Some(9)))
        .filter(|f| !f.apps.is_empty())
        .collect();
    Ok(StorePage {
        id: c.id,
        title: c.title,
        description: c.description,
        apps: Vec::new(),
        sections,
        no_ratings: false,
    })
}

/// Search the Store (Teams' server search), every kind of app.
pub async fn search_store(client: &TeamsClient, query: &str) -> Result<Vec<StoreApp>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!("{base}/beta/users/apps/search"))
        .bearer_auth(token)
        .header("x-client-ui-language", "en-us")
        .header("x-ms-client-caller", "SearchStoreAppsJob")
        .json(&serde_json::json!({
            "searchQuery": query,
            "includeOpenAiPlugins": flag("includeOpenAIPlugins") || flag("enableCopilotExtensions"),
            "includeSharedApps": flag("enableCopilotExtensions"),
        }))
        .send()
        .await?
        .error_for_status()
        .context("Store search")?
        .json()
        .await?;
    let catalog = app_details::catalog(client).await?;
    let ranked = popular(client).await.unwrap_or_default();
    Ok(search_ids(&v)
        .into_iter()
        .filter_map(|id| {
            let d = catalog.iter().find(|d| {
                d.get("id")
                    .and_then(|i| i.as_str())
                    .is_some_and(|i| i.eq_ignore_ascii_case(&id))
            })?;
            Some(store_app(
                d,
                ranked.iter().find(|r| r.id.eq_ignore_ascii_case(&id)),
            ))
        })
        .collect())
}

/// The ranked catalog (all apps, by Teams' ranking), kept 30 minutes.
async fn popular(client: &TeamsClient) -> Result<std::sync::Arc<Vec<Ranked>>> {
    static CACHE: Mutex<Option<(std::sync::Arc<Vec<Ranked>>, std::time::Instant)>> =
        Mutex::new(None);
    if let Some((v, at)) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        && at.elapsed() < std::time::Duration::from_secs(30 * 60)
        // (tests each serve their own store data: process-wide caches
        // would hand one test's to another)
        && cfg!(not(test))
    {
        return Ok(v.clone());
    }
    let mut r = ranked(client, &["popularApps".to_string()]).await?;
    let v = std::sync::Arc::new(r.remove("popularapps").unwrap_or_default());
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some((v.clone(), std::time::Instant::now()));
    Ok(v)
}

/// App ids from a Store search reply, in its order.
pub fn search_ids(v: &serde_json::Value) -> Vec<String> {
    v.get("results")
        .and_then(|r| r.as_array())
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("appId").or(r.get("id"))?.as_str().map(str::to_string))
        .collect()
}

/// Search the Store for agents and bots for a conversation, as Teams'
/// server search (`POST {mt}/beta/users/apps/search`), keeping bots that
/// work in the conversation and aren't in it already.
pub async fn search_agents(
    client: &TeamsClient,
    query: &str,
    team: bool,
    apps: &[(String, String)],
) -> Result<Vec<StoreApp>> {
    let excluded: HashSet<String> = apps
        .iter()
        .filter(|(_, state)| state == "Installed")
        .map(|(i, _)| i.to_lowercase())
        .collect();
    let kind = if team {
        IcKind::BotTeam
    } else {
        IcKind::BotGroupChat
    };
    search_in_context(client, query, kind, &excluded).await
}

/// The in-context Store's search (Teams' Store search, then only the apps
/// that offer `kind`'s capability here, without `excluded`).
pub async fn search_in_context(
    client: &TeamsClient,
    query: &str,
    kind: IcKind,
    excluded: &HashSet<String>,
) -> Result<Vec<StoreApp>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!("{base}/beta/users/apps/search"))
        .bearer_auth(token)
        .header("x-client-ui-language", "en-us")
        .header("x-ms-client-caller", "SearchStoreAppsJob")
        .header(
            "x-ringoverride",
            ecs::segment("TeamsRing").unwrap_or_default(),
        )
        .json(&serde_json::json!({
            "searchQuery": query,
            "includeOpenAiPlugins": flag("includeOpenAIPlugins") || flag("enableCopilotExtensions"),
            "includeSharedApps": flag("enableCopilotExtensions"),
        }))
        .send()
        .await?
        .error_for_status()
        .context("Store search")?
        .json()
        .await?;
    let catalog = app_details::catalog(client).await?;
    let ranked = popular(client).await.unwrap_or_default();
    Ok(search_ids(&v)
        .into_iter()
        .filter(|id| !excluded.contains(&id.to_lowercase()))
        .filter_map(|id| {
            let d = catalog.iter().find(|d| {
                d.get("id")
                    .and_then(|i| i.as_str())
                    .is_some_and(|i| i.eq_ignore_ascii_case(&id))
            })?;
            kind.supports(d)
                .then(|| store_app(d, ranked.iter().find(|r| r.id.eq_ignore_ascii_case(&id))))
        })
        .collect())
}

/// What adding an app did.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Added {
    pub app: String,
    pub name: String,
    /// Its bot's id ("28:{id}" is its mention mri), if it has one.
    pub bot: String,
    /// The bot only sends notifications: Teams says "About this bot"
    /// instead of starting an @mention.
    pub notification_only: bool,
}

/// The app's bot: (id, notification only).
pub fn bot_of(def: &serde_json::Value) -> Option<(String, bool)> {
    let b = def.get("bots")?.as_array()?.first()?;
    Some((
        b.get("id")?.as_str()?.to_string(),
        b.get("isNotificationOnly")
            .and_then(|n| n.as_bool())
            .unwrap_or(false),
    ))
}

/// Where an app is added: a chat, or a channel (added to its team, with the
/// channel named as Teams does).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AddTarget<'a> {
    Chat(&'a str),
    /// A channel and its team's thread id (19:…@thread.tacv2).
    Channel {
        channel: &'a str,
        team_thread: &'a str,
    },
}

/// Add an app as Teams' Add does (captured on winpc, 2026-11-09): for you
/// (`POST {mt}/beta/users/apps/entitlements`, unless you have it), then,
/// for a chat, to it (`POST {mt}/beta/chats/{id}/apps/entitlements`), or for
/// a channel, to its team (`POST {mt}/beta/teams/{team thread}/apps/entitlements`
/// with `X-Ms-Appinstall-Channelid: {channel}`; the channel's own id there is
/// refused with 403, checked live 2026-11-15). Each body is the app's
/// definition.
pub async fn add_app(
    client: &TeamsClient,
    app_id: &str,
    conversation: Option<AddTarget<'_>>,
) -> Result<Added> {
    anyhow::ensure!(
        crate::policy::current().app_allowed(app_id, false),
        "This app is blocked by your organization"
    );
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let def = app_details::definition(client, app_id).await?;
    let mine = app_details::entitlements(client).await.unwrap_or_default();
    let have = mine
        .get(&app_id.to_lowercase())
        .is_some_and(|s| s.starts_with("Installed"));
    let post = |url: String, channel: Option<&str>| {
        let mut rq = client
            .http()
            .post(url)
            .bearer_auth(&token)
            .header("x-client-ui-language", "en-us");
        if let Some(c) = channel {
            // Teams names the channel it was added from.
            rq = rq.header("X-Ms-Appinstall-Channelid", c);
        }
        rq.json(&def).send()
    };
    if !have {
        post(format!("{base}/beta/users/apps/entitlements"), None)
            .await?
            .error_for_status()
            .context("Add the app")?;
    }
    if let Some(target) = conversation {
        let (url, channel) = match target {
            AddTarget::Chat(chat) => (
                format!(
                    "{base}/beta/chats/{}/apps/entitlements",
                    super::path_segment(chat)
                ),
                None,
            ),
            AddTarget::Channel {
                channel,
                team_thread,
            } => (
                format!(
                    "{base}/beta/teams/{}/apps/entitlements",
                    super::path_segment(team_thread)
                ),
                Some(channel),
            ),
        };
        post(url, channel)
            .await?
            .error_for_status()
            .context("Add the app to the conversation")?;
        // (Its state there changed: read afresh next time.)
        super::tab_add::forget_conversation_apps(match target {
            AddTarget::Chat(chat) => chat,
            AddTarget::Channel { channel, .. } => channel,
        });
    }
    let (bot, notification_only) = bot_of(&def).unwrap_or_default();
    Ok(Added {
        app: app_id.to_string(),
        name: def
            .get("name")
            .and_then(|n| n.as_str())
            .unwrap_or_default()
            .to_string(),
        bot,
        notification_only,
    })
}

/// Remove an app from a chat (Manage apps ▸ Remove:
/// `DELETE {mt}/beta/chats/{id}/apps/entitlements/{appId}`).
pub async fn remove_from_chat(client: &TeamsClient, thread_id: &str, app_id: &str) -> Result<()> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    client
        .http()
        .delete(format!(
            "{base}/beta/chats/{}/apps/entitlements/{}",
            super::path_segment(thread_id),
            super::path_segment(app_id)
        ))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Remove the app")?;
    super::tab_add::forget_conversation_apps(thread_id);
    Ok(())
}

/// A group chat's apps and their states (Teams' chat entitlements:
/// `GET {mt}/beta/chats/{threadId}/apps/chatentitlements`).
pub async fn chat_apps(client: &TeamsClient, thread_id: &str) -> Result<Vec<(String, String)>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .get(format!(
            "{base}/beta/chats/{}/apps/chatentitlements",
            super::path_segment(thread_id)
        ))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Chat apps")?
        .json()
        .await?;
    Ok(entitlements_from(&v))
}

/// A private or shared channel's own apps and their states (Teams' channel
/// entitlements, its worker's `getChannelAppEntitlements`: `GET
/// {mt}/beta/channels/{threadId}/apps/entitlements`; TASK-0640).
pub async fn private_channel_apps(
    client: &TeamsClient,
    thread_id: &str,
) -> Result<Vec<(String, String)>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .get(format!(
            "{base}/beta/channels/{}/apps/entitlements",
            super::path_segment(thread_id)
        ))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Channel apps")?
        .json()
        .await?;
    let ents = entitlements_from(&v);
    // A private or shared channel shows only the apps it allows (Teams'
    // `getChannelAppStatuses`: `GET {mt}/beta/channels/{id}/apps/statuses`;
    // `apps/enable` and `apps/disable` change them).
    let st: serde_json::Value = client
        .http()
        .get(format!(
            "{base}/beta/channels/{}/apps/statuses",
            super::path_segment(thread_id)
        ))
        .bearer_auth(super::directory::middle_tier_token().await?)
        .send()
        .await?
        .error_for_status()
        .context("Channel app statuses")?
        .json()
        .await
        .unwrap_or_default();
    tracing::debug!(statuses = %st, "channel app statuses");
    Ok(allowed_in_channel(&ents, &st))
}

/// The entitlements a channel's app statuses allow: an app listed as
/// enabled / allowed / available; none when the channel lists none.
pub fn allowed_in_channel(
    ents: &[(String, String)],
    statuses: &serde_json::Value,
) -> Vec<(String, String)> {
    let list = statuses
        .get("value")
        .or_else(|| statuses.get("appStatuses"))
        .or(Some(statuses))
        .and_then(|l| l.as_array())
        .cloned()
        .unwrap_or_default();
    let allowed: Vec<String> = list
        .iter()
        .filter(|s| {
            let st = ["status", "state", "appStatus"]
                .iter()
                .find_map(|k| s.get(*k).and_then(|v| v.as_str()))
                .unwrap_or_default()
                .to_ascii_lowercase();
            matches!(
                st.as_str(),
                "enabled" | "allowed" | "available" | "installed"
            )
        })
        .filter_map(|s| {
            ["appId", "id"]
                .iter()
                .find_map(|k| s.get(*k).and_then(|v| v.as_str()))
                .map(|x| x.to_ascii_lowercase())
        })
        .collect();
    ents.iter()
        .filter(|(id, _)| allowed.contains(&id.to_ascii_lowercase()))
        .cloned()
        .collect()
}

/// Request a blocked app from your admins, as Teams' Request does (its
/// worker's `createUserAppRequestRequest`: `POST
/// {mt}/beta/users/apps/{appId}/appAccessRequests`, with
/// `{"reasonForRequest": …}` when a reason is given; TASK-0640).
pub async fn request_app(client: &TeamsClient, app_id: &str, reason: &str) -> Result<()> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let mut rq = client
        .http()
        .post(format!(
            "{base}/beta/users/apps/{}/appAccessRequests",
            super::path_segment(app_id)
        ))
        .bearer_auth(token);
    let reason = reason.trim();
    if !reason.is_empty() {
        rq = rq.json(&serde_json::json!({ "reasonForRequest": reason }));
    }
    rq.send()
        .await?
        .error_for_status()
        .context("Request the app")?;
    Ok(())
}

/// Your request for an app, if you made one (`GET
/// {mt}/beta/users/apps/{appId}/appAccessRequests`: Teams'
/// GetUserAppRequestResponseSchema, {id, status, createdBy,
/// createdDateTime, fulfillmentState}); None when there is none.
pub async fn app_request(client: &TeamsClient, app_id: &str) -> Result<Option<serde_json::Value>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let resp = client
        .http()
        .get(format!(
            "{base}/beta/users/apps/{}/appAccessRequests",
            super::path_segment(app_id)
        ))
        .bearer_auth(token)
        .send()
        .await?;
    if resp.status() == reqwest::StatusCode::NOT_FOUND
        || resp.status() == reqwest::StatusCode::NO_CONTENT
    {
        return Ok(None);
    }
    let v: serde_json::Value = resp
        .error_for_status()
        .context("App request")?
        .json()
        .await
        .unwrap_or_default();
    Ok(app_request_from(&v))
}

/// The request in a reply (a request object, or the first of a list).
pub fn app_request_from(v: &serde_json::Value) -> Option<serde_json::Value> {
    let r = v
        .get("value")
        .and_then(|x| x.as_array().and_then(|a| a.first()).or(Some(x)))
        .unwrap_or(v);
    r.get("status")
        .and_then(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .map(|_| r.clone())
}

/// A team's apps and states, for a channel (Teams' team app definitions:
/// `GET {mt}/beta/teams/{teamThreadId}/apps/definitions`, each with its
/// `state`; the General channel's thread is the team's).
pub async fn channel_apps(client: &TeamsClient, thread_id: &str) -> Result<Vec<(String, String)>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .get(format!(
            "{base}/beta/teams/{}/apps/definitions",
            super::path_segment(thread_id)
        ))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Team apps")?
        .json()
        .await?;
    Ok(entitlements_from(&v))
}

/// An app in a team (Manage team ▸ Apps).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct TeamApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub icon: String,
    pub state: String,
    /// The app has a bot (its definition's `bots`).
    pub bot: bool,
    /// Its bot only sends notifications (`bots[0].isNotificationOnly`):
    /// Teams leaves it out of the channel's Agents and bots.
    pub notification_only: bool,
}

/// Teams' outgoing webhook app (its Messaging setting
/// `outgoingWebhookAppId`): installed into teams as an app with a bot, but
/// not an agent.
pub const OUTGOING_WEBHOOK_APP: &str = "aa39b2f8-3c8d-4ce1-8b8b-7fe02c59ae3e";

/// A team's apps as the channel header's Agents and bots lists them
/// (Teams' useInstalledAgents): the ones with a bot, less the outgoing
/// webhook app and notification-only bots, by name. (Polls, Updates and
/// Power BI are notification-only: OST Test Team lists only Forms, as
/// Teams does.)
pub fn channel_agents(apps: Vec<TeamApp>) -> Vec<TeamApp> {
    let mut out: Vec<TeamApp> = apps
        .into_iter()
        .filter(|a| {
            a.bot && !a.notification_only && !a.id.eq_ignore_ascii_case(OUTGOING_WEBHOOK_APP)
        })
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// The apps in a team's app-definitions reply (each entry either carries
/// its definition under `appDefinition` or is the definition itself).
pub fn team_apps_from(v: &serde_json::Value) -> Vec<TeamApp> {
    let list = v
        .pointer("/value/entitlements")
        .or_else(|| v.get("value").filter(|x| x.is_array()))
        .or_else(|| v.get("entitlements"))
        .or(Some(v).filter(|x| x.is_array()))
        .and_then(|l| l.as_array())
        .cloned()
        .unwrap_or_default();
    let mut out: Vec<TeamApp> = list
        .iter()
        .filter_map(|e| {
            let d = e.get("appDefinition").unwrap_or(e);
            let s = |x: &serde_json::Value, k: &str| {
                x.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            let id = [s(e, "id"), s(d, "id"), s(e, "appId")]
                .into_iter()
                .find(|x| !x.is_empty())?;
            Some(TeamApp {
                id,
                name: s(d, "name"),
                publisher: s(d, "developerName"),
                icon: [
                    s(d, "largeImageUrl"),
                    s(d, "smallImageUrl"),
                    s(d, "colorIcon"),
                ]
                .into_iter()
                .find(|x| !x.is_empty())
                .unwrap_or_default(),
                state: [s(e, "state"), s(e, "appState")]
                    .into_iter()
                    .find(|x| !x.is_empty())
                    .unwrap_or_default(),
                bot: d
                    .get("bots")
                    .and_then(|b| b.as_array())
                    .is_some_and(|b| !b.is_empty()),
                notification_only: d
                    .pointer("/bots/0/isNotificationOnly")
                    .and_then(|n| n.as_bool())
                    .unwrap_or(false),
            })
        })
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// A team's apps (Teams' Manage apps), as Teams syncs them:
/// `POST {mt}/beta/teams/apps/aggregatedEntitlements?appbarview=userpinned`
/// with the team thread ids → `value.teamsEntitlements[team]` (id, state)
/// and `value.definitions` (id → definition); the installed ones.
pub async fn team_apps(client: &TeamsClient, team_thread: &str) -> Result<Vec<TeamApp>> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/teams/apps/aggregatedEntitlements?appbarview=userpinned"
        ))
        .bearer_auth(token)
        .json(&serde_json::json!([team_thread]))
        .send()
        .await?
        .error_for_status()
        .context("Team apps")?
        .json()
        .await
        .context("Team apps")?;
    let mut apps = team_apps_from_aggregated(&v, team_thread);
    // Built-in apps carry Teams-relative icons; the catalog has the
    // pictures Teams shows.
    for a in apps
        .iter_mut()
        .filter(|a| a.name.is_empty() || !a.icon.starts_with("https://"))
    {
        if let Ok(d) = app_details::definition(client, &a.id).await {
            let s = |k: &str| {
                d.get(k)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            if a.name.is_empty() {
                a.name = s("name");
                a.publisher = s("developerName");
            }
            let icon = s("largeImageUrl");
            if icon.starts_with("https://") {
                a.icon = icon;
            }
        }
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    Ok(apps)
}

/// Every app in your teams' entitlements, whatever its state (as Teams'
/// App permissions reads them), with its definition: (id, definition).
pub async fn teams_entitled_definitions(
    client: &TeamsClient,
    team_threads: &[String],
) -> Result<Vec<(String, serde_json::Value)>> {
    if team_threads.is_empty() {
        return Ok(Vec::new());
    }
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/teams/apps/aggregatedEntitlements?appbarview=userpinned"
        ))
        .bearer_auth(token)
        .json(&serde_json::json!(team_threads))
        .send()
        .await?
        .error_for_status()
        .context("Team apps")?
        .json()
        .await
        .context("Team apps")?;
    Ok(entitled_definitions_from(&v))
}

/// The (id, definition) pairs in a teams aggregatedEntitlements reply.
pub fn entitled_definitions_from(v: &serde_json::Value) -> Vec<(String, serde_json::Value)> {
    let defs = &v["value"]["definitions"];
    let mut out: Vec<(String, serde_json::Value)> = Vec::new();
    for list in v["value"]["teamsEntitlements"]
        .as_object()
        .into_iter()
        .flat_map(|m| m.values())
    {
        for e in list.as_array().into_iter().flatten() {
            let Some(id) = e["id"].as_str() else { continue };
            if out.iter().any(|(i, _)| i.eq_ignore_ascii_case(id)) {
                continue;
            }
            let d = defs.get(id).cloned().unwrap_or(serde_json::Value::Null);
            out.push((id.to_lowercase(), d));
        }
    }
    out
}

/// The installed apps of one team in an aggregatedEntitlements reply.
pub fn team_apps_from_aggregated(v: &serde_json::Value, team_thread: &str) -> Vec<TeamApp> {
    let val = &v["value"];
    let ents = val["teamsEntitlements"]
        .as_object()
        .and_then(|m| {
            m.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(team_thread))
                .map(|(_, e)| e.clone())
        })
        .unwrap_or_default();
    let defs = &val["definitions"];
    let installed = ["Installed", "AdminPreInstalled", "InstalledAndFavorited"];
    let mut out: Vec<TeamApp> = ents
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| installed.contains(&e["state"].as_str().unwrap_or_default()))
        .filter_map(|e| {
            let id = e["id"].as_str()?.to_string();
            let d = defs.get(&id).or_else(|| {
                defs.as_object()
                    .and_then(|m| m.iter().find(|(k, _)| k.starts_with(&id)).map(|(_, d)| d))
            });
            let s = |k: &str| {
                d.and_then(|d| d[k].as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            Some(TeamApp {
                name: s("name"),
                publisher: s("developerName"),
                icon: [s("largeImageUrl"), s("smallImageUrl")]
                    .into_iter()
                    .find(|x| !x.is_empty())
                    .unwrap_or_default(),
                state: e["state"].as_str().unwrap_or_default().to_string(),
                bot: d
                    .and_then(|d| d["bots"].as_array())
                    .is_some_and(|b| !b.is_empty()),
                notification_only: d
                    .and_then(|d| d.pointer("/bots/0/isNotificationOnly"))
                    .and_then(|n| n.as_bool())
                    .unwrap_or(false),
                id,
            })
        })
        .collect();
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

/// A bot a channel's or group chat's @ offers (TASK-0422, TASK-0426): its
/// app and bot ids, name, short description, picture, the app's
/// installation state in the team or chat, and the commands its bot lists
/// for that scope (TASK-0427).
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct MentionBot {
    pub app_id: String,
    pub bot_id: String,
    pub name: String,
    pub description: String,
    pub icon: String,
    pub state: String,
    pub commands: Vec<BotCommand>,
    /// The bot's configuration for the scope (its `configuration.team` or
    /// `configuration.groupChat`: `{fetchTask, taskInfo}`), when Teams
    /// offers it: the command menu then ends with Teams' Settings
    /// (TASK-0436).
    pub configuration: Option<serde_json::Value>,
}

/// A command a bot lists (its definition's `commandLists`), as Teams' bot
/// command menu shows it.
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct BotCommand {
    pub title: String,
    pub description: String,
}

/// The installation states Teams counts as installed (its
/// `isInstalledApp`, 461699 `e6`).
pub const INSTALLED_STATES: [&str; 4] = [
    "Installed",
    "InstalledAndFavorited",
    "InstalledAndPermanent",
    "AdminPreInstalled",
];

/// `d`'s bot as an @ offers it in `scope` ("team" or "groupChat"): its
/// first bot, when that has the scope and isn't notification-only (Teams'
/// `Gt`), with the commands of its command lists for the scope (Teams' bot
/// input menu, 930187 `In`: the `commandLists` whose scopes include it).
pub fn mention_bot_from_definition(
    app_id: &str,
    state: &str,
    d: &serde_json::Value,
    scope: &str,
) -> Option<MentionBot> {
    let has_scope = |v: &serde_json::Value| {
        v.as_array().is_some_and(|s| {
            s.iter()
                .any(|x| x.as_str().is_some_and(|x| x.eq_ignore_ascii_case(scope)))
        })
    };
    let bot = &d["bots"][0];
    let bot_id = bot["id"].as_str().filter(|b| !b.is_empty())?;
    let notification_only = bot["isNotificationOnly"].as_bool().unwrap_or(false)
        || bot["capabilities"]["isNotificationOnly"]
            .as_bool()
            .unwrap_or(false);
    if notification_only || !has_scope(&bot["scopes"]) {
        return None;
    }
    let s = |k: &str| d[k].as_str().unwrap_or_default().to_string();
    let commands = bot["commandLists"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|l| has_scope(&l["scopes"]))
        .flat_map(|l| l["commands"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| {
            Some(BotCommand {
                title: c["title"].as_str().filter(|t| !t.is_empty())?.to_string(),
                description: c["description"].as_str().unwrap_or_default().to_string(),
            })
        })
        .collect();
    Some(MentionBot {
        app_id: app_id.to_string(),
        bot_id: bot_id.to_string(),
        name: s("name"),
        description: s("shortDescription"),
        icon: [s("largeImageUrl"), s("smallImageUrl")]
            .into_iter()
            .find(|x| !x.is_empty())
            .unwrap_or_default(),
        state: state.to_string(),
        commands,
        configuration: bot_configuration(bot, scope),
    })
}

/// The bot's configuration in `scope` ("team" or "groupChat") as Teams'
/// bot input menu reads it (627711 `r8`, Teams 26304): its
/// `configuration.team` or `configuration.groupChat`, unless that one's
/// `fetchTask` is null; none in any other scope (a 1:1 with the bot).
pub fn bot_configuration(bot: &serde_json::Value, scope: &str) -> Option<serde_json::Value> {
    let key = if scope.eq_ignore_ascii_case("team") {
        "team"
    } else if scope.eq_ignore_ascii_case("groupChat") {
        "groupChat"
    } else {
        return None;
    };
    let c = bot.get("configuration")?.get(key)?;
    (c.is_object() && !c.get("fetchTask").is_some_and(serde_json::Value::is_null))
        .then(|| c.clone())
}

/// The bots a team's channel @ offers, as Teams' getChannelMentionResults
/// lists the team's apps (`Gt` with install scope Team, Teams 26304): each
/// app in the team's entitlements whose first bot has the Team scope and
/// isn't notification-only, whatever its state (installed, NotInstalled or
/// PreConsented: "@s" lists SurveyMonkey, ScrumGenius, Site24x7 and
/// Smartsheet, TASK-0426), in the entitlements' order. Teams' `Ht` keeps a
/// PreConsented app only for someone who may install apps in the team; the
/// picker does that, as it matches the query.
pub fn mention_bots_from_aggregated(v: &serde_json::Value, team_thread: &str) -> Vec<MentionBot> {
    let val = &v["value"];
    let ents = val["teamsEntitlements"]
        .as_object()
        .and_then(|m| {
            m.iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(team_thread))
                .map(|(_, e)| e.clone())
        })
        .unwrap_or_default();
    let defs = &val["definitions"];
    let mut out: Vec<MentionBot> = Vec::new();
    for e in ents.as_array().into_iter().flatten() {
        let Some(id) = e["id"].as_str() else { continue };
        if out.iter().any(|b| b.app_id.eq_ignore_ascii_case(id)) {
            continue;
        }
        let Some(d) = defs.get(id).or_else(|| {
            defs.as_object()
                .and_then(|m| m.iter().find(|(k, _)| k.starts_with(id)).map(|(_, d)| d))
        }) else {
            continue;
        };
        let state = e["state"].as_str().unwrap_or_default();
        if let Some(b) = mention_bot_from_definition(id, state, d, "team") {
            out.push(b);
        }
    }
    out
}

/// `mention_bots_from_aggregated` for a team, from the same
/// aggregatedEntitlements call as Manage apps, kept a minute.
pub async fn mention_bots(client: &TeamsClient, team_thread: &str) -> Result<Vec<MentionBot>> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Entry = (std::time::Instant, Vec<MentionBot>);
    static CACHE: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);
    anyhow::ensure!(
        team_thread.starts_with("19:") && team_thread.contains("@thread."),
        "Not a team"
    );
    if let Some((_, bots)) = CACHE
        .lock()
        .ok()
        .and_then(|c| c.as_ref()?.get(team_thread).cloned())
        .filter(|(at, _)| at.elapsed() < std::time::Duration::from_secs(60))
    {
        return Ok(bots);
    }
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let v: serde_json::Value = client
        .http()
        .post(format!(
            "{base}/beta/teams/apps/aggregatedEntitlements?appbarview=userpinned"
        ))
        .bearer_auth(token)
        .json(&serde_json::json!([team_thread]))
        .send()
        .await?
        .error_for_status()
        .context("Team apps")?
        .json()
        .await
        .context("Team apps")?;
    let mut bots = mention_bots_from_aggregated(&v, team_thread);
    // Built-in apps (Forms) carry Teams-relative icons; the catalog has
    // the pictures Teams shows (as team_apps).
    for b in bots
        .iter_mut()
        .filter(|b| b.name.is_empty() || !b.icon.starts_with("https://"))
    {
        if let Ok(d) = app_details::definition(client, &b.app_id).await {
            let s = |k: &str| d[k].as_str().unwrap_or_default().to_string();
            if b.name.is_empty() {
                b.name = s("name");
            }
            if b.description.is_empty() {
                b.description = s("shortDescription");
            }
            let icon = s("largeImageUrl");
            if icon.starts_with("https://") {
                b.icon = icon;
            }
            if let Some(c) = mention_bot_from_definition(&b.app_id, "", &d, "team") {
                if b.commands.is_empty() {
                    b.commands = c.commands;
                }
                if b.configuration.is_none() {
                    b.configuration = c.configuration;
                }
            }
        }
    }
    if let Ok(mut c) = CACHE.lock() {
        c.get_or_insert_with(HashMap::new).insert(
            team_thread.to_string(),
            (std::time::Instant::now(), bots.clone()),
        );
    }
    Ok(bots)
}

/// The bots a chat's @ offers (a group chat's, TASK-0427, or a 1:1's,
/// TASK-0441), as Teams' getChatMentionResults lists the chat's apps (`Gt`
/// with install scope GroupChat after `go`): an app installed in the chat,
/// PreConsented (ECS enablePreconsentedBotAtMention, on by default), or
/// the chat's Copilot in any state, whose first bot has the GroupChat
/// scope and isn't notification-only, in the chat entitlements' order,
/// with its GroupChat commands; from the chat's entitlements and the
/// apps' definitions, kept a minute.
pub async fn mention_chat_bots(
    client: &TeamsClient,
    chat_thread: &str,
    preconsented: bool,
) -> Result<Vec<MentionBot>> {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type Entry = (std::time::Instant, bool, Vec<MentionBot>);
    static CACHE: Mutex<Option<HashMap<String, Entry>>> = Mutex::new(None);
    anyhow::ensure!(
        chat_thread.starts_with("19:")
            && (chat_thread.contains("@thread.") || chat_thread.ends_with("@unq.gbl.spaces")),
        "Not a chat"
    );
    if let Some((_, _, bots)) = CACHE
        .lock()
        .ok()
        .and_then(|c| c.as_ref()?.get(chat_thread).cloned())
        .filter(|(at, p, _)| {
            *p == preconsented && at.elapsed() < std::time::Duration::from_secs(60)
        })
    {
        return Ok(bots);
    }
    let ents = mention_chat_entitlements(
        chat_apps(client, chat_thread).await?,
        preconsented,
        &chat_agent_copilot_ids(),
    );
    let ids: Vec<String> = ents.iter().map(|(id, _)| id.clone()).collect();
    let mut defs = Vec::new();
    for chunk in ids.chunks(40) {
        defs.extend(app_details::definitions(client, chunk).await?);
    }
    let bots = mention_chat_bots_from(&ents, &defs);
    if let Ok(mut c) = CACHE.lock() {
        c.get_or_insert_with(HashMap::new).insert(
            chat_thread.to_string(),
            (std::time::Instant::now(), preconsented, bots.clone()),
        );
    }
    Ok(bots)
}

/// The chat entitlements whose apps @ may offer (Teams' `go`, 930187): the
/// chat's Copilot whatever its state (a 1:1 has it PreConsented), apps
/// installed in the chat, and PreConsented ones when `preconsented`.
pub fn mention_chat_entitlements(
    ents: Vec<(String, String)>,
    preconsented: bool,
    copilot_ids: &[String],
) -> Vec<(String, String)> {
    ents.into_iter()
        .filter(|(id, st)| {
            copilot_ids.iter().any(|c| c.eq_ignore_ascii_case(id))
                || INSTALLED_STATES.contains(&st.as_str())
                || (preconsented && st == "PreConsented")
        })
        .collect()
}

/// The chat's Copilot apps and bots (ECS messaging chatAgentCopilotBotIds,
/// Teams' `SI`; the default is config-prod's).
pub fn chat_agent_copilot_ids() -> Vec<String> {
    match super::ecs::setting("messaging", "chatAgentCopilotBotIds") {
        Some(serde_json::Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        Some(serde_json::Value::String(s)) => vec![s],
        _ => vec![
            "4046041d-19bb-4afe-a8d6-f464d894f139".to_string(),
            "1f596be5-e7dc-4c5c-886f-655908ec77b1".to_string(),
        ],
    }
}

/// `mention_chat_bots` from the chat's entitlements (id, state; in their
/// order, already the ones Teams offers) and the apps' definitions.
pub fn mention_chat_bots_from(
    ents: &[(String, String)],
    defs: &[serde_json::Value],
) -> Vec<MentionBot> {
    let mut out: Vec<MentionBot> = Vec::new();
    for (id, state) in ents {
        if out.iter().any(|b| b.app_id.eq_ignore_ascii_case(id)) {
            continue;
        }
        let Some(d) = defs
            .iter()
            .find(|d| d["id"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(id)))
        else {
            continue;
        };
        if let Some(b) = mention_bot_from_definition(id, state, d, "groupChat") {
            out.push(b);
        }
    }
    out
}

/// Remove an app from a team (`DELETE {mt}/beta/teams/{teamThread}/apps/entitlements/{appId}`,
/// as Remove does for a chat).
pub async fn remove_from_team(client: &TeamsClient, team_thread: &str, app_id: &str) -> Result<()> {
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    client
        .http()
        .delete(format!(
            "{base}/beta/teams/{}/apps/entitlements/{}",
            super::path_segment(team_thread),
            super::path_segment(app_id)
        ))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()
        .context("Remove the app")?;
    Ok(())
}

/// Teams' manifest for an outgoing webhook (installed into the team as an
/// app with a custom bot).
pub fn outgoing_webhook_definition(
    id: &str,
    name: &str,
    description: &str,
    url: &str,
    icon_url: &str,
) -> serde_json::Value {
    serde_json::json!({
        "manifestVersion": "0.4",
        "id": id,
        "accentColor": "#ffffff",
        "version": "1",
        "developerName": "Microsoft",
        "developerUrl": "https://microsoft.com",
        "privacyUrl": "https://microsoft.com",
        "termsOfUseUrl": "https://microsoft.com",
        "name": name,
        "shortDescription": description,
        "longDescription": description,
        "smallImageUrl": icon_url,
        "largeImageUrl": icon_url,
        "customBots": [{ "endpointUrl": url, "secret": "" }],
    })
}

/// Create an outgoing webhook in a team: its manifest installed as the
/// team's app (`POST {mt}/beta/teams/{teamThread}/apps/entitlements`).
/// `icon` is a PNG file (Teams takes 30 KB at most), sent as a data URL.
pub async fn create_outgoing_webhook(
    client: &TeamsClient,
    team_thread: &str,
    name: &str,
    description: &str,
    url: &str,
    icon: Option<&str>,
) -> Result<()> {
    let icon_url = match icon {
        Some(path) => {
            use base64::Engine as _;
            let bytes = std::fs::read(path).context("Picture")?;
            anyhow::ensure!(bytes.len() <= 30 * 1024, "The picture is over 30 KB");
            format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            )
        }
        None => String::new(),
    };
    let base = client
        .middle_tier_url()
        .context("No Teams middle-tier endpoint")?;
    let token = super::directory::middle_tier_token().await?;
    let def = outgoing_webhook_definition(
        &uuid::Uuid::new_v4().to_string(),
        name,
        description,
        url,
        &icon_url,
    );
    client
        .http()
        .post(format!(
            "{base}/beta/teams/{}/apps/entitlements",
            super::path_segment(team_thread)
        ))
        .bearer_auth(token)
        .header("x-client-ui-language", "en-us")
        .json(&def)
        .send()
        .await?
        .error_for_status()
        .context("Create the webhook")?;
    Ok(())
}

/// The link Manage apps' Copy link copies.
pub fn manage_apps_link(app_id: &str) -> String {
    format!("https://teams.microsoft.com/l/app/{app_id}?source=manage-apps-copy-link")
}

/// (app id, state) pairs from a chat entitlements reply.
pub fn entitlements_from(v: &serde_json::Value) -> Vec<(String, String)> {
    v.pointer("/value/entitlements")
        .or_else(|| v.get("value").filter(|x| x.is_array()))
        .or_else(|| v.get("entitlements"))
        .or(Some(v).filter(|x| x.is_array()))
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|e| {
            Some((
                e.get("id")?.as_str()?.to_string(),
                e.get("state")
                    .and_then(|s| s.as_str())
                    .unwrap_or_default()
                    .to_string(),
            ))
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    #[test]
    fn mention_bots_are_the_teams_team_bots_in_entitlement_order_whatever_their_state() {
        // OST Test Team's entitlements (2026-12-01), trimmed: Teams' "@t"
        // lists Forms (installed) and Talla (NotInstalled), not Polls (only
        // notifications), Wrike (personal only) or Files (no bot).
        let v = serde_json::json!({ "value": {
            "teamsEntitlements": { "19:T@thread.tacv2": [
                { "id": "polls", "state": "Installed" },
                { "id": "forms", "state": "Installed" },
                { "id": "personal", "state": "Installed" },
                { "id": "files", "state": "Installed" },
                { "id": "talla", "state": "NotInstalled" },
                { "id": "survey", "state": "PreConsented" }
            ] },
            "definitions": {
                "polls": { "name": "Polls", "bots": [{ "id": "p", "scopes": ["GroupChat", "Team"], "isNotificationOnly": true }] },
                "forms": { "name": "Forms for Microsoft Teams", "shortDescription": "Easily create surveys, quizzes and polls.", "largeImageUrl": "https://x/f.png",
                    "bots": [{ "id": "0af95b67", "scopes": ["groupChat", "team"], "commandLists": [
                        { "scopes": ["team", "groupChat"], "commands": [
                            { "title": "Your question? Option1, Option2", "description": "Example: What color do you like? Red, Green" },
                            { "title": "Help", "description": "Get quick answers and advanced tips" }
                        ] },
                        { "scopes": ["personal"], "commands": [{ "title": "Hi", "description": "Personal only" }] }
                    ] }] },
                "personal": { "name": "Wrike", "bots": [{ "id": "k", "scopes": ["Personal"] }] },
                "files": { "name": "Files" },
                "talla": { "name": "Talla", "smallImageUrl": "https://x/t.png", "bots": [{ "id": "t", "scopes": ["Team"] }] },
                "survey": { "name": "SurveyMonkey", "bots": [{ "id": "s", "scopes": ["team"], "commandLists": [
                    { "scopes": ["team"], "commands": [{ "title": "help", "description": "Find out what I can do" }, { "title": "", "description": "untitled" }] }
                ] }] }
            }
        } });
        let bots = mention_bots_from_aggregated(&v, "19:t@thread.tacv2");
        let cmd = |t: &str, d: &str| BotCommand {
            title: t.into(),
            description: d.into(),
        };
        assert_eq!(
            bots,
            vec![
                MentionBot {
                    app_id: "forms".into(),
                    bot_id: "0af95b67".into(),
                    name: "Forms for Microsoft Teams".into(),
                    description: "Easily create surveys, quizzes and polls.".into(),
                    icon: "https://x/f.png".into(),
                    state: "Installed".into(),
                    commands: vec![
                        cmd(
                            "Your question? Option1, Option2",
                            "Example: What color do you like? Red, Green"
                        ),
                        cmd("Help", "Get quick answers and advanced tips"),
                    ],
                    configuration: None,
                },
                MentionBot {
                    app_id: "talla".into(),
                    bot_id: "t".into(),
                    name: "Talla".into(),
                    description: String::new(),
                    icon: "https://x/t.png".into(),
                    state: "NotInstalled".into(),
                    commands: vec![],
                    configuration: None,
                },
                MentionBot {
                    app_id: "survey".into(),
                    bot_id: "s".into(),
                    name: "SurveyMonkey".into(),
                    description: String::new(),
                    icon: String::new(),
                    state: "PreConsented".into(),
                    commands: vec![cmd("help", "Find out what I can do")],
                    configuration: None,
                },
            ]
        );
        assert!(mention_bots_from_aggregated(&v, "19:other@thread.tacv2").is_empty());
    }

    #[test]
    fn a_bots_configuration_is_offered_per_scope_as_teams_reads_it() {
        // Teams' 627711 `r8`: configuration.team in a channel,
        // configuration.groupChat in a group chat, unless its fetchTask is
        // null; nothing in a 1:1 with the bot.
        let d = serde_json::json!({ "name": "Standup", "bots": [{ "id": "b", "scopes": ["team", "groupChat", "personal"],
            "commandLists": [{ "scopes": ["team"], "commands": [{ "title": "help", "description": "Tips" }] }],
            "configuration": {
                "team": { "fetchTask": true },
                "groupChat": { "fetchTask": null, "taskInfo": { "url": "https://x/c" } }
            } }] });
        let team = mention_bot_from_definition("a", "Installed", &d, "team").unwrap();
        assert_eq!(
            team.configuration,
            Some(serde_json::json!({ "fetchTask": true }))
        );
        assert_eq!(team.commands.len(), 1);
        let chat = mention_bot_from_definition("a", "Installed", &d, "groupChat").unwrap();
        assert_eq!(chat.configuration, None);
        assert_eq!(
            bot_configuration(&d["bots"][0], "personal"),
            None,
            "a 1:1 with the bot has no Settings"
        );
        // A page of its own (no fetchTask) counts; a bot without one doesn't.
        let page = serde_json::json!({ "configuration": { "groupChat": { "taskInfo": { "url": "https://x/c", "width": 400 } } } });
        assert_eq!(
            bot_configuration(&page, "groupChat"),
            Some(serde_json::json!({ "taskInfo": { "url": "https://x/c", "width": 400 } }))
        );
        assert_eq!(bot_configuration(&page, "team"), None);
        assert_eq!(
            bot_configuration(&serde_json::json!({ "id": "x" }), "team"),
            None
        );
    }

    #[test]
    fn mention_chat_entitlements_keep_the_chats_copilot_in_any_state() {
        // A 1:1 with OST Test 3 (ost-test1, 2026-12-01): the Copilot app is
        // PreConsented and Teams lists it for an @ alone.
        let ents = vec![
            (
                "4046041d-19bb-4afe-a8d6-f464d894f139".to_string(),
                "PreConsented".to_string(),
            ),
            ("polls".to_string(), "Installed".to_string()),
            ("forms".to_string(), "PreConsented".to_string()),
            ("old".to_string(), "HiddenFromAppStore".to_string()),
        ];
        let copilots = vec!["4046041D-19bb-4afe-a8d6-f464d894f139".to_string()];
        let ids = |v: Vec<(String, String)>| v.into_iter().map(|(id, _)| id).collect::<Vec<_>>();
        assert_eq!(
            ids(mention_chat_entitlements(ents.clone(), true, &copilots)),
            ["4046041d-19bb-4afe-a8d6-f464d894f139", "polls", "forms"]
        );
        assert_eq!(
            ids(mention_chat_entitlements(ents, false, &copilots)),
            ["4046041d-19bb-4afe-a8d6-f464d894f139", "polls"]
        );
    }

    #[test]
    fn mention_chat_bots_are_the_chats_group_chat_bots_with_their_group_chat_commands() {
        // OST group test (2026-12-01): Teams' "@w" lists Workflows, which
        // has no group chat commands, so picking it opens nothing.
        let ents = vec![
            ("workflows".to_string(), "Installed".to_string()),
            ("polls".to_string(), "Installed".to_string()),
            ("teamonly".to_string(), "Installed".to_string()),
            ("forms".to_string(), "PreConsented".to_string()),
        ];
        let defs = vec![
            serde_json::json!({ "id": "workflows", "name": "Workflows", "shortDescription": "Quickly automate tasks.", "bots": [{ "id": "w", "scopes": ["personal", "groupChat", "team"],
                "commandLists": [{ "scopes": ["personal"], "commands": [{ "title": "help", "description": "x" }] }] }] }),
            serde_json::json!({ "id": "polls", "name": "Polls", "bots": [{ "id": "p", "scopes": ["groupChat"], "capabilities": { "isNotificationOnly": true } }] }),
            serde_json::json!({ "id": "teamonly", "name": "Team bot", "bots": [{ "id": "o", "scopes": ["team"] }] }),
            serde_json::json!({ "id": "FORMS", "name": "Forms", "bots": [{ "id": "f", "scopes": ["groupChat"],
                "commandLists": [{ "scopes": ["groupChat"], "commands": [{ "title": "Help", "description": "Tips" }] }] }] }),
        ];
        let bots = mention_chat_bots_from(&ents, &defs);
        let got: Vec<(String, String, usize)> = bots
            .iter()
            .map(|b| (b.name.clone(), b.state.clone(), b.commands.len()))
            .collect();
        assert_eq!(
            got,
            vec![
                ("Workflows".to_string(), "Installed".to_string(), 0),
                ("Forms".to_string(), "PreConsented".to_string(), 1),
            ]
        );
    }

    #[test]
    fn channel_agents_are_teams_installed_bots_less_notification_only_and_webhooks() {
        // OST Test Team's entitlements (2026-11-27): Teams lists Forms only.
        let v = serde_json::json!({ "value": {
            "teamsEntitlements": { "19:t@thread.tacv2": [
                { "id": OUTGOING_WEBHOOK_APP, "state": "InstalledAndPermanent" },
                { "id": "polls", "state": "Installed" },
                { "id": "forms", "state": "Installed" },
                { "id": "jira", "state": "NotInstalled" },
                { "id": "files", "state": "Installed" }
            ] },
            "definitions": {
                OUTGOING_WEBHOOK_APP: { "name": "Outgoing Webhook", "bots": [{ "id": "w" }] },
                "polls": { "name": "Polls", "bots": [{ "id": "p", "isNotificationOnly": true }] },
                "forms": { "name": "Forms for Microsoft Teams", "bots": [{ "id": "f", "isNotificationOnly": false }] },
                "jira": { "name": "Jira", "bots": [{ "id": "j" }] },
                "files": { "name": "Files" }
            }
        } });
        let names: Vec<String> = channel_agents(team_apps_from_aggregated(&v, "19:t@thread.tacv2"))
            .into_iter()
            .map(|a| a.name)
            .collect();
        assert_eq!(names, vec!["Forms for Microsoft Teams"]);
    }

    use super::*;

    #[test]
    fn team_apps_are_teams() {
        // Manage apps' Copy link, as Teams copied it (winpc clipboard).
        assert_eq!(
            manage_apps_link("81fef3a6-72aa-4648-a763-de824aeafb7d"),
            "https://teams.microsoft.com/l/app/81fef3a6-72aa-4648-a763-de824aeafb7d?source=manage-apps-copy-link"
        );
        let v = serde_json::json!({"value":[{"id":"b","state":"Installed","appDefinition":{"id":"b","name":"Lists","developerName":"Microsoft Corporation","largeImageUrl":"https://x/l.png"}},{"id":"a","state":"Installed","name":"Forms","developerName":"Microsoft Corporation"}]});
        let apps = team_apps_from(&v);
        assert_eq!(
            apps.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(),
            vec!["Forms", "Lists"]
        );
        assert_eq!(apps[1].icon, "https://x/l.png");
        let agg = serde_json::json!({"value":{"teamsEntitlements":{"19:t@thread.tacv2":[{"id":"a","state":"Installed"},{"id":"b","state":"NotInstalled"}]},"definitions":{"a":{"id":"a","name":"Forms","developerName":"Microsoft Corporation"},"b":{"id":"b","name":"X"}}}});
        let t = team_apps_from_aggregated(&agg, "19:t@thread.tacv2");
        assert_eq!(t.len(), 1);
        assert_eq!(
            (t[0].name.as_str(), t[0].state.as_str()),
            ("Forms", "Installed")
        );
        let d = outgoing_webhook_definition("id", "Hook", "Desc", "https://example.com/h", "");
        assert_eq!(d["manifestVersion"], "0.4");
        assert_eq!(d["customBots"][0]["endpointUrl"], "https://example.com/h");
    }

    #[test]
    fn content_path_as_teams() {
        let smb = serde_json::json!({"isTeamsSmb": true, "eduLicenseSkuAndCategory": ""});
        assert_eq!(
            content_path(
                "Enterprise/NewStoreCustomization/storev3",
                Some(&smb),
                249198
            ),
            "apps/smb/Enterprise/NewStoreCustomization/storev3.json?ts=249198"
        );
        assert_eq!(
            content_path("storev2?v=2", None, 7),
            "apps/storev2.json?v=2&ts=7"
        );
    }

    #[test]
    fn collections_merge_and_rank_as_teams() {
        // Shaped as storev3 on 2026-11-09: abcbot1 lists apps, copilotplugins
        // links its category, popularapps takes its title from the defaults.
        let content = serde_json::json!({"collectionsList": [
            {"id": "abcbot1", "title": "Simplify scheduling meetings", "isHidden": true, "itemsList": [{"id": "a"}, {"id": "b"}, {"id": "c"}]},
            {"id": "copilotplugins", "title": "Agents", "itemsList": [{"id": "copilotplugins"}]},
            {"id": "popularapps", "isHidden": true, "itemsList": [{"id": "popularapps"}]},
            {"id": "productivity", "title": "_extensibility_apps_store_category_productivity", "itemsList": [{"id": "productivity"}]},
            {"id": "FAproductivity", "isHidden": true, "itemsList": [{"id": "productivity", "type": "linkedCollectionId"}, {"id": "helio", "type": "featured"}, {"id": "fuze", "type": "featured"}]}
        ]});
        let all = collections_from(&content);
        let get = |id: &str| all.iter().find(|c| c.id == id).unwrap();
        assert_eq!(get("abcbot1").items, ["a", "b", "c"]);
        assert_eq!(get("copilotplugins").title, "Agents");
        assert_eq!(get("productivity").title, "Productivity tools");
        // Its featured apps lead the ranked category ("Helio", "Fuze").
        let p = get("productivity");
        assert_eq!(
            (p.featured.as_slice(), p.featured_by.as_str()),
            (
                ["helio".to_string(), "fuze".to_string()].as_slice(),
                "FAproductivity"
            )
        );
        let ranked: HashMap<String, Vec<Ranked>> = [(
            "productivity".to_string(),
            vec![Ranked {
                id: "polls".into(),
                ..Default::default()
            }],
        )]
        .into();
        assert_eq!(
            collection_ids(p, &ranked, &HashMap::new()),
            ["helio", "fuze", "polls"]
        );
        assert_eq!(get("popularapps").title, "Popular on Teams");
        assert_eq!(get("popularapps").linked, ["popularApps"]);
        // Birdy-AI was ranked, so it led "Simplify scheduling meetings".
        assert_eq!(
            sort_by_rank(
                &["a".into(), "b".into(), "c".into()],
                &["x".into(), "c".into()]
            ),
            ["c", "a", "b"]
        );
    }

    #[test]
    fn chat_entitlements_read_with_their_states() {
        let v = serde_json::json!({"value": {"entitlements": [
            {"id": "1c4340de-2a85-40e5-8eb0-4f295368978b", "state": "Installed"},
            {"id": "4046041d-19bb-4afe-a8d6-f464d894f139", "state": "PreConsented"}
        ], "definitions": []}});
        assert_eq!(
            entitlements_from(&v),
            [
                (
                    "1c4340de-2a85-40e5-8eb0-4f295368978b".to_string(),
                    "Installed".to_string()
                ),
                (
                    "4046041d-19bb-4afe-a8d6-f464d894f139".to_string(),
                    "PreConsented".to_string()
                )
            ]
        );
    }

    #[test]
    fn store_menus_as_teams() {
        // Shaped as storev3 on 2026-11-09: two category groups and the
        // burnt-in featured collections.
        let content = serde_json::json!({"collectionsList": [
            {"id": "support-tools-group", "title": "_store_grouped_category_support_tools_title", "navSection": "category", "itemsList": [{"id": "customersupport", "type": "childCollectionId"}]},
            {"id": "business-operations-group", "title": "_store_grouped_category_business_operations_title", "navSection": "category", "itemsList": [{"id": "finance", "type": "childCollectionId"}]}
        ]});
        let all = collections_from(&content);
        let raw: HashMap<String, String> = [
            (
                "support-tools-group".to_string(),
                "_store_grouped_category_support_tools_title".to_string(),
            ),
            (
                "business-operations-group".to_string(),
                "_store_grouped_category_business_operations_title".to_string(),
            ),
        ]
        .into();
        let (featured, categories) = nav(&all, &raw);
        let titles: Vec<Vec<String>> = featured
            .iter()
            .map(|g| g.iter().map(|n| n.title.clone()).collect())
            .collect();
        assert_eq!(titles[0], ["Built for your org"]);
        assert!(titles.iter().flatten().any(|t| t == "Popular on Teams"));
        assert_eq!(featured[0][0].icon, "guest");
        assert_eq!(
            categories
                .iter()
                .map(|c| c.title.as_str())
                .collect::<Vec<_>>(),
            ["Business operations", "Support and tools"]
        );
        assert_eq!(categories[0].icon, "building");
        assert_eq!(
            all.iter()
                .find(|c| c.id == "business-operations-group")
                .unwrap()
                .children,
            ["finance"]
        );
    }

    #[test]
    fn bots_say_whether_they_only_notify() {
        // Polls' definition (its bot only notifies, so Teams shows "About
        // this bot" after adding it).
        let polls = serde_json::json!({"bots": [{"id": "fd931076-bbfb-4a38-a85c-1f0fb5b61bee", "isNotificationOnly": true, "scopes": ["GroupChat", "Team"]}]});
        assert_eq!(
            bot_of(&polls),
            Some(("fd931076-bbfb-4a38-a85c-1f0fb5b61bee".to_string(), true))
        );
        assert_eq!(bot_of(&serde_json::json!({})), None);
    }

    #[test]
    fn bots_by_scope() {
        let jira = serde_json::json!({"bots": [{"scopes": ["Team", "Personal", "GroupChat"]}]});
        let workday = serde_json::json!({"bots": [{"scopes": ["Personal", "Copilot"]}]});
        assert!(bot_supports(&jira, "groupchat") && bot_supports(&jira, "team"));
        assert!(!bot_supports(&workday, "groupchat"));
    }
}

#[cfg(test)]
#[path = "store_content_net_tests.rs"]
mod net_tests;
