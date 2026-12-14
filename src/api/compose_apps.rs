//! Installed apps' compose actions: what Teams' "Actions and apps" ("+")
//! lists after its own items, and what picking one does (measured on winpc
//! 2026-11-20 in OST group test, and read from Teams' message extension
//! host):
//!
//! - **Which apps.** Your installed apps (the middle tier's
//!   aggregatedEntitlements) whose message extension
//!   (`inputExtensions` / `messageExtensions`) has a command for the compose
//!   box: a command's `context` holds "compose" (no context means compose
//!   and the command box). Teams shows them as 36 px rows (the 20 px app
//!   icon, the name) under its own items, most recently used first.
//! - **An action command** (`type` "action"):
//!   - with `fetchTask`, Teams asks the app's bot `composeExtension/fetchTask`
//!     `{commandId, commandContext: "compose", context: {theme}}` and opens
//!     the task module it answers (`task.value {url | card, width, height,
//!     title}`, e.g. Polls' Microsoft Forms page 600 x 600, Polly's
//!     authoring page);
//!   - else the command's own `taskInfo` (Praise, Clipchamp: their pages).
//!   - The page's submit goes back as `composeExtension/submitAction`
//!     `{commandId, commandContext: "compose", context: {theme}, data}`; the
//!     app answers with cards for the compose box (`composeExtension
//!     {type: "result", attachments}`), another task, or nothing (it posts
//!     itself).
//! - **A search command** (`type` "query"): Teams opens a panel in place of
//!   the menu (the 32 px icon and the name 14/700, a "Search here" box,
//!   then the results) and asks `composeExtension/query` `{commandId,
//!   parameters: [{name: "initialRun", value: "true"}], queryOptions:
//!   {count: 25, skip: 0}}` (then the typed text as the command's first
//!   parameter). Results are `attachments` with a `preview` (a hero or
//!   thumbnail card) shown in the list; picking one puts its card in the
//!   box. An error reads "Unable to reach app. Please try again."
//! - **Dynamic commands** (`fetchCommands`, Workflows, Updates): Teams asks
//!   `composeExtension/fetchCommands {commandContext: "Compose"}` and lists
//!   what comes back.
//! - Every call is `POST {chat service}/v1/agents/28:{bot}/invoke` with
//!   `{name, appId, value, imdisplayname, userAadToken, conversation: {id}}`.

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::client::TeamsClient;

/// A command's contexts (none listed: compose and the command box).
fn contexts(cmd: &Value) -> Vec<String> {
    // An empty list is the default too (1st Reporting's `context: []`).
    match cmd
        .get("context")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty())
    {
        Some(a) => a
            .iter()
            .filter_map(|x| x.as_str().map(|s| s.to_lowercase()))
            .collect(),
        None => vec!["compose".into(), "commandbox".into()],
    }
}

/// An app's compose entry from its definition: id, name, icon, bot and its
/// compose commands (None when it has none).
pub fn compose_entry(def: &Value) -> Option<Value> {
    let ext = def
        .get("inputExtensions")
        .or_else(|| def.get("messageExtensions"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())?;
    let bot = ext.get("botId").and_then(Value::as_str).unwrap_or_default();
    let commands: Vec<Value> = ext
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|c| contexts(c).iter().any(|x| x == "compose"))
        .map(|c| {
            json!({
                "id": c.get("id"), "type": c.get("type").and_then(Value::as_str).unwrap_or("query"),
                "title": c.get("title"), "description": c.get("description"),
                "initialRun": c.get("initialRun").and_then(Value::as_bool).unwrap_or(false),
                "fetchTask": c.get("fetchTask").and_then(Value::as_bool).unwrap_or(false),
                "taskInfo": c.get("taskInfo").cloned().unwrap_or(Value::Null),
                "parameters": c.get("parameters").cloned().unwrap_or(json!([])),
            })
        })
        .collect();
    // Teams lists an app only for its compose commands (Power Automate
    // Actions, with none, isn't in its menu).
    if bot.is_empty() || commands.is_empty() {
        return None;
    }
    // The search box's slash list shows only apps with a command for the
    // command box (Teams' powerbar).
    let command_box = ext
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|c| contexts(c).iter().any(|x| x == "commandbox"));
    Some(json!({
        "id": def.get("id"),
        "name": def.get("shortName").or_else(|| def.get("name")),
        "icon": super::tabs::https_only(def.get("largeImageUrl").or_else(|| def.get("smallImageUrl")).and_then(Value::as_str).unwrap_or_default()),
        "color": def.get("color").and_then(Value::as_str).unwrap_or_default(),
        "botId": bot,
        "commands": commands,
        "commandBox": command_box,
    }))
}

