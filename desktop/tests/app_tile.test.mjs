// The app bar's tiles as Teams desktop draws them (desktop/qml/
// app_tile.mjs, TASK-0555): `node --test desktop/tests/`. Teams draws
// Shifts (not a core app) from its definition's outline icon, a filled
// square with the clock hand cut out, in the tile's colour: #616161
// (colorNeutralForeground3), brand once selected. OST drew its glyphs and
// outline icons #424242 when not selected.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import {
    barFit,
    barIcon,
    barLayout,
    flyoutListCap,
    flyoutListFits,
    flyoutTile,
    hoisted,
    moreAppsRows,
    searchMatch,
    tint,
} from "../qml/app_tile.mjs";

const RAIL = readFileSync(new URL("../qml/AppRail.qml", import.meta.url), "utf8");
const THEME = readFileSync(new URL("../qml/Theme.qml", import.meta.url), "utf8");

// Shapes of api::app_bar's BarApp (the URLs are placeholders).
const SHIFTS = {
    id: "42f6c1da-a241-483a-a3cc-4f5be9185951",
    name: "Shifts",
    core: false,
    icon: "https://example.test/shifts-large.png",
    outline: "https://example.test/shifts-small.png",
};
const CORE = {
    id: "00000000-0000-4000-8000-000000000001",
    name: "A core app",
    core: true,
    icon: "https://example.test/core-large.png",
    outline: "https://example.test/core-small.png",
};

test("an app that isn't core shows its outline icon", () => {
    assert.deepEqual(barIcon(SHIFTS), { outline: SHIFTS.outline, color: "" });
    // No outline icon: its colour icon, as a mask.
    assert.deepEqual(barIcon({ ...SHIFTS, outline: "" }), { outline: SHIFTS.icon, color: "" });
});

test("a core app without a glyph shows its colour icon as it is", () => {
    assert.deepEqual(barIcon(CORE), { outline: "", color: CORE.icon });
    assert.deepEqual(barIcon({ ...CORE, icon: "" }), { outline: "", color: "" });
});

test("View more apps shows the colour icon unless OST draws a glyph", () => {
    assert.equal(flyoutTile(SHIFTS, undefined), SHIFTS.icon);
    assert.equal(flyoutTile(CORE, undefined), CORE.icon);
    assert.equal(flyoutTile(CORE, "ticket-diagonal-20"), "");
});

test("a tile is NeutralForeground3, brand when selected", () => {
    const theme = { brand: "#5B5FC7", textSecondary: "#616161", icon: "#424242" };
    assert.equal(tint(false, theme), "#616161");
    assert.equal(tint(true, theme), "#5B5FC7");
    // textSecondary is Fluent's NeutralForeground3 in every theme.
    assert.match(THEME, /property color textSecondary: pick\("#616161", "#ADADAD", "#FFFFFF"\)/);
});

test("the rail draws its tiles with app_tile.mjs", () => {
    assert.match(RAIL, /import "app_tile\.mjs" as AppTile/);
    const entry = RAIL.match(/function entryFor\(a\) \{([\s\S]*?)\n {4}\}/);
    assert.ok(entry, "AppRail.qml has entryFor");
    assert.match(entry[1], /AppTile\.barIcon\(a\)/);
    // The glyph and the outline icon's fill both take the tile's colour.
    const glyph = RAIL.match(/FluentIcon \{\n {20}visible: !railItem\.modelData\.iconUrl && !railItem\.modelData\.image([\s\S]*?)\n {16}\}/);
    assert.ok(glyph, "the rail has its glyph");
    assert.match(glyph[1], /AppTile\.tint\(parent\.selected, root\.th\)/);
    const fill = RAIL.match(/id: appOutlineFill([\s\S]*?)\n {16}\}/);
    assert.ok(fill, "the rail has the outline icon's fill");
    assert.match(fill[1], /AppTile\.tint\(parent\.selected, root\.th\)/);
    assert.doesNotMatch(glyph[1] + fill[1], /(theme|\bth)\.icon/);
    // The outline icon's alpha is kept (soft edges), not cut at 0.
    const mask = RAIL.match(/maskSource: appOutline([\s\S]*?)\n {16}\}/);
    assert.ok(mask, "the rail masks the outline icon");
    assert.match(mask[1], /maskThresholdMin: 0\.5/);
    assert.match(mask[1], /maskSpreadAtMin: 1\.0/);
});

