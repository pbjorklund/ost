//! The Store's requests against the local test server (test_support):
//! what is asked of the CDN, the middle tier and the rank service, and how
//! the answers become the Store's pages, its in-context Store and the
//! apps' management.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::*;
use crate::test_support::{MockServer, Reply, signed_in_config};

const MT: &str = "https://teams.microsoft.com/api/mt/amer";
const DOC: &str =
    "https://res.cdn.office.net/teamsappdata/evergreen-assets/storecontent/apps/storev2.json";
const HIDDEN: &str = "5ae80e49-7ada-461a-a6bd-c5df2e0cdb06";

/// A signed-in work account with its licence known (so the Store's doc
/// path needs no authz exchange) and middle-tier tokens minted.
fn sign_in(server: &MockServer) -> TeamsClient {
    let mut cfg = signed_in_config();
    cfg.set_license_details(json!({"isTeamsSmb": false, "eduLicenseSkuAndCategory": ""}));
    server.mint_tokens();
    server.sign_in_with(cfg)
}

fn bot(id: &str, name: &str, scopes: &[&str]) -> Value {
    json!({
        "id": id,
        "name": name,
        "developerName": "Contoso",
        "shortDescription": format!("{name} helps"),
        "largeImageUrl": format!("https://cdn.example/{id}.png"),
        "bots": [{ "id": format!("b-{id}"), "scopes": scopes }],
    })
}

/// The catalog every test here serves (it is kept for the session).
fn catalog() -> Vec<Value> {
    let mut v: Vec<Value> = (1..=7)
        .map(|i| {
            bot(
                &format!("bot{i}"),
                &format!("Bot {i}"),
                &["groupChat", "team"],
            )
        })
        .collect();
    v.push(bot("agent1", "Agent One", &["team", "groupChat"]));
    v.push(bot("teambot", "Team Bot", &["team"]));
    v.push(bot(HIDDEN, "Hidden", &["groupChat", "team"]));
    v.push(
        json!({"id": "personal1", "name": "Personal", "staticTabs": [{"scopes": ["personal"]}]}),
    );
    v.push(json!({
        "id": "tab1",
        "name": "Tab App",
        "largeImageUrl": "file:///t.png",
        "configurableTabs": [{
            "scopes": ["team", "groupChat"],
            "context": ["channelTab"],
            "configurationUrl": "https://tab.example/config?team={teamId}",
        }],
    }));
    v
}

/// The catalog in two pages, as the middle tier pages it.
fn serve_catalog(server: &MockServer) {
    let all = catalog();
    let (first, rest) = all.split_at(5);
    let (first, rest) = (first.to_vec(), rest.to_vec());
    server.on(
        "GET",
        &format!("{MT}/beta/users/apps/definitionsv2"),
        move |req| match req.header("x-ms-continuation") {
            None => Reply::json(
                200,
                json!({"value": {"appDefinitions": first, "continuationToken": "page2"}}),
            ),
            Some(_) => Reply::json(
                200,
                json!({"value": {"appDefinitions": rest, "continuationToken": ""}}),
            ),
        },
    );
}

/// The ranked lists: Popular has the agent (rated) and Bot 2, Microsoft
/// has Bot 3.
fn serve_ranked(server: &MockServer) {
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/store"),
        200,
        json!({"appCategoriesDictionary": {
            "popularApps": {"apps": [
                {"id": "agent1", "metaCapabilities": ["CopilotPlugins"], "rating": {"average": 4.06, "count": 73512}},
                {"id": "bot2", "rating": {"average": 3.0, "count": 12}},
                {"rating": {"average": 5.0}}
            ]},
            "Microsoft": {"apps": [{"id": "bot3"}]}
        }}),
    );
}

fn serve_entitlements(server: &MockServer, ents: Value) {
    server.json(
        "POST",
        &format!("{MT}/beta/users/apps/aggregatedEntitlements"),
        200,
        json!({"value": {"userEntitlements": {"me": ents}}}),
    );
}

/// The store content doc: a bots collection on the feed (twelve items,
/// one twice) and a category group.
fn doc() -> Value {
    let mut items: Vec<Value> = (1..=7).map(|i| json!({"id": format!("bot{i}")})).collect();
    for id in [HIDDEN, "personal1", "bot1", "teambot", "tab1"] {
        items.push(json!({ "id": id }));
    }
    json!({"collectionsList": [
        {"id": "abcbot1", "title": "Bots for chats", "isInFeed": true, "feedOrder": 35,
         "description": "Picked bots", "itemsList": items},
        {"id": "popularapps", "isHidden": true, "itemsList": [{"id": "popularapps"}]},
        {"id": "group1", "title": "A group", "navSection": "category", "itemsList": [
            {"id": "abcbot1", "type": "childCollectionId"},
            {"id": "popularapps", "type": "childCollectionId"},
            {"id": "missing", "type": "childCollectionId"}
        ]}
    ]})
}

fn serve_store(server: &MockServer) {
    server.json("GET", DOC, 200, doc());
    serve_ranked(server);
    serve_catalog(server);
}

fn names(apps: &[StoreApp]) -> Vec<&str> {
    apps.iter().map(|a| a.name.as_str()).collect()
}

fn mt(path: &str) -> String {
    format!("{MT}{path}")
}

#[tokio::test]
async fn the_in_context_store_offers_group_chat_bots_not_already_in_the_chat() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_store(&server);
    let apps = vec![
        ("bot1".to_string(), "Installed".to_string()),
        ("bot2".to_string(), "PreConsented".to_string()),
        ("teambot".to_string(), "Installed".to_string()),
        ("unknown".to_string(), "Installed".to_string()),
    ];
    let got = in_context(&client, false, &apps).await.unwrap();

    // The grid: the chat's installed bots that work in a group chat.
    assert_eq!(names(&got.installed), ["Bot 1"]);
    // Agents (the ranked catalog's copilot apps, one is enough) and the
    // bots collection (six apps are needed: Bot 1 is in the chat, the
    // hidden app and a personal app aren't offered); Popular (two apps) and
    // Microsoft (one) are too short.
    let ids: Vec<&str> = got.collections.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["copilotplugins", "abcbot1"]);
    assert_eq!(got.collections[0].title, "Agents");
    let agent = &got.collections[0].apps[0];
    assert_eq!(agent.name, "Agent One");
    assert!(agent.agent);
    assert_eq!(
        (agent.average_text.as_str(), agent.count_text.as_str()),
        ("4.1", "73.5K")
    );
    assert!(agent.features.contains(&"CopilotPlugin"));
    assert_eq!(
        names(&got.collections[1].apps),
        ["Bot 2", "Bot 3", "Bot 4", "Bot 5", "Bot 6", "Bot 7"]
    );

    // The doc comes from the CDN under this licence's path.
    let docs = server.requests_to(DOC);
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].query("v").as_deref(), Some("2"));
    assert!(
        docs[0]
            .query("ts")
            .is_some_and(|t| t.parse::<u64>().is_ok())
    );
    // The ranked lists for Popular and the chosen collections' categories
    // (not the copilot ones), as Teams' store data request.
    let store = server.requests_to(&mt("/beta/users/apps/store"));
    assert_eq!(store.len(), 1);
    let body = store[0].json();
    assert_eq!(
        body["appCategories"],
        json!([
            "popularApps",
            "tenantApps",
            "suggestedApps",
            "productivity",
            "microsoft",
            "education"
        ])
    );
    assert_eq!(body["defaultAppsSortType"], "RankedByLocale");
    assert_eq!(body["appsStoreOptions"]["includeSubscriptionApps"], true);
    assert_eq!(body["appsStoreOptions"]["includePreinstalledApps"], false);
    assert_eq!(body["appsStoreOptions"]["includePluginsForCopilot"], true);
    assert_eq!(
        store[0].header("x-ms-client-caller"),
        Some("StoreAppsStoreDataSync")
    );
    assert_eq!(store[0].header("x-client-ui-language"), Some("en-us"));
    assert!(
        store[0]
            .header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
}