/// An app's message actions from its definition (Teams' More actions ▸,
/// TASK-0645): the message extension's action commands whose `context`
/// holds "message", as {id, name, icon, color, botId, commands: [{id,
/// title, description, fetchTask, taskInfo}]}; None when it has none.
pub fn message_entry(def: &Value) -> Option<Value> {
    let ext = def
        .get("inputExtensions")
        .or_else(|| def.get("messageExtensions"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())?;
    let bot = ext.get("botId").and_then(Value::as_str).unwrap_or_default();
    let commands: Vec<Value> = ext
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|c| {
            c.get("type")
                .and_then(Value::as_str)
                .is_some_and(|t| t.eq_ignore_ascii_case("action"))
        })
        .filter(|c| {
            c.get("context").and_then(Value::as_array).is_some_and(|a| {
                a.iter().any(|x| {
                    x.as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case("message"))
                })
            })
        })
        .map(|c| {
            json!({
                "id": c.get("id"), "type": "action",
                "title": c.get("title"), "description": c.get("description"),
                "fetchTask": c.get("fetchTask").and_then(Value::as_bool).unwrap_or(false),
                "taskInfo": c.get("taskInfo").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    if bot.is_empty() || commands.is_empty() {
        return None;
    }
    Some(json!({
        "id": def.get("id"),
        "name": def.get("shortName").or_else(|| def.get("name")),
        "icon": super::tabs::https_only(def.get("smallImageUrl").or_else(|| def.get("largeImageUrl")).and_then(Value::as_str).unwrap_or_default()),
        "color": def.get("color").and_then(Value::as_str).unwrap_or_default(),
        "botId": bot,
        "commands": commands,
    }))
}

/// Your installed apps' message actions in this conversation (More
/// actions ▸), the policy's blocked apps left out, most recently used
/// first.
pub async fn message_actions(client: &TeamsClient, conversation: &str) -> Result<Vec<Value>> {
    let ids = usable_ids(client, conversation).await?;
    let mut out = Vec::new();
    for chunk in ids.chunks(40) {
        let defs = super::app_details::definitions(client, chunk)
            .await
            .unwrap_or_default();
        out.extend(defs.iter().filter_map(message_entry));
    }
    let policy = crate::policy::current();
    out.retain(|a| policy.app_allowed(a["id"].as_str().unwrap_or_default(), false));
    let mru = super::tab_add::apps_usage(client).await;
    sort_recent(&mut out, &mru);
    Ok(out)
}

/// Teams' order for the picker's recent section (shared worker
/// `sortExtensibilityAppPickerCategory`, sort ["MRU", "Alphabetical"]):
/// by place in your apps' most-recently-used list (the middle tier's apps
/// usage, which Teams shares), the rest by name as JavaScript compares
/// strings (lodash `lt`: code units, case-sensitive).
pub fn sort_recent(apps: &mut [Value], mru: &[String]) {
    let pos = |a: &Value| {
        let id = a.get("id").and_then(Value::as_str).unwrap_or_default();
        mru.iter()
            .position(|m| m.eq_ignore_ascii_case(id))
            .unwrap_or(usize::MAX)
    };
    let name = |a: &Value| {
        a.get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .encode_utf16()
            .collect::<Vec<u16>>()
    };
    apps.sort_by(|a, b| pos(a).cmp(&pos(b)).then_with(|| name(a).cmp(&name(b))));
}

/// The apps you have here: yours, and the conversation's (Teams' `Be`:
/// a personal or in-context entitlement that is installed), lowercase ids.
async fn usable_ids(client: &TeamsClient, conversation: &str) -> Result<Vec<String>> {
    let ents = super::app_details::entitlements(client).await?;
    let mut ids: Vec<String> = ents
        .iter()
        .filter(|(_, st)| super::link_unfurl::installed_state(st))
        .map(|(id, _)| id.to_lowercase())
        .collect();
    if conversation.ends_with("@thread.v2") || conversation.ends_with("@unq.gbl.spaces") {
        for (id, st) in super::store_content::chat_apps(client, conversation)
            .await
            .unwrap_or_default()
        {
            if super::link_unfurl::installed_state(&st) && !ids.contains(&id.to_lowercase()) {
                ids.push(id.to_lowercase());
            }
        }
    }
    ids.sort();
    Ok(ids)
}

/// Your apps with compose commands here (yours and the conversation's),
/// most recently used first (then by name), as Teams' "+" lists them.
pub async fn installed(client: &TeamsClient, conversation: &str) -> Result<Vec<Value>> {
    let ids = usable_ids(client, conversation).await?;
    let mut out = Vec::new();
    for chunk in ids.chunks(40) {
        let defs = super::app_details::definitions(client, chunk)
            .await
            .unwrap_or_default();
        out.extend(defs.iter().filter_map(compose_entry));
    }
    // Apps the organization's policy blocks aren't offered.
    let policy = crate::policy::current();
    out.retain(|a| policy.app_allowed(a["id"].as_str().unwrap_or_default(), false));
    let mru = super::tab_add::apps_usage(client).await;
    sort_recent(&mut out, &mru);
    Ok(out)
}

/// How many store apps Teams' "Add a new app" shows.
const SUGGESTED: usize = 10;

/// Teams' "Add a new app" (the picker's suggested section): Store apps
/// (collection `app:co:all`) whose message extension has compose commands
/// and that you haven't installed, sorted AISuggested / TenantAppRanking /
/// Alphabetical (by name here), the first ten; each with its Store rating
/// and agent mark, short description, and Privacy / Terms of use links.
pub async fn suggested(client: &TeamsClient, conversation: &str) -> Result<Vec<Value>> {
    let catalog = super::app_details::catalog(client).await?;
    let have = usable_ids(client, conversation).await.unwrap_or_default();
    let ranked = super::store_content::ranked(client, &["all".to_string()])
        .await
        .unwrap_or_default();
    let by_id: std::collections::HashMap<String, &super::store_content::Ranked> = ranked
        .values()
        .flatten()
        .map(|r| (r.id.to_lowercase(), r))
        .collect();
    // Every rated app's rating (the Store's ranked lists don't name them all).
    let ratings = super::app_details::all_ratings(client)
        .await
        .unwrap_or_default();
    let mut apps: Vec<(Vec<u16>, Value)> = catalog
        .iter()
        .filter(|d| {
            let id = d.get("id").and_then(Value::as_str).unwrap_or_default().to_lowercase();
            !have.contains(&id) && crate::policy::current().app_allowed(&id, false)
        })
        .filter_map(|d| {
            compose_entry(d)?;
            let id = d.get("id").and_then(Value::as_str).unwrap_or_default().to_lowercase();
            let mut app = super::store_content::store_app(d, by_id.get(&id).copied());
            if app.count == 0
                && let Some(r) = ratings.get(&id)
            {
                app.count = r.get("count").and_then(Value::as_u64).unwrap_or(0);
                app.average = r.get("average").and_then(Value::as_f64).unwrap_or(0.0);
                app.average_text = format!("{:.1}", app.average);
                app.count_text = super::app_details::compact(app.count);
            }
            let s = |k: &str| d.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
            let v = json!({
                "id": app.id, "name": app.name, "short": app.short, "icon": app.icon,
                "average": app.average, "count": app.count, "averageText": app.average_text, "countText": app.count_text,
                "agent": app.agent,
                "privacy": super::tabs::https_only(&s("privacyUrl")), "terms": super::tabs::https_only(&s("termsOfUseUrl")),
            });
            Some((app.name.encode_utf16().collect(), v))
        })
        .collect();
    apps.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(apps.into_iter().take(SUGGESTED).map(|(_, v)| v).collect())
}

/// Your use of an app, kept where Teams keeps it (the middle tier's apps
/// usage: the app first in `appsMru` with the time, and in `apps`), so the
/// order is the same in Teams.
pub async fn record_usage(client: &TeamsClient, app_id: &str) -> Result<()> {
    let (base, token) = super::tabs::middle_tier(client).await?;
    let url = format!("{base}/beta/users/apps/usage");
    let v: Value = client
        .http()
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let mut usage = v
        .get("value")
        .filter(|x| x.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    let now = crate::clock::now_iso_ms();
    bump_usage(&mut usage, app_id, &now);
    client
        .http()
        .post(&url)
        .bearer_auth(&token)
        .json(&usage)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

/// `usage` with `app_id` used at `now`: first in `appsMru` (with its time)
/// and in `apps`, the lists kept to Teams' sizes (apps 300, appsMru 150,
/// appActions / appCommands / appScenes 75).
pub fn bump_usage(usage: &mut Value, app_id: &str, now: &str) {
    if !usage.is_object() {
        *usage = json!({});
    }
    let list = |u: &mut Value, k: &str| -> Vec<Value> {
        u.get(k)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    let mut mru = list(usage, "appsMru");
    mru.retain(|e| {
        !e.get("appId")
            .and_then(Value::as_str)
            .is_some_and(|a| a.eq_ignore_ascii_case(app_id))
    });
    mru.insert(0, json!({ "appId": app_id, "lastUsedTimeStamp": now }));
    mru.truncate(150);
    let mut apps = list(usage, "apps");
    apps.retain(|e| !e.as_str().is_some_and(|a| a.eq_ignore_ascii_case(app_id)));
    apps.insert(0, json!(app_id));
    apps.truncate(300);
    usage["appsMru"] = json!(mru);
    usage["apps"] = json!(apps);
    for (k, n) in [("appActions", 75), ("appCommands", 75), ("appScenes", 75)] {
        let mut l = list(usage, k);
        l.truncate(n);
        usage[k] = json!(l);
    }
}

/// The message actions you used, most recent first, as keys of Teams'
/// usage sort (944309 `l`): `appId/actionId` for an app's action, the bare
/// id for Teams' own ("share-to-outlook", "unread", …), from the apps
/// usage's `appActions` (an LRU list Teams writes on every menu click).
pub fn action_usage_keys(usage: &Value) -> Vec<String> {
    usage
        .get("appActions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let action = e.get("actionId").and_then(Value::as_str)?;
            Some(match e.get("appId").and_then(Value::as_str) {
                Some(app) if !app.is_empty() => format!("{app}/{action}"),
                _ => action.to_string(),
            })
        })
        .collect()
}

/// Your message actions' usage (the middle tier's apps usage, shared with
/// Teams): the keys of [`action_usage_keys`].
pub async fn action_usage(client: &TeamsClient) -> Result<Vec<String>> {
    let (base, token) = super::tabs::middle_tier(client).await?;
    let v: Value = client
        .http()
        .get(format!("{base}/beta/users/apps/usage"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(action_usage_keys(v.get("value").unwrap_or(&Value::Null)))
}

/// `usage` with Teams' own message action `action_id` used now: first in
/// `appActions` as `{"actionId": …}` (Teams' entry for its own actions),
/// once, the list kept to 75.
pub fn bump_action(usage: &mut Value, action_id: &str) {
    if !usage.is_object() {
        *usage = json!({});
    }
    let mut list: Vec<Value> = usage
        .get("appActions")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    list.retain(|e| {
        !(e.get("actionId").and_then(Value::as_str) == Some(action_id)
            && e.get("appId")
                .and_then(Value::as_str)
                .is_none_or(str::is_empty))
    });
    list.insert(0, json!({ "actionId": action_id }));
    list.truncate(75);
    usage["appActions"] = json!(list);
}

/// Record a click on one of Teams' own message actions where Teams keeps
/// it (recordAppActionUsage → the apps usage's `appActions`), so the
/// menus order their secondary items the same in OST and Teams.
pub async fn record_action_usage(client: &TeamsClient, action_id: &str) -> Result<()> {
    let (base, token) = super::tabs::middle_tier(client).await?;
    let url = format!("{base}/beta/users/apps/usage");
    let v: Value = client
        .http()
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let mut usage = v
        .get("value")
        .filter(|x| x.is_object())
        .cloned()
        .unwrap_or_else(|| json!({}));
    bump_action(&mut usage, action_id);
    client
        .http()
        .post(&url)
        .bearer_auth(&token)
        .json(&usage)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

/// A bot is addressed by its id only (no `28:` in the path).
fn plain_bot(bot: &str) -> bool {
    !bot.is_empty() && bot.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// The invoke body Teams sends for a compose action.
pub fn invoke_body(
    name: &str,
    app_id: &str,
    value: Value,
    conversation: &str,
    display_name: &str,
    aad_token: &str,
) -> Value {
    json!({
        "name": name,
        "appId": app_id,
        "value": value,
        "imdisplayname": display_name,
        "userAadToken": aad_token,
        "conversation": { "id": conversation },
    })
}

/// The value of each compose invoke, as Teams sends it.
pub fn value_for(kind: &str, command: &str, args: &Value) -> Value {
    match kind {
        // (A message action: commandContext "message" with the message as
        // `messagePayload`.)
        "fetchTask" => {
            let mut v = json!({ "commandId": command, "commandContext": "compose", "context": { "theme": "default" } });
            with_message(&mut v, args);
            v
        }
        "submitAction" => {
            let mut v = json!({ "commandId": command, "commandContext": "compose", "context": { "theme": "default" }, "data": args.get("data").cloned().unwrap_or(Value::Null) });
            with_message(&mut v, args);
            v
        }
        "query" => {
            let text = args.get("text").and_then(Value::as_str).unwrap_or_default();
            let param = args
                .get("parameter")
                .and_then(Value::as_str)
                .unwrap_or("query");
            let skip = args.get("skip").and_then(Value::as_u64).unwrap_or(0);
            let parameters = if text.is_empty() {
                json!([{ "name": "initialRun", "value": "true" }])
            } else {
                json!([{ "name": param, "value": text }])
            };
            json!({ "commandId": command, "parameters": parameters, "queryOptions": { "count": 25, "skip": skip } })
        }
        // A bot's configuration (Teams' botConfig and submitBotConfig
        // resolvers, Teams 26304): `{context: {theme}}`, then the page's
        // answer as `data`.
        "configFetch" => json!({ "context": { "theme": "default" } }),
        "configSubmit" => {
            json!({ "data": args.get("data").cloned().unwrap_or(Value::Null), "context": { "theme": "default" } })
        }
        _ => json!({ "commandContext": "Compose" }),
    }
}

/// A message action's invoke: the message it was picked on, as Teams' bot
/// framework sends it (`commandContext` "message", `messagePayload` {id,
/// replyToId, createdDateTime, messageType, importance, from: {user: {id,
/// displayName}}, body: {contentType: "html", content}}).
fn with_message(v: &mut Value, args: &Value) {
    let Some(m) = args.get("message").filter(|m| m.is_object()) else {
        return;
    };
    let s = |k: &str| m.get(k).and_then(Value::as_str).unwrap_or_default();
    v["commandContext"] = json!("message");
    v["messagePayload"] = json!({
        "id": s("id"),
        "replyToId": if s("root_id").is_empty() { Value::Null } else { json!(s("root_id")) },
        "createdDateTime": s("time"),
        "messageType": "message",
        "importance": if s("importance").is_empty() { "normal" } else { s("importance") },
        "from": { "user": { "id": s("sender_mri"), "displayName": s("sender") } },
        "body": { "contentType": "html", "content": s("html") },
    });
}

/// The invoke's name for each kind: a bot's configuration is
/// `config/fetch` and `config/submit`, a compose action
/// `composeExtension/{kind}`.
pub fn invoke_name(kind: &str) -> String {
    match kind {
        "configFetch" => "config/fetch".to_string(),
        "configSubmit" => "config/submit".to_string(),
        _ => format!("composeExtension/{kind}"),
    }
}

/// Ask the app's bot (fetchTask, submitAction, query or fetchCommands), or
/// for its configuration (configFetch, configSubmit: Teams' bot Settings,
/// TASK-0436).
pub async fn invoke(
    client: &TeamsClient,
    bot: &str,
    app_id: &str,
    kind: &str,
    command: &str,
    args: &Value,
    conversation: &str,
) -> Result<Value> {
    anyhow::ensure!(plain_bot(bot), "Not an app");
    anyhow::ensure!(
        crate::policy::current().app_allowed(app_id, false),
        "This app is blocked by your organization"
    );
    anyhow::ensure!(
        matches!(
            kind,
            "fetchTask"
                | "submitAction"
                | "query"
                | "fetchCommands"
                | "configFetch"
                | "configSubmit"
        ),
        "Not a compose action"
    );
    let token = crate::auth::oauth::access_token_for("https://api.spaces.skype.com/.default")
        .await
        .unwrap_or_default();
    let display = client.display_name().unwrap_or_default();
    let endpoint = format!("{}/v1/agents/28:{}/invoke", client.chat_service_url(), bot);
    let body = invoke_body(
        &invoke_name(kind),
        app_id,
        value_for(kind, command, args),
        conversation,
        &display,
        &token,
    );
    let resp = client
        .chat_request_with(
            reqwest::Method::POST,
            &endpoint,
            &body,
            &[("content-type", "application/json")],
        )
        .await
        .context("Unable to reach app. Please try again.")?;
    let text = resp.text().await.unwrap_or_default();
    let reply: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    tracing::info!(
        "compose app {kind}: answered {}",
        if reply.get("errorCode").is_some() {
            "an error"
        } else {
            "ok"
        }
    );
    Ok(reply)
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn an_empty_context_is_compose() {
        // 1st Reporting's search command lists `context: []`.
        let def = json!({ "id": "a", "name": "1st Reporting ", "inputExtensions": [{ "botId": "b-1", "commands": [{ "id": "findReport", "context": [], "title": "Find" }] }] });
        assert_eq!(
            compose_entry(&def).unwrap()["commands"][0]["id"],
            "findReport"
        );
    }

    #[test]
    fn message_actions_are_action_commands_for_messages() {
        let def = json!({ "id": "a", "name": "Tasks", "inputExtensions": [{ "botId": "b-1", "commands": [
            { "id": "addTask", "type": "Action", "context": ["Message"], "title": "Create task", "fetchTask": true },
            { "id": "find", "type": "query", "context": ["compose", "message"], "title": "Find" },
            { "id": "new", "type": "action", "context": ["compose"], "title": "New" }] }] });
        let e = message_entry(&def).unwrap();
        assert_eq!(e["commands"].as_array().unwrap().len(), 1);
        assert_eq!(e["commands"][0]["id"], "addTask");
        let none = json!({ "id": "c", "inputExtensions": [{ "botId": "b-2", "commands": [{ "id": "x", "type": "action" }] }] });
        assert!(message_entry(&none).is_none());
        // The message goes with the invoke.
        let m = json!({ "id": "17", "time": "2026-12-09T10:00:00Z", "sender": "Ann", "sender_mri": "8:orgid:a", "html": "<p>hi</p>" });
        let v = value_for("fetchTask", "addTask", &json!({ "message": m }));
        assert_eq!(v["commandContext"], "message");
        assert_eq!(v["messagePayload"]["id"], "17");
        assert_eq!(v["messagePayload"]["body"]["content"], "<p>hi</p>");
        assert_eq!(v["messagePayload"]["from"]["user"]["displayName"], "Ann");
        assert_eq!(
            value_for("fetchTask", "x", &json!({}))["commandContext"],
            "compose"
        );
    }

    #[test]
    fn recent_apps_in_teams_order() {
        let mut apps = vec![
            json!({"id": "p", "name": "Polly"}),
            json!({"id": "c", "name": "Clipchamp"}),
            json!({"id": "w", "name": "Workflows"}),
            json!({"id": "v", "name": "Viva Learning"}),
            json!({"id": "b", "name": "Power BI"}),
        ];
        // never used: by name
        sort_recent(&mut apps, &[]);
        let names = |a: &[Value]| {
            a.iter()
                .map(|x| x["name"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(&apps),
            [
                "Clipchamp",
                "Polly",
                "Power BI",
                "Viva Learning",
                "Workflows"
            ]
        );
        // used ones first, newest first
        sort_recent(&mut apps, &["W".into(), "p".into()]);
        assert_eq!(
            names(&apps),
            [
                "Workflows",
                "Polly",
                "Clipchamp",
                "Power BI",
                "Viva Learning"
            ]
        );
    }

    #[test]
    fn action_usage_is_teams_lru() {
        // ost-test1's apps usage on 2026-11-30 (Share to Outlook used last).
        let mut u = json!({"appActions": [{"actionId": "share-to-outlook"}, {"actionId": "delete"}, {"actionId": "report-a-concern"}, {"appId": "app1", "actionId": "doit"}], "apps": ["a"]});
        assert_eq!(
            action_usage_keys(&u),
            [
                "share-to-outlook",
                "delete",
                "report-a-concern",
                "app1/doit"
            ]
        );
        bump_action(&mut u, "unread");
        bump_action(&mut u, "delete");
        assert_eq!(
            action_usage_keys(&u),
            [
                "delete",
                "unread",
                "share-to-outlook",
                "report-a-concern",
                "app1/doit"
            ]
        );
        assert_eq!(u["appActions"][0], json!({"actionId": "delete"}));
        // An app's action of the same name is a different entry.
        bump_action(&mut u, "doit");
        assert_eq!(action_usage_keys(&u).len(), 6);
        assert_eq!(u["apps"], json!(["a"]));
        let mut many = json!({"appActions": (0..80).map(|k| json!({"actionId": k.to_string()})).collect::<Vec<_>>()});
        bump_action(&mut many, "x");
        assert_eq!(many["appActions"].as_array().unwrap().len(), 75);
        let mut empty = Value::Null;
        bump_action(&mut empty, "save");
        assert_eq!(action_usage_keys(&empty), ["save"]);
    }

    #[test]
    fn usage_puts_the_app_first() {
        let mut u = json!({"apps": ["a", "b"], "appsMru": [{"appId": "a", "lastUsedTimeStamp": "t1"}, {"appId": "b", "lastUsedTimeStamp": "t0"}], "appActions": [], "appCommands": [], "appScenes": []});
        bump_usage(&mut u, "B", "t2");
        assert_eq!(u["apps"], json!(["B", "a"]));
        assert_eq!(
            u["appsMru"][0],
            json!({"appId": "B", "lastUsedTimeStamp": "t2"})
        );
        assert_eq!(u["appsMru"].as_array().unwrap().len(), 2);
        let mut empty = Value::Null;
        bump_usage(&mut empty, "x", "t");
        assert_eq!(empty["appsMru"][0]["appId"], "x");
    }

    #[test]
    fn lists_compose_commands_only() {
        let def = json!({ "id": "a", "name": "Polls", "smallImageUrl": "https://x/i.png", "inputExtensions": [{ "botId": "b-1",
            "commands": [ { "id": "collectFormData", "type": "action", "fetchTask": true, "context": ["compose", "commandBox"] },
                          { "id": "msg", "type": "action", "context": ["message"] },
                          { "id": "search", "type": "query" } ] }] });
        let e = compose_entry(&def).unwrap();
        let ids: Vec<&str> = e["commands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["collectFormData", "search"]);
        assert_eq!(e["botId"], "b-1");
        assert!(compose_entry(&json!({ "id": "x", "inputExtensions": [{ "botId": "b", "commands": [{ "id": "m", "context": ["message"] }] }] })).is_none());
    }

    #[test]
    fn asks_as_teams() {
        // Captured 2026-11-20 (Polls, Power BI).
        assert_eq!(
            value_for("fetchTask", "collectFormData", &json!({})),
            json!({"commandId":"collectFormData","commandContext":"compose","context":{"theme":"default"}})
        );
        assert_eq!(
            value_for("query", "search", &json!({})),
            json!({"commandId":"search","parameters":[{"name":"initialRun","value":"true"}],"queryOptions":{"count":25,"skip":0}})
        );
        assert_eq!(
            value_for(
                "query",
                "search",
                &json!({"text": "q", "parameter": "searchQuery"})
            )["parameters"],
            json!([{"name":"searchQuery","value":"q"}])
        );
        assert_eq!(
            value_for("fetchCommands", "", &json!({})),
            json!({"commandContext":"Compose"})
        );
        let b = invoke_body(
            "composeExtension/fetchTask",
            "app",
            json!({}),
            "19:x@thread.v2",
            "OST Test 1",
            "t",
        );
        assert_eq!(b["conversation"]["id"], "19:x@thread.v2");
    }

    #[test]
    fn a_bots_settings_ask_as_teams() {
        // Teams 26304's botConfig / submitBotConfig resolvers (TASK-0436).
        assert_eq!(invoke_name("configFetch"), "config/fetch");
        assert_eq!(invoke_name("configSubmit"), "config/submit");
        assert_eq!(invoke_name("fetchTask"), "composeExtension/fetchTask");
        assert_eq!(
            value_for("configFetch", "", &json!({})),
            json!({"context":{"theme":"default"}})
        );
        assert_eq!(
            value_for("configSubmit", "", &json!({"data": {"channel": "x"}})),
            json!({"data":{"channel":"x"},"context":{"theme":"default"}})
        );
    }
}

#[cfg(test)]
#[path = "compose_apps_net_tests.rs"]
mod net_tests;