// TASK-0556: Teams 26334 (async-entry module 221020) hoists the app in use
// onto the bar only while the bar doesn't show it, and works it out again
// on every selection; checked on testpc1. OST kept the app opened from View
// more apps on the bar after you picked another app.
test("the app in use shows under the pinned apps only while it's in use", () => {
    const bar = ["activity", "chat", "calendar", "calls", "onedrive", "copilot"];
    const anchored = ["add", "more"];
    // Shifts from View more apps (or a link, or Back).
    assert.equal(hoisted("shifts", bar, anchored), "shifts");
    // Pick Calendar: Shifts leaves the bar at once.
    assert.equal(hoisted("calendar", bar, anchored), "");
    // Another app from View more apps takes the place.
    assert.equal(hoisted("app:loop", bar, anchored), "app:loop");
    // Store and View more apps are never hoisted, nor is nothing.
    assert.equal(hoisted("add", bar, anchored), "");
    assert.equal(hoisted("more", bar, anchored), "");
    assert.equal(hoisted("", bar, anchored), "");
});

test("View more apps leaves out the app in use; a search finds every app", () => {
    const row = (key, label) => ({ key, label });
    const rows = {
        flyout: [row("shifts", "Shifts"), row("app:loop", "Loop"), row("onenote", "OneNote"), row("app:viva", "Viva Learning")],
        bar: [row("calendar", "Calendar"), row("calls", "Calls"), row("chat", "Chat"), row("onedrive", "OneDrive")],
        hoisted: [row("shifts", "Shifts")],
        anchored: [row("add", "Store")],
    };
    const keys = (q) => moreAppsRows(rows, "shifts", q).map((e) => (e.divider ? "|" : e.key));
    assert.deepEqual(keys(""), ["app:loop", "onenote", "app:viva"]);
    // Teams on testpc1: Shi → Shifts; Cal → Calendar, Calls; Sto → Store;
    // o → OneDrive, a divider, OneNote (not Loop: no word starts with o).
    assert.deepEqual(keys("shi"), ["shifts"]);
    assert.deepEqual(keys("Cal"), ["calendar", "calls"]);
    assert.deepEqual(keys("sto"), ["add"]);
    assert.deepEqual(keys("o"), ["onedrive", "|", "onenote"]);
    // A word's start matches; the middle of a word doesn't.
    assert.deepEqual(keys("learn"), ["app:viva"]);
    assert.deepEqual(keys("ift"), []);
    // Nothing in use: every unpinned app.
    assert.deepEqual(moreAppsRows(rows, "", "").map((e) => e.key), ["shifts", "app:loop", "onenote", "app:viva"]);
});

test("a search lists the names that start with it first, each group by name", () => {
    const row = (key, label) => ({ key, label });
    const rows = { flyout: [row("pulse", "Viva Pulse"), row("polly", "Polly"), row("planner", "Planner")], bar: [], hoisted: [], anchored: [] };
    assert.deepEqual(moreAppsRows(rows, "", "p").map((e) => e.key), ["planner", "polly", "pulse"]);
    assert.equal(searchMatch("Viva Pulse", "pu"), 1);
    assert.equal(searchMatch("Polly", "po"), 0);
    assert.equal(searchMatch("Loop", "o"), -1);
});