#[tokio::test]
async fn the_channel_store_grid_lists_team_bots() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_store(&server);
    let apps = vec![
        ("TEAMBOT".to_string(), "Installed".to_string()),
        ("bot3".to_string(), "Installed".to_string()),
        ("bot4".to_string(), "Installed".to_string()),
    ];
    let got = in_context(&client, true, &apps).await.unwrap();
    assert_eq!(names(&got.installed), ["Bot 3", "Bot 4", "Team Bot"]);
    // Bots 3 and 4 are in the channel's team, so the bots collection is
    // one short.
    let ids: Vec<&str> = got.collections.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(ids, ["copilotplugins"]);
}

#[tokio::test]
async fn the_store_home_shows_its_feed_in_teams_order_with_your_apps_checked() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_store(&server);
    serve_entitlements(
        &server,
        json!([{"id": "BOT2", "state": "InstalledAndPermanent"}, {"id": "bot3", "state": "NotInstalled"}]),
    );
    let home = store_home(&client).await.unwrap();

    let feed: Vec<(&str, &str, usize)> = home
        .feed
        .iter()
        .map(|f| (f.id.as_str(), f.title.as_str(), f.apps.len()))
        .collect();
    assert_eq!(
        feed,
        [
            ("popularapps", "Popular on Teams", 2),
            ("abcbot1", "Bots for chats", 9),
            ("microsoft", "Built by Microsoft", 1),
        ]
    );
    assert_eq!(
        home.feed[0].description,
        "Added and used the most on Microsoft Teams"
    );
    let popular = &home.feed[0].apps;
    assert_eq!(names(popular), ["Agent One", "Bot 2"]);
    assert!(popular[1].installed && !popular[0].installed);
    assert_eq!(popular[1].average_text, "3.0");
    assert_eq!(popular[1].icon, "https://cdn.example/bot2.png");
    // Nine apps at most, in the collection's order, without repeats.
    assert_eq!(names(&home.feed[1].apps)[..3], ["Bot 1", "Bot 2", "Bot 3"]);
    assert!(!home.feed[2].apps[0].installed);
    // The menus: the burnt-in featured collections and the doc's category.
    assert!(
        home.featured
            .iter()
            .flatten()
            .any(|n| n.title == "Popular on Teams")
    );
    assert_eq!(
        home.categories
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        ["group1"]
    );

    let body = server.requests_to(&mt("/beta/users/apps/store"))[0].json();
    assert_eq!(
        body["appCategories"],
        json!([
            "popularApps",
            "adminPreInstalledApps",
            "frequentCollaboratorsApps",
            "suggestedApps",
            "tenantApps",
            "microsoft",
            "education",
            "productivity"
        ])
    );
    let ents = server.requests_to(&mt("/beta/users/apps/aggregatedEntitlements"));
    assert_eq!(ents[0].query("appbarview").as_deref(), Some("userpinned"));
    assert_eq!(ents[0].json(), json!([]));
}

#[tokio::test]
async fn a_store_page_lists_a_collection_or_a_groups_collections() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_store(&server);
    // Your apps can't be read: nothing is checked.
    server.json(
        "POST",
        &mt("/beta/users/apps/aggregatedEntitlements"),
        500,
        json!({}),
    );

    let page = store_page(&client, "abcbot1").await.unwrap();
    assert_eq!(page.title, "Bots for chats");
    assert_eq!(page.description, "Picked bots");
    assert_eq!(page.apps.len(), 11);
    assert!(page.sections.is_empty());
    assert!(page.apps.iter().all(|a| !a.installed));
    // Its configurable tab's page as written, and no insecure icon.
    let tab = page.apps.iter().find(|a| a.id == "tab1").unwrap();
    assert_eq!(tab.config_url, "https://tab.example/config?team={teamId}");
    assert_eq!(tab.icon, "");

    let group = store_page(&client, "group1").await.unwrap();
    assert!(group.apps.is_empty());
    let sections: Vec<(&str, usize)> = group
        .sections
        .iter()
        .map(|s| (s.id.as_str(), s.apps.len()))
        .collect();
    assert_eq!(sections, [("abcbot1", 9), ("popularapps", 2)]);

    let err = store_page(&client, "nope").await.unwrap_err();
    assert_eq!(err.to_string(), "No such collection");
}

#[tokio::test]
async fn store_requests_fail_with_what_failed() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json("GET", DOC, 503, json!({}));
    let err = store_home(&client).await.unwrap_err();
    assert_eq!(err.to_string(), "Store content");

    server.json("GET", DOC, 200, doc());
    server.json("POST", &mt("/beta/users/apps/store"), 429, json!({}));
    let err = store_page(&client, "abcbot1").await.unwrap_err();
    assert_eq!(err.to_string(), "Store data");
    let err = ranked(&client, &["popularApps".into()]).await.unwrap_err();
    assert_eq!(err.to_string(), "Store data");
}

#[tokio::test]
async fn without_a_middle_tier_nothing_is_asked() {
    let server = MockServer::start();
    server.mint_tokens();
    let mut cfg = signed_in_config();
    cfg.set_region_gtms(json!({"chatService": "https://amer.ng.msg.teams.microsoft.com"}));
    let client = server.sign_in_with(cfg);
    let none = "No Teams middle-tier endpoint";
    let msg = |r: Result<()>| r.unwrap_err().to_string();
    assert_eq!(msg(ranked(&client, &[]).await.map(drop)), none);
    assert_eq!(msg(search_store(&client, "x").await.map(drop)), none);
    assert_eq!(
        msg(
            search_in_context(&client, "x", IcKind::TabChat, &HashSet::new())
                .await
                .map(drop)
        ),
        none
    );
    assert_eq!(msg(add_app(&client, "bot1", None).await.map(drop)), none);
    assert_eq!(
        msg(remove_from_chat(&client, "19:a@thread.v2", "x").await),
        none
    );
    assert_eq!(
        msg(remove_from_team(&client, "19:a@thread.tacv2", "x").await),
        none
    );
    assert_eq!(
        msg(chat_apps(&client, "19:a@thread.v2").await.map(drop)),
        none
    );
    assert_eq!(
        msg(channel_apps(&client, "19:a@thread.tacv2").await.map(drop)),
        none
    );
    assert_eq!(
        msg(team_apps(&client, "19:a@thread.tacv2").await.map(drop)),
        none
    );
    assert_eq!(
        msg(
            teams_entitled_definitions(&client, &["19:a@thread.tacv2".into()])
                .await
                .map(drop)
        ),
        none
    );
    assert_eq!(
        msg(mention_bots(&client, "19:nomt@thread.tacv2")
            .await
            .map(drop)),
        none
    );
    assert_eq!(
        msg(
            create_outgoing_webhook(&client, "19:a@thread.tacv2", "n", "d", "https://h", None)
                .await
        ),
        none
    );
    assert!(
        server
            .requests()
            .iter()
            .all(|r| !r.url.contains("/api/mt/"))
    );
}

#[tokio::test]
async fn the_rank_service_is_asked_only_when_teams_ranks_collection_items() {
    let server = MockServer::start();
    let client = sign_in(&server);
    // (enableStoreAppsContentCollectionsItemsRank is off by default.)
    let input: HashMap<String, Vec<String>> =
        [("abcbot1".to_string(), vec!["a".to_string()])].into();
    assert!(items_rank(&client, &input).await.is_empty());
    assert!(items_rank(&client, &HashMap::new()).await.is_empty());
    assert!(server.requests().is_empty());
}

#[tokio::test]
async fn store_search_keeps_the_catalogs_apps_in_the_services_order() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_ranked(&server);
    serve_catalog(&server);
    server.json(
        "POST",
        &mt("/beta/users/apps/search"),
        200,
        json!({"results": [{"appId": "BOT2"}, {"id": "agent1"}, {"appId": "not-in-catalog"}, {"other": 1}]}),
    );
    let got = search_store(&client, "bo t").await.unwrap();
    assert_eq!(names(&got), ["Bot 2", "Agent One"]);
    assert_eq!(got[0].count, 12);
    assert!(got[1].agent);

    let search = server.requests_to(&mt("/beta/users/apps/search"));
    assert_eq!(
        search[0].json(),
        json!({"searchQuery": "bo t", "includeOpenAiPlugins": true, "includeSharedApps": true})
    );
    assert_eq!(
        search[0].header("x-ms-client-caller"),
        Some("SearchStoreAppsJob")
    );

    server.json("POST", &mt("/beta/users/apps/search"), 500, json!({}));
    assert_eq!(
        search_store(&client, "x").await.unwrap_err().to_string(),
        "Store search"
    );
}

#[tokio::test]
async fn agent_search_offers_bots_for_the_conversation_not_in_it() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_catalog(&server);
    // The ranked catalog fails: the results come without ratings.
    server.json("POST", &mt("/beta/users/apps/store"), 500, json!({}));
    server.json(
        "POST",
        &mt("/beta/users/apps/search"),
        200,
        json!({"results": [{"appId": "bot2"}, {"appId": "bot3"}, {"appId": "teambot"}, {"appId": "tab1"}, {"appId": "agent1"}]}),
    );
    let apps = vec![
        ("bot2".to_string(), "Installed".to_string()),
        ("bot3".to_string(), "NotInstalled".to_string()),
    ];
    let chat = search_agents(&client, "b", false, &apps).await.unwrap();
    assert_eq!(names(&chat), ["Bot 3", "Agent One"]);
    assert_eq!(chat[0].count, 0);
    let team = search_agents(&client, "b", true, &apps).await.unwrap();
    assert_eq!(names(&team), ["Bot 3", "Team Bot", "Agent One"]);
    let search = server.requests_to(&mt("/beta/users/apps/search"));
    assert_eq!(search[0].header("x-ringoverride"), Some(""));
    assert_eq!(search[0].json()["searchQuery"], "b");

    // A tab search keeps the apps with a tab for a channel.
    let tabs = search_in_context(&client, "t", IcKind::TabChannel, &HashSet::new())
        .await
        .unwrap();
    assert_eq!(names(&tabs), ["Tab App"]);

    server.json("POST", &mt("/beta/users/apps/search"), 403, json!({}));
    assert_eq!(
        search_agents(&client, "b", false, &[])
            .await
            .unwrap_err()
            .to_string(),
        "Store search"
    );
}

/// The middle tier's definitions: `defs` by id; others aren't available.
fn serve_definitions(server: &MockServer, defs: Vec<Value>) {
    server.on(
        "POST",
        &mt("/beta/users/apps/batchedDefinitions"),
        move |req| {
            let ids = req.json();
            let found: Vec<Value> = ids
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|id| defs.iter().find(|d| d["id"] == *id).cloned())
                .collect();
            Reply::json(200, json!({ "value": found }))
        },
    );
}

#[tokio::test]
async fn adding_an_app_to_a_chat_adds_it_for_you_first() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let mut polls = bot("polls-add", "Polls", &["groupChat"]);
    polls["bots"][0]["isNotificationOnly"] = json!(true);
    serve_definitions(&server, vec![polls.clone()]);
    serve_entitlements(
        &server,
        json!([{"id": "polls-add", "state": "NotInstalled"}]),
    );
    server.json("POST", &mt("/beta/users/apps/entitlements"), 200, json!({}));
    server.json("POST", &mt("/beta/chats/"), 200, json!({}));

    let added = add_app(
        &client,
        "polls-add",
        Some(AddTarget::Chat("19:abc@thread.v2")),
    )
    .await
    .unwrap();
    assert_eq!(
        added,
        Added {
            app: "polls-add".into(),
            name: "Polls".into(),
            bot: "b-polls-add".into(),
            notification_only: true,
        }
    );
    let defs = server.requests_to(&mt("/beta/users/apps/batchedDefinitions"));
    assert_eq!(defs[0].json(), json!(["polls-add"]));
    let mine = server.requests_to(&mt("/beta/users/apps/entitlements"));
    assert_eq!(mine.len(), 1);
    assert_eq!(mine[0].json(), polls);
    assert_eq!(mine[0].header("x-client-ui-language"), Some("en-us"));
    let chat = server.requests_to(&mt("/beta/chats/"));
    assert_eq!(
        chat[0].path(),
        "/api/mt/amer/beta/chats/19%3Aabc%40thread.v2/apps/entitlements"
    );
    assert_eq!(chat[0].json(), polls);
    assert_eq!(chat[0].header("x-ms-appinstall-channelid"), None);
}

#[tokio::test]
async fn adding_an_app_you_have_to_a_channel_adds_it_to_the_team_naming_the_channel() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_definitions(&server, vec![json!({"id": "forms-add", "name": "Forms"})]);
    serve_entitlements(
        &server,
        json!([{"id": "FORMS-ADD", "state": "InstalledAndPermanent"}]),
    );
    server.json("POST", &mt("/beta/teams/"), 200, json!({}));

    let added = add_app(
        &client,
        "forms-add",
        Some(AddTarget::Channel {
            channel: "19:chan@thread.tacv2",
            team_thread: "19:team@thread.tacv2",
        }),
    )
    .await
    .unwrap();
    assert_eq!((added.bot.as_str(), added.notification_only), ("", false));
    assert!(
        server
            .requests_to(&mt("/beta/users/apps/entitlements"))
            .is_empty()
    );
    let team = server.requests_to(&mt("/beta/teams/"));
    assert_eq!(
        team[0].path(),
        "/api/mt/amer/beta/teams/19%3Ateam%40thread.tacv2/apps/entitlements"
    );
    assert_eq!(
        team[0].header("x-ms-appinstall-channelid"),
        Some("19:chan@thread.tacv2")
    );

    // For you alone: one request, no conversation.
    serve_entitlements(&server, json!([]));
    server.json("POST", &mt("/beta/users/apps/entitlements"), 200, json!({}));
    add_app(&client, "forms-add", None).await.unwrap();
    assert_eq!(
        server
            .requests_to(&mt("/beta/users/apps/entitlements"))
            .len(),
        1
    );
}