test("the rail keeps no list of opened apps", () => {
    assert.doesNotMatch(RAIL, /property var opened\b/);
    const hoist = RAIL.match(/readonly property var hoistedEntries: ([^\n]*)/);
    assert.ok(hoist, "AppRail.qml has hoistedEntries");
    assert.match(hoist[1], /layout\.hoisted \? \[entryOf\(layout\.hoisted\)\]/);
    assert.match(RAIL, /layout = AppTile\.barLayout\(barEntries\.map\(a => a\.key\), activeKey, \{/);
    // Separate view: Teams in use is the chat view with the Teams pane.
    assert.match(RAIL, /readonly property string activeKey: split && current === "chat" && collabPane === "teams" \? "teams" : current/);
    assert.match(RAIL, /readonly property var layoutInputs: \[activeKey,/);
    assert.match(RAIL, /anchoredKeys: \["add", "more"\]/);
    assert.match(RAIL, /shownEntries\.concat\(hoistedEntries\.length \? \[\{ key: "", divider: true/);
    assert.match(RAIL, /\.concat\(hoistedEntries\)\.concat\(storeUnpinned/);
    // A bar app found by a search opens as its tile does (pickNow).
    assert.match(RAIL, /function openAppNow\(key\) \{[^}]*barEntries\.some\(a => a\.key === key\)\) pickNow\(key\)\n\s*else current = key/);
    // Escape empties a search first; an unpinned Store stays at a search's foot.
    assert.match(RAIL, /Keys\.onEscapePressed: \{ if \(appSearch\.text\) appSearch\.text = ""; else moreApps\.close\(\) \}/);
    assert.match(RAIL, /visible: root\.storeUnpinned && \(!appSearch\.text \|\| moreApps\.shown\.length > 0\)/);
    assert.match(RAIL, /readonly property var shown: root\.moreAppsFor\(appSearch\.text\)/);
    const more = RAIL.match(/function moreAppsFor\(query\) \{([\s\S]*?)\n {4}\}/);
    assert.ok(more, "AppRail.qml has moreAppsFor");
    assert.match(more[1], /AppTile\.moreAppsRows\(/);
    assert.match(more[1], /hoistedKey, query\)/);
});

// TASK-0558: Teams 26334 (async-entry: the app bar's visibility vector and
// bottom padding, module 218744's sizes) shows a pinned tile only while the
// window has room for it and the tiles kept under it; the rest join View
// more apps. Measured on testpc1 (ost-test1 alone, Store pinned, first tile
// 48 px down): Activity … Calls in a 486 px window, OneDrive too from 489,
// Copilot too from 533. OST showed every pinned app and clipped them.
test("the pinned apps that don't fit the window leave the bar", () => {
    const fit = (viewport) => barFit(6, viewport - 48, 44, false, 1, 1);
    assert.equal(fit(720), 6);
    assert.equal(fit(534), 6);
    assert.equal(fit(530), 5);
    assert.equal(fit(490), 5);
    assert.equal(fit(486), 4);
    assert.equal(fit(392), 2);
    assert.equal(fit(359), 2);
    // The first tile always shows; nothing pinned, nothing shown.
    assert.equal(fit(100), 1);
    assert.equal(barFit(0, 600, 44, false, 1, 1), 0);
    // Room kept: an extra tile, Store unpinned, a pinned org, app names.
    assert.equal(barFit(6, 534 - 48, 44, true, 1, 1), 5);
    assert.equal(barFit(6, 486 - 48, 44, false, 0, 1), 5);
    assert.equal(barFit(6, 534 - 48, 44, false, 1, 2), 5);
    assert.equal(barFit(6, 534 - 48, 56, false, 1, 1), 3);
});

test("a pinned app that doesn't fit shows as the extra tile while in use", () => {
    const keys = ["activity", "chat", "calendar", "calls", "onedrive", "copilot"];
    const o = { space: 486 - 48, tile: 44, anchored: 1, accounts: 1, anchoredKeys: ["add", "more"], isApp: (k) => k !== "settings" };
    // testpc1, 486 px: Activity … Calls; OneDrive from View more apps shows
    // under Calendar and Calls leaves for View more apps; Calendar puts it
    // back.
    let s = barLayout(keys, "chat", o);
    assert.deepEqual(s, { shown: 4, hoisted: "" });
    s = barLayout(keys, "onedrive", o, s.shown);
    assert.deepEqual(s, { shown: 3, hoisted: "onedrive" });
    // Calls from View more apps now: hoisted in OneDrive's place.
    s = barLayout(keys, "calls", o, s.shown);
    assert.deepEqual(s, { shown: 3, hoisted: "calls" });
    s = barLayout(keys, "calendar", o, s.shown);
    assert.deepEqual(s, { shown: 4, hoisted: "" });
    // Calls on the bar stays in its place.
    assert.deepEqual(barLayout(keys, "calls", o, s.shown), { shown: 4, hoisted: "" });
    // Not an app the bar shows (Settings): nothing hoisted, no room taken.
    assert.deepEqual(barLayout(keys, "settings", o, 4), { shown: 4, hoisted: "" });
    // Store is never hoisted; a tall window shows every pinned app.
    assert.deepEqual(barLayout(keys, "add", o, 4), { shown: 4, hoisted: "" });
    assert.deepEqual(barLayout(keys, "shifts", { ...o, space: 720 - 48 }), { shown: 6, hoisted: "shifts" });
});

test("View more apps lists the pinned apps that don't fit first", () => {
    const row = (key, label) => ({ key, label });
    const rows = {
        overflow: [row("onedrive", "OneDrive"), row("copilot", "Copilot")],
        flyout: [row("shifts", "Shifts"), row("app:viva", "Viva Learning")],
        bar: [row("activity", "Activity"), row("onedrive", "OneDrive"), row("copilot", "Copilot")],
        hoisted: [],
        anchored: [],
    };
    const keys = (h, q) => moreAppsRows(rows, h, q).map((e) => (e.divider ? "|" : e.key));
    // testpc1: OneDrive, Copilot, a divider, Shifts, Viva Learning, …
    assert.deepEqual(keys("", ""), ["onedrive", "copilot", "|", "shifts", "app:viva"]);
    // OneDrive in use (the extra tile) leaves the list.
    assert.deepEqual(keys("onedrive", ""), ["copilot", "|", "shifts", "app:viva"]);
    // A search groups them with the pinned apps.
    assert.deepEqual(keys("", "o"), ["onedrive"]);
    assert.deepEqual(keys("", "c"), ["copilot"]);
    // Nothing pinned left over: no divider.
    assert.deepEqual(moreAppsRows({ ...rows, overflow: [] }, "", "").map((e) => e.key), ["shifts", "app:viva"]);
});

test("the rail shows the pinned apps that fit and lists the rest", () => {
    assert.match(RAIL, /readonly property var shownEntries: layout\.shown < 0 \? barEntries : barEntries\.slice\(0, layout\.shown\)/);
    assert.match(RAIL, /readonly property var overflowEntries: layout\.shown < 0 \? \[\] : barEntries\.slice\(layout\.shown\)/);
    assert.match(RAIL, /space: height, tile: showNames \? 56 : 44, anchored: storeUnpinned \? 0 : 1, accounts: 1 \+ hubPinned/);
    assert.match(RAIL, /overflow: overflowEntries\.map\(e => flyoutRow\(e\)\)/);
    // Ctrl+1 … still open every pinned app.
    assert.match(RAIL, /function pickAt\(i\) \{ if \(i < barEntries\.length\) pick\(barEntries\[i\]\.key\) \}/);
});

// TASK-0559: Teams 26334's flyout (async-entry Tht, Griffel classes
// menuScrollContainer / FitContent / noResultsContainer), checked on
// testpc1: the list is 420 px, at most half the window, and fits its rows
// only while fewer than 10 apps are listed without a search, so a search
// keeps the height. Nothing found: No results found and Search in Store.
// OST shrank the flyout to the rows found and showed an empty list.
test("View more apps keeps its height during a search", () => {
    assert.equal(flyoutListCap(720), 360);
    assert.equal(flyoutListCap(1080), 420);
    assert.equal(flyoutListCap(486), 243);
    assert.equal(flyoutListCap(400), 120);
    // 13 apps listed (testpc1): a search keeps the full height.
    assert.equal(flyoutListFits(13, false), false);
    assert.equal(flyoutListFits(9, false), true);
    // No results found always takes the full height.
    assert.equal(flyoutListFits(9, true), false);
    const pop = RAIL.match(/readonly property real cap: ([^\n]*)/);
    assert.ok(pop, "the flyout has its list's cap");
    assert.match(pop[1], /AppTile\.flyoutListCap\(root\.Window\.height\)/);
    assert.match(RAIL, /readonly property bool fits: AppTile\.flyoutListFits\(root\.moreAppsFor\(""\)\.filter\(e => !e\.divider\)\.length, noResults\)/);
    assert.match(RAIL, /height: moreApps\.fits \? Math\.max\(40, Math\.min\(contentHeight, moreApps\.cap\)\) : moreApps\.cap/);
});

test("View more apps has a clear button and Search in Store", () => {
    const clear = RAIL.match(/id: clearSearch([\s\S]*?)\n {16}\}/);
    assert.ok(clear, "the search box has a clear button");
    assert.match(clear[1], /visible: appSearch\.text\.length > 0/);
    assert.match(clear[1], /function clear\(\) \{ appSearch\.text = ""; appSearch\.forceActiveFocus\(\) \}/);
    assert.match(clear[1], /Accessible\.name: qsTr\("Clear search"\)/);
    assert.match(clear[1], /name: clearHover\.hovered \? "dismiss-20-filled" : "dismiss-20"/);
    assert.match(RAIL, /readonly property bool noResults: appSearch\.text\.length > 0 && shown\.length === 0/);
    assert.match(RAIL, /text: qsTr\("No results found"\)/);
    assert.match(RAIL, /text: qsTr\("Search in Store"\)/);
    assert.match(RAIL, /function go\(\) \{ const q = appSearch\.text\.trim\(\); moreApps\.close\(\); root\.storeSearchRequested\(q\) \}/);
    const main = readFileSync(new URL("../qml/Main.qml", import.meta.url), "utf8");
    assert.match(main, /onStoreSearchRequested: query => \{ window\.needStore\(\)\.showSearch\(query\); rail\.pick\("add"\) \}/);
    assert.match(main, /hubPinned: mtmaHub\.pinned\.length/);
    const store = readFileSync(new URL("../qml/StoreView.qml", import.meta.url), "utf8");
    assert.match(store, /function showSearch\(q\) \{ home\(\); search\.text = q \}/);
});