#[tokio::test]
async fn adding_an_app_reports_what_was_refused() {
    let server = MockServer::start();
    let client = sign_in(&server);
    serve_definitions(&server, vec![json!({"id": "x-add", "name": "X"})]);
    // Your apps can't be read: it's added for you again.
    server.json(
        "POST",
        &mt("/beta/users/apps/aggregatedEntitlements"),
        500,
        json!({}),
    );
    server.json("POST", &mt("/beta/users/apps/entitlements"), 403, json!({}));
    let err = add_app(&client, "x-add", None).await.unwrap_err();
    assert_eq!(err.to_string(), "Add the app");

    server.json("POST", &mt("/beta/users/apps/entitlements"), 200, json!({}));
    server.json("POST", &mt("/beta/chats/"), 403, json!({}));
    let err = add_app(&client, "x-add", Some(AddTarget::Chat("19:c@thread.v2")))
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "Add the app to the conversation");

    let err = add_app(&client, "not-there", None).await.unwrap_err();
    assert_eq!(err.to_string(), "The app isn't available");
}

#[tokio::test]
async fn removing_an_app_deletes_its_entitlement_in_the_chat_or_team() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.on("DELETE", &mt("/beta/"), |_| Reply::status(204));
    remove_from_chat(&client, "19:abc@thread.v2", "app/1")
        .await
        .unwrap();
    remove_from_team(&client, "19:t@thread.tacv2", "app2")
        .await
        .unwrap();
    let sent = server.requests_to(&mt("/beta/"));
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].method, "DELETE");
    assert_eq!(
        sent[0].path(),
        "/api/mt/amer/beta/chats/19%3Aabc%40thread.v2/apps/entitlements/app%2F1"
    );
    assert_eq!(
        sent[1].path(),
        "/api/mt/amer/beta/teams/19%3At%40thread.tacv2/apps/entitlements/app2"
    );

    server.on("DELETE", &mt("/beta/"), |_| Reply::status(404));
    assert_eq!(
        remove_from_chat(&client, "19:abc@thread.v2", "x")
            .await
            .unwrap_err()
            .to_string(),
        "Remove the app"
    );
    assert_eq!(
        remove_from_team(&client, "19:t@thread.tacv2", "x")
            .await
            .unwrap_err()
            .to_string(),
        "Remove the app"
    );
}

#[tokio::test]
async fn a_chats_and_a_teams_apps_come_with_their_states() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json(
        "GET",
        &mt("/beta/chats/19%3Ac%40thread.v2/apps/chatentitlements"),
        200,
        json!({"value": {"entitlements": [{"id": "a", "state": "Installed"}, {"id": "b"}, {"state": "x"}]}}),
    );
    server.json(
        "GET",
        &mt("/beta/teams/19%3At%40thread.tacv2/apps/definitions"),
        200,
        json!([{"id": "c", "state": "PreConsented"}]),
    );
    assert_eq!(
        chat_apps(&client, "19:c@thread.v2").await.unwrap(),
        [
            ("a".to_string(), "Installed".to_string()),
            ("b".to_string(), String::new())
        ]
    );
    assert_eq!(
        channel_apps(&client, "19:t@thread.tacv2").await.unwrap(),
        [("c".to_string(), "PreConsented".to_string())]
    );

    server.json("GET", &mt("/beta/chats/"), 500, json!({}));
    server.json("GET", &mt("/beta/teams/"), 401, json!({}));
    assert_eq!(
        chat_apps(&client, "19:c@thread.v2")
            .await
            .unwrap_err()
            .to_string(),
        "Chat apps"
    );
    assert_eq!(
        channel_apps(&client, "19:t@thread.tacv2")
            .await
            .unwrap_err()
            .to_string(),
        "Team apps"
    );
}

fn serve_aggregated(server: &MockServer, reply: Value) {
    server.json(
        "POST",
        &mt("/beta/teams/apps/aggregatedEntitlements"),
        200,
        reply,
    );
}

#[tokio::test]
async fn a_teams_apps_take_missing_names_and_pictures_from_the_catalog() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let team = "19:teamapps@thread.tacv2";
    serve_aggregated(
        &server,
        json!({"value": {
            "teamsEntitlements": {team: [
                {"id": "forms-t", "state": "Installed"},
                {"id": "builtin-t", "state": "AdminPreInstalled"},
                {"id": "broken-t", "state": "InstalledAndFavorited"},
                {"id": "gone-t", "state": "NotInstalled"}
            ]},
            "definitions": {
                "forms-t": {"name": "Forms", "developerName": "Microsoft", "largeImageUrl": "https://x/f.png"},
                "builtin-t": {"name": "", "smallImageUrl": "/icons/b.png"},
                "broken-t": {"name": "Alpha", "largeImageUrl": "/rel.png"},
                "gone-t": {"name": "Gone"}
            }
        }}),
    );
    serve_definitions(
        &server,
        vec![
            json!({"id": "builtin-t", "name": "Built In", "developerName": "Microsoft", "largeImageUrl": "https://x/b.png"}),
        ],
    );
    let apps = team_apps(&client, team).await.unwrap();
    let got: Vec<(&str, &str, &str)> = apps
        .iter()
        .map(|a| (a.name.as_str(), a.publisher.as_str(), a.icon.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("Alpha", "", "/rel.png"),
            ("Built In", "Microsoft", "https://x/b.png"),
            ("Forms", "Microsoft", "https://x/f.png"),
        ]
    );
    let agg = server.requests_to(&mt("/beta/teams/apps/aggregatedEntitlements"));
    assert_eq!(agg[0].json(), json!([team]));
    assert_eq!(agg[0].query("appbarview").as_deref(), Some("userpinned"));

    serve_aggregated(&server, json!("not an object"));
    assert!(team_apps(&client, team).await.unwrap().is_empty());
    server.on(
        "POST",
        &mt("/beta/teams/apps/aggregatedEntitlements"),
        |_| Reply::text(200, "not json"),
    );
    assert_eq!(
        team_apps(&client, team).await.unwrap_err().to_string(),
        "Team apps"
    );
    server.json(
        "POST",
        &mt("/beta/teams/apps/aggregatedEntitlements"),
        500,
        json!({}),
    );
    assert_eq!(
        team_apps(&client, team).await.unwrap_err().to_string(),
        "Team apps"
    );
}

#[tokio::test]
async fn your_teams_entitled_apps_come_once_each_with_their_definitions() {
    let server = MockServer::start();
    let client = sign_in(&server);
    assert!(
        teams_entitled_definitions(&client, &[])
            .await
            .unwrap()
            .is_empty()
    );
    assert!(server.requests().is_empty());
    serve_aggregated(
        &server,
        json!({"value": {
            "teamsEntitlements": {
                "19:a@thread.tacv2": [{"id": "Forms", "state": "Installed"}, {"state": "x"}],
                "19:b@thread.tacv2": [{"id": "forms", "state": "NotInstalled"}, {"id": "jira", "state": "PreConsented"}]
            },
            "definitions": {"Forms": {"name": "Forms"}}
        }}),
    );
    let threads = vec![
        "19:a@thread.tacv2".to_string(),
        "19:b@thread.tacv2".to_string(),
    ];
    let got = teams_entitled_definitions(&client, &threads).await.unwrap();
    assert_eq!(
        got,
        [
            ("forms".to_string(), json!({"name": "Forms"})),
            ("jira".to_string(), Value::Null)
        ]
    );
    let agg = server.requests_to(&mt("/beta/teams/apps/aggregatedEntitlements"));
    assert_eq!(agg[0].json(), json!(threads));

    server.json(
        "POST",
        &mt("/beta/teams/apps/aggregatedEntitlements"),
        503,
        json!({}),
    );
    assert_eq!(
        teams_entitled_definitions(&client, &threads)
            .await
            .unwrap_err()
            .to_string(),
        "Team apps"
    );
}

#[tokio::test]
async fn a_channels_mention_bots_are_completed_from_the_catalog_and_kept_a_minute() {
    let server = MockServer::start();
    let client = sign_in(&server);
    assert_eq!(
        mention_bots(&client, "not-a-team")
            .await
            .unwrap_err()
            .to_string(),
        "Not a team"
    );
    let team = "19:mentionbots@thread.tacv2";
    serve_aggregated(
        &server,
        json!({"value": {
            "teamsEntitlements": {team: [{"id": "formsm", "state": "Installed"}, {"id": "talla", "state": "NotInstalled"}]},
            "definitions": {
                // (definitions may be keyed by id and version)
                "formsm@1.0": {"bots": [{"id": "f", "scopes": ["team"]}]},
                "talla": {"name": "Talla", "shortDescription": "Hi", "largeImageUrl": "https://x/t.png", "bots": [{"id": "t", "scopes": ["team"]}]}
            }
        }}),
    );
    serve_definitions(
        &server,
        vec![json!({
            "id": "formsm", "name": "Forms", "shortDescription": "Surveys", "largeImageUrl": "https://x/f.png",
            "bots": [{"id": "f", "scopes": ["team"], "commandLists": [{"scopes": ["team"], "commands": [{"title": "Help", "description": "Tips"}]}]}]
        })],
    );
    let bots = mention_bots(&client, team).await.unwrap();
    assert_eq!(bots.len(), 2);
    assert_eq!(
        (
            bots[0].name.as_str(),
            bots[0].description.as_str(),
            bots[0].icon.as_str(),
            bots[0].commands.len()
        ),
        ("Forms", "Surveys", "https://x/f.png", 1)
    );
    assert_eq!(bots[1].name, "Talla");
    // Only Forms needed the catalog.
    assert_eq!(
        server
            .requests_to(&mt("/beta/users/apps/batchedDefinitions"))
            .len(),
        1
    );
    // Asked again within the minute: kept, no request.
    let before = server.requests().len();
    assert_eq!(mention_bots(&client, team).await.unwrap(), bots);
    assert_eq!(server.requests().len(), before);

    server.json(
        "POST",
        &mt("/beta/teams/apps/aggregatedEntitlements"),
        500,
        json!({}),
    );
    assert_eq!(
        mention_bots(&client, "19:mentionbots-err@thread.tacv2")
            .await
            .unwrap_err()
            .to_string(),
        "Team apps"
    );
}

#[tokio::test]
async fn a_chats_mention_bots_read_its_apps_and_their_definitions_in_batches() {
    let server = MockServer::start();
    let client = sign_in(&server);
    assert_eq!(
        mention_chat_bots(&client, "19:x", true)
            .await
            .unwrap_err()
            .to_string(),
        "Not a chat"
    );
    let chat = "19:mentionchat@thread.v2";
    let mut ents: Vec<Value> = (0..41)
        .map(|i| json!({"id": format!("app{i}"), "state": "Installed"}))
        .collect();
    ents.push(json!({"id": "pre", "state": "PreConsented"}));
    server.json(
        "GET",
        &mt("/beta/chats/19%3Amentionchat%40thread.v2/apps/chatentitlements"),
        200,
        json!({"value": {"entitlements": ents}}),
    );
    serve_definitions(
        &server,
        vec![
            bot("app40", "Last", &["groupChat"]),
            bot("pre", "Pre", &["groupChat"]),
            bot("app0", "First", &["groupChat"]),
        ],
    );

    let bots = mention_chat_bots(&client, chat, true).await.unwrap();
    assert_eq!(
        bots.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
        ["First", "Last", "Pre"]
    );
    let batches = server.requests_to(&mt("/beta/users/apps/batchedDefinitions"));
    let sizes: Vec<usize> = batches
        .iter()
        .map(|r| r.json().as_array().map_or(0, Vec::len))
        .collect();
    assert_eq!(sizes, [40, 2]);

    // Kept a minute for the same choice; another choice asks again.
    let before = server.requests().len();
    assert_eq!(mention_chat_bots(&client, chat, true).await.unwrap(), bots);
    assert_eq!(server.requests().len(), before);
    let without = mention_chat_bots(&client, chat, false).await.unwrap();
    assert_eq!(
        without.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(),
        ["First", "Last"]
    );
    assert!(server.requests().len() > before);

    // A 1:1 chat's id is a chat too; its apps failing fails the list.
    server.json("GET", &mt("/beta/chats/"), 500, json!({}));
    assert_eq!(
        mention_chat_bots(&client, "19:a_b@unq.gbl.spaces", true)
            .await
            .unwrap_err()
            .to_string(),
        "Chat apps"
    );
}

fn temp_file(name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("ost-store-test-{}-{name}", uuid::Uuid::new_v4()));
    std::fs::write(&p, bytes).unwrap();
    p
}

#[tokio::test]
async fn an_outgoing_webhook_is_installed_into_the_team_with_its_picture_inline() {
    let server = MockServer::start();
    let client = sign_in(&server);
    server.json("POST", &mt("/beta/teams/"), 200, json!({}));
    let png = temp_file("hook.png", b"\x89PNG small");
    let made = create_outgoing_webhook(
        &client,
        "19:t@thread.tacv2",
        "Hook",
        "Says hi",
        "https://hooks.example/in",
        png.to_str(),
    )
    .await;
    let _ = std::fs::remove_file(&png);
    made.unwrap();
    let sent = server.requests_to(&mt("/beta/teams/"));
    assert_eq!(
        sent[0].path(),
        "/api/mt/amer/beta/teams/19%3At%40thread.tacv2/apps/entitlements"
    );
    let body = sent[0].json();
    assert_eq!(body["name"], "Hook");
    assert_eq!(body["longDescription"], "Says hi");
    assert_eq!(
        body["customBots"][0]["endpointUrl"],
        "https://hooks.example/in"
    );
    assert_eq!(
        body["smallImageUrl"],
        "data:image/png;base64,iVBORyBzbWFsbA=="
    );
    assert!(uuid::Uuid::parse_str(body["id"].as_str().unwrap()).is_ok());

    // No picture: none sent; refused: says so.
    server.json("POST", &mt("/beta/teams/"), 400, json!({}));
    let err = create_outgoing_webhook(&client, "19:t@thread.tacv2", "H", "", "https://h", None)
        .await
        .unwrap_err();
    assert_eq!(err.to_string(), "Create the webhook");
    assert_eq!(
        server.requests_to(&mt("/beta/teams/"))[1].json()["largeImageUrl"],
        ""
    );
}

#[tokio::test]
async fn an_outgoing_webhooks_picture_must_exist_and_be_small() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let big = temp_file("big.png", &vec![0u8; 30 * 1024 + 1]);
    let made = create_outgoing_webhook(
        &client,
        "19:t@thread.tacv2",
        "H",
        "",
        "https://h",
        big.to_str(),
    )
    .await;
    let _ = std::fs::remove_file(&big);
    assert_eq!(made.unwrap_err().to_string(), "The picture is over 30 KB");
    let err = create_outgoing_webhook(
        &client,
        "19:t@thread.tacv2",
        "H",
        "",
        "https://h",
        Some("/nonexistent/ost-test/hook.png"),
    )
    .await
    .unwrap_err();
    assert_eq!(err.to_string(), "Picture");
    assert!(server.requests().is_empty());
}

// ---- the parts that need no service ----

#[test]
fn titles_and_doc_paths_follow_teams() {
    assert_eq!(
        text("_extensibility_apps_gallery_popular_apps"),
        "Popular on Teams"
    );
    assert_eq!(text("_no_such_key"), "_no_such_key");
    assert_eq!(text("Plain"), "Plain");
    let edu = json!({"eduLicenseSkuAndCategory": "Faculty_Teacher"});
    assert_eq!(
        content_path("storev3.JSON", Some(&edu), 1),
        "apps/edu/storev3.JSON?ts=1"
    );
    let work = json!({"isTeamsSmb": false});
    assert_eq!(content_path("d", Some(&work), 2), "apps/d.json?ts=2");
    assert_eq!(kebab("StarEmphasis"), "star-emphasis");
    assert_eq!(kebab("guest"), "guest");
    // Flags: every flag set, every "!flag" unset (defaults).
    assert!(active(None));
    assert!(active(Some(&json!(["enableCopilotExtensions"]))));
    assert!(!active(Some(&json!(["!enableCopilotExtensions"]))));
    assert!(active(Some(&json!(["!enablePreinstalledApps"]))));
    assert_eq!(setting("noSuchSetting"), Value::Null);
}

#[test]
fn the_docs_entries_lay_over_the_burnt_in_ones() {
    let content = json!({"collectionsList": [
        // The burnt-in Microsoft collection, moved, described and hidden.
        {"id": "microsoft", "isHidden": true, "isInFeed": false, "feedOrder": 3,
         "description": "Mine", "navSection": "category"},
        // An empty burnt-in entry takes the doc's items.
        {"id": "toppicks", "itemsList": [{"id": "x"}, {"id": "y"}]},
        {"id": "new1", "title": "New", "isInFeed": true, "feedOrder": 2, "navSubSection": "s",
         "navSectionOrder": 4, "itemsList": [{"id": "a"}, {"noid": 1}]},
        {"id": "new2", "title": "Unordered", "isInFeed": true},
        {"noid": true}
    ]});
    let all = collections_from(&content);
    let get = |id: &str| all.iter().find(|c| c.id == id).unwrap();
    let m = get("microsoft");
    assert!(m.hidden && !m.in_feed);
    assert_eq!((m.feed_order, m.description.as_str()), (Some(3), "Mine"));
    assert_eq!(
        (m.title.as_str(), m.nav_section.as_str()),
        ("Built by Microsoft", "category")
    );
    assert_eq!(get("toppicks").items, ["x", "y"]);
    let n = get("new1");
    assert_eq!(n.items, ["a"]);
    assert_eq!((n.nav_sub.as_str(), n.nav_order), ("s", Some(4)));
    assert!(all.iter().any(|c| c.id.is_empty()));

    // The feed: ordered collections by their order, then the rest as listed.
    let order: Vec<String> = feed(&all).into_iter().map(|c| c.id).collect();
    assert_eq!(order[..3], ["adminPreInstalledApps", "new1", "tenantapps"]);
    assert_eq!(order.last().map(String::as_str), Some("new2"));
    assert!(!order.contains(&"microsoft".to_string()));

    // What the rank service is asked about.
    let input = rank_input(&content);
    assert_eq!(input["new1"], ["a"]);
    assert!(input["new2"].is_empty());
    assert_eq!(input.len(), 4);
}

#[test]
fn collection_ids_follow_the_rank_lists() {
    let ranked: HashMap<String, Vec<Ranked>> = [
        (
            "popularapps".to_string(),
            vec![
                Ranked {
                    id: "p1".into(),
                    caps: vec!["copilotextensions".into()],
                    ..Default::default()
                },
                Ranked {
                    id: "p2".into(),
                    ..Default::default()
                },
            ],
        ),
        (
            "cat".to_string(),
            vec![Ranked {
                id: "c1".into(),
                ..Default::default()
            }],
        ),
    ]
    .into();
    let rank: HashMap<String, Vec<String>> = [
        ("feat".to_string(), vec!["f2".to_string()]),
        ("mine".to_string(), vec!["b".to_string()]),
    ]
    .into();
    let agents = Collection {
        id: "agents".into(),
        linked: vec!["copilotPlugins".into()],
        ..Default::default()
    };
    assert_eq!(collection_ids(&agents, &ranked, &rank), ["p1"]);
    let cat = Collection {
        linked: vec!["Cat".into()],
        featured: vec!["f1".into(), "f2".into()],
        featured_by: "feat".into(),
        ..Default::default()
    };
    assert_eq!(collection_ids(&cat, &ranked, &rank), ["f2", "f1", "c1"]);
    let mine = Collection {
        id: "mine".into(),
        items: vec!["a".into(), "b".into()],
        ..Default::default()
    };
    assert_eq!(collection_ids(&mine, &ranked, &rank), ["b", "a"]);
    let plain = Collection {
        id: "plain".into(),
        items: vec!["a".into()],
        ..Default::default()
    };
    assert_eq!(collection_ids(&plain, &ranked, &HashMap::new()), ["a"]);
    // Ranked lists by lowercase category; apps without an id are skipped.
    let r = ranked_from(
        &json!({"appCategoriesDictionary": {"PopularApps": {"apps": [
        {"id": "a", "metaCapabilities": ["Bot", 3]}, {"x": 1}
    ]}, "Empty": {}}}),
    );
    assert_eq!(
        r["popularapps"],
        [Ranked {
            id: "a".into(),
            caps: vec!["Bot".into()],
            average: 0.0,
            count: 0
        }]
    );
    assert!(r["empty"].is_empty());
    assert!(ranked_from(&json!([])).is_empty());
}

#[test]
fn an_apps_filter_features_are_teams() {
    let all = json!({
        "staticTabs": [{"scopes": ["Personal"]}],
        "connectors": [{}],
        "supportedChannelTypes": ["SharedChannels", "privateChannels"],
        "bots": [{}],
        "inputExtensions": [{}],
        "galleryTabs": [{"scopes": ["groupChat"], "context": ["meetingStage"]}],
        "subscriptionOffer": {"offerId": "o1"},
        "securityComplianceInfo": {"status": "M365Certified"},
    });
    assert_eq!(
        app_features(&all, &[]),
        [
            "Personal",
            "Connector",
            "SharedChannelTypeSupported",
            "PrivateChannelTypeSupported",
            "Available",
            "Bot",
            "MessageExtension",
            "Tab",
            "Meeting",
            "Paid",
            "Certified"
        ]
    );
    let blocked = json!({
        "isBlocked": true,
        "staticTabs": [{"scopes": ["personal"]}, {"scopes": ["team"]}],
        "extensions": [{}],
        "galleryTabs": [{"scopes": ["team"], "context": ["meetingStage"]}],
        "securityComplianceInfo": {"status": "Attested"},
        "metaCapabilities": {"copilotExtensions": {}},
    });
    assert_eq!(
        app_features(&blocked, &[]),
        [
            "Blocked",
            "MessageExtension",
            "Tab",
            "Free",
            "PublisherAttested",
            "CopilotPlugin"
        ]
    );
    assert_eq!(
        app_features(&json!({}), &["PowerPlatform".to_string()]),
        ["Available", "Free", "CopilotPlugin"]
    );
}

#[test]
fn what_each_in_context_store_offers() {
    use IcKind::*;
    let kinds = [
        BotGroupChat,
        BotTeam,
        TabChat,
        TabMeeting,
        TabChannel,
        TabChannelMeeting,
    ];
    assert_eq!(
        kinds.map(IcKind::scope),
        [
            "groupchat",
            "team",
            "groupchat",
            "groupchat",
            "team",
            "team"
        ]
    );
    assert_eq!(
        kinds.map(IcKind::is_tab),
        [false, false, true, true, true, true]
    );
    assert_eq!(
        kinds.map(IcKind::tab_context),
        [
            "privatechattab",
            "privatechattab",
            "privatechattab",
            "meetingchattab",
            "channeltab",
            "meetingchattab"
        ]
    );
    assert_eq!(
        kinds.map(|k| k.overwrite_keys()[0]),
        [
            "botgroupchat",
            "botteam",
            "tabgroupchat",
            "tabgroupchat",
            "tabteam",
            "tabteam"
        ]
    );
    // A channel meeting's tabs: the meeting chat or details contexts, not
    // the stage alone.
    let details =
        json!({"configurableTabs": [{"scopes": ["team"], "context": ["meetingDetailsTab"]}]});
    let stage = json!({"configurableTabs": [{"scopes": ["team"], "context": ["meetingStage"]}]});
    let any = json!({"staticTabs": [{"scopes": ["groupchat"]}]});
    assert!(TabChannelMeeting.supports(&details));
    assert!(!TabChannelMeeting.supports(&stage));
    assert!(TabChat.supports(&any) && TabMeeting.supports(&any));
    assert!(!TabChannel.supports(&any));
    assert!(!BotGroupChat.supports(&any));
    assert!(tab_supports(&details, "TEAM", "MeetingDetailsTab"));
    assert!(!tab_supports(&details, "team", "channeltab"));
}

#[test]
fn meeting_optimized_apps_lead_a_meetings_tab_picker() {
    let side =
        json!({"galleryTabs": [{"scopes": ["groupChat"], "meetingSurfaces": ["sidePanel"]}]});
    let ctx = json!({"configurableTabs": [{"scopes": ["groupChat"], "context": ["meetingStage"]}]});
    let stat = json!({"staticTabs": [{"scopes": ["groupChat"], "context": ["meetingChatTab"]}]});
    let stat_stage =
        json!({"staticTabs": [{"scopes": ["groupChat"], "context": ["meetingStage"]}]});
    let other_scope = json!({"galleryTabs": [{"scopes": ["team"], "context": ["meetingStage"]}]});
    assert!(meeting_optimized(&side, "groupchat"));
    assert!(meeting_optimized(&ctx, "groupchat"));
    assert!(meeting_optimized(&stat, "groupchat"));
    assert!(!meeting_optimized(&stat_stage, "groupchat"));
    assert!(!meeting_optimized(&other_scope, "groupchat"));
    assert!(!meeting_optimized(&json!({}), "team"));
}

#[test]
fn the_in_meeting_picker_takes_side_panel_tabs_only() {
    // Polls: a configurable tab for the meeting side panel.
    let polls = json!({"configurableTabs": [{"scopes": ["groupChat"], "context": ["meetingSidePanel", "meetingChatTab"]}]});
    // Word: a chat tab with no meeting context.
    let word = json!({"configurableTabs": [{"scopes": ["groupChat", "team"]}]});
    let surfaces = json!({"galleryTabs": [{"scopes": ["groupChat"], "context": ["meetingStage"], "meetingSurfaces": ["sidePanel"]}]});
    let chat_only =
        json!({"staticTabs": [{"scopes": ["groupChat"], "context": ["meetingChatTab"]}]});
    let static_panel =
        json!({"staticTabs": [{"scopes": ["groupChat"], "context": ["MeetingSidePanel"]}]});
    assert!(meeting_side_panel(&polls, "groupchat"));
    assert!(!meeting_side_panel(&word, "groupchat"));
    assert!(meeting_side_panel(&surfaces, "groupchat"));
    assert!(!meeting_side_panel(&chat_only, "groupchat"));
    assert!(meeting_side_panel(&static_panel, "groupchat"));
    assert!(!meeting_side_panel(&polls, "team"));
    // The Apps pane's kinds offer side-panel apps, whatever their chat tab
    // (the meeting chat's Add a tab wants meetingChatTab instead).
    for (def, panel) in [
        (&polls, true),
        (&word, false),
        (&surfaces, true),
        (&chat_only, false),
        (&static_panel, true),
    ] {
        assert_eq!(IcKind::TabMeetingPanel.supports(def), panel, "{def}");
    }
    assert!(!IcKind::TabMeeting.supports(&surfaces));
    assert_eq!(IcKind::TabChannelMeetingPanel.scope(), "team");
}

#[test]
fn store_cards_and_team_app_lists_read_what_they_can() {
    let def = json!({"id": "g", "name": "G", "galleryTabs": [{"configurationUrl": "https://g/c"}], "largeImageUrl": "https://g/{x}.png"});
    let a = store_app(&def, None);
    assert_eq!(
        (a.config_url.as_str(), a.icon.as_str()),
        ("https://g/c", "")
    );
    assert_eq!(
        (a.average_text.as_str(), a.count_text.as_str(), a.agent),
        ("0.0", "0", false)
    );
    assert!(store_app(&json!({}), None).config_url.is_empty());
    // The picker's Privacy and Terms of use links (https only).
    let p = store_app(
        &json!({"privacyUrl": "https://p.example/privacy", "termsOfUseUrl": "http://t.example/terms"}),
        None,
    );
    assert_eq!(
        (p.privacy_url.as_str(), p.terms_url.as_str()),
        ("https://p.example/privacy", "")
    );

    assert_eq!(
        search_ids(&json!({"results": [{"appId": "a", "id": "ignored"}, {"id": "b"}, {}]})),
        ["a", "b"]
    );
    assert!(search_ids(&json!({})).is_empty());

    // Each shape of entitlements reply.
    let pair = |id: &str, st: &str| (id.to_string(), st.to_string());
    assert_eq!(
        entitlements_from(&json!({"entitlements": [{"id": "e"}]})),
        [pair("e", "")]
    );
    assert_eq!(
        entitlements_from(&json!([{"id": "r", "state": "S"}])),
        [pair("r", "S")]
    );
    assert!(entitlements_from(&json!({"value": {}})).is_empty());

    let apps = team_apps_from(&json!({"entitlements": [
        {"appId": "z", "appState": "Installed", "appDefinition": {"name": "Zed", "colorIcon": "https://z/i.png",
            "bots": [{"isNotificationOnly": true}]}},
        {"name": "no id"}
    ]}));
    assert_eq!(apps.len(), 1);
    assert_eq!(
        (
            apps[0].id.as_str(),
            apps[0].state.as_str(),
            apps[0].icon.as_str()
        ),
        ("z", "Installed", "https://z/i.png")
    );
    assert!(apps[0].bot && apps[0].notification_only);
    assert_eq!(
        team_apps_from(&json!([{"id": "q", "smallImageUrl": "s"}]))[0].icon,
        "s"
    );
    assert_eq!(
        team_apps_from(&json!({"value": {"entitlements": [{"id": "v"}]}}))[0].id,
        "v"
    );
    assert!(team_apps_from(&json!({})).is_empty());

    // The chat's Copilot apps when ECS names none.
    assert_eq!(chat_agent_copilot_ids().len(), 2);
    assert!(mention_bot_from_definition("a", "", &json!({"bots": [{"id": ""}]}), "team").is_none());
}

#[tokio::test]
async fn a_blocked_app_is_requested_as_teams_requests_it() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url =
        format!("{MT}/beta/users/apps/2a527703-1f6f-4559-a332-d8a7d288cd88/appAccessRequests");
    server.json("POST", &url, 200, json!({}));
    request_app(
        &client,
        "2a527703-1f6f-4559-a332-d8a7d288cd88",
        "  For the release review  ",
    )
    .await
    .unwrap();
    let r = &server.requests_to(&url)[0];
    assert_eq!(
        r.json(),
        json!({"reasonForRequest": "For the release review"})
    );
    assert!(
        r.header("authorization")
            .is_some_and(|a| a.starts_with("Bearer "))
    );
    // No reason: no body, as Teams sends it.
    request_app(&client, "2a527703-1f6f-4559-a332-d8a7d288cd88", "")
        .await
        .unwrap();
    assert_eq!(server.requests_to(&url)[1].text(), "");

    server.json("GET", &url, 200, json!({"id": "r1", "status": "Pending", "createdBy": "x", "createdDateTime": "2026-12-09T05:00:00Z"}));
    let got = app_request(&client, "2a527703-1f6f-4559-a332-d8a7d288cd88")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(got["status"], "Pending");
    server.json("GET", &url, 404, json!({}));
    assert!(
        app_request(&client, "2a527703-1f6f-4559-a332-d8a7d288cd88")
            .await
            .unwrap()
            .is_none()
    );
    server.json("POST", &url, 403, json!({}));
    assert!(
        request_app(&client, "2a527703-1f6f-4559-a332-d8a7d288cd88", "")
            .await
            .is_err()
    );
}

#[tokio::test]
async fn a_private_channels_apps_are_its_own_entitlements() {
    let server = MockServer::start();
    let client = sign_in(&server);
    let url = format!("{MT}/beta/channels/19%3Apriv%40thread.tacv2/apps/entitlements");
    server.json("GET", &url, 200, json!({"value": [{"id": "polls", "state": "Installed"}, {"id": "x", "state": "NotInstalled"}]}));
    let st = format!("{MT}/beta/channels/19%3Apriv%40thread.tacv2/apps/statuses");
    // None allowed yet: Teams' "Apps are not available yet".
    server.json("GET", &st, 200, json!({"value": []}));
    assert!(
        private_channel_apps(&client, "19:priv@thread.tacv2")
            .await
            .unwrap()
            .is_empty()
    );
    server.json("GET", &st, 200, json!({"value": [{"appId": "POLLS", "status": "Enabled"}, {"appId": "x", "status": "Disabled"}]}));
    let apps = private_channel_apps(&client, "19:priv@thread.tacv2")
        .await
        .unwrap();
    assert_eq!(apps, vec![("polls".to_string(), "Installed".to_string())]);
    assert_eq!(server.requests_to(&url).len(), 2);
}

#[test]
fn a_request_is_read_from_a_reply_or_a_list() {
    assert_eq!(
        app_request_from(&json!({"status": "Pending", "id": "1"})).unwrap()["id"],
        "1"
    );
    assert_eq!(
        app_request_from(&json!({"value": [{"status": "Approved", "id": "2"}]})).unwrap()["id"],
        "2"
    );
    assert!(app_request_from(&json!({"value": []})).is_none());
    assert!(app_request_from(&json!({})).is_none());
}

// What the call's Apps pane sets up or opens for an app, per install
// scope: its configurable side panel tab (not a chat-only tab listed
// first), else its static side panel tab (https, as written), each only in
// a scope the tab lists.
#[test]
fn an_apps_meeting_side_panel_is_chosen_in_the_meetings_scope() {
    let app = json!({
        "configurableTabs": [
            {"configurationUrl": "https://x.example/chat", "scopes": ["groupchat"], "context": ["privateChatTab"]},
            {"configurationUrl": "https://x.example/team-panel", "scopes": ["team"], "context": ["meetingSidePanel"]}
        ],
        "staticTabs": [
            {"entityId": "home", "contentUrl": "https://x.example/home", "scopes": ["personal"], "context": ["personalTab"]},
            {"entityId": "panel", "contentUrl": "https://x.example/panel?m={meetingId}", "scopes": ["groupChat"], "context": ["meetingChatTab", "MeetingSidePanel"]}
        ]
    });
    // A meeting chat: the static panel (the configurable panel is the
    // team's, the configurable groupchat tab a chat tab).
    assert_eq!(
        meeting_panel(&app, "groupchat"),
        MeetingPanel {
            config_url: String::new(),
            url: "https://x.example/panel?m={meetingId}".into(),
            entity: "panel".into()
        }
    );
    // A channel meeting: the team's configurable panel.
    assert_eq!(
        meeting_panel(&app, "team").config_url,
        "https://x.example/team-panel"
    );
    assert_eq!(meeting_panel(&app, "team").url, "");
    let surfaces = json!({"galleryTabs": [{"configurationUrl": "https://x.example/s", "scopes": ["groupchat"], "meetingSurfaces": ["sidePanel"]}]});
    assert_eq!(
        meeting_panel(&surfaces, "groupchat").config_url,
        "https://x.example/s"
    );
    let http = json!({"staticTabs": [{"entityId": "p", "contentUrl": "http://x.example/p", "scopes": ["groupchat"], "context": ["meetingSidePanel"]}]});
    assert_eq!(meeting_panel(&http, "groupchat"), MeetingPanel::default());
}
