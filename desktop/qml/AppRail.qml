pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Effects
import QtQuick.Window
import "app_tile.mjs" as AppTile

// Left app bar: icon-only buttons on a 44 px pitch, selected one marked by a
// 3 px brand bar and a filled brand-coloured icon.
Rectangle {
    id: root
    property string current: "chat"
    /// No app shown as chosen (Teams' Create team and Join a team pages).
    property bool noneChosen: false
    /// "Collapse app bar": the rail folds away, as in Teams.
    property bool collapsed: false
    /// Teams' "Show app names": labels under the icons (56 px items).
    property bool showNames: false
    /// Teams' "Auto collapse app bar": it folds away once you pick an app.
    property bool autoCollapse: false
    /// Teams' Separate view: a Teams app after Chat (Ctrl+3), the rest
    /// moved down one; Chat and Teams share the chat view.
    property bool split: false
    property string collabPane: "chats"
    signal collabPicked(string pane)
    /// A personal account (Teams for personal use): Teams free's own bar
    /// (personalApps), no app menus, no Store or View more apps, and its
    /// Upgrade button at the bottom.
    property bool personal: false
    /// What Upgrade shows (ECS core.isPremiumButtonInAppBarEnabled).
    property bool upgradeShown: true
    /// The room the other-accounts hub takes at the bottom.
    property real bottomReserve: 0
    /// The orgs pinned to the bar from that hub (each a tile over it):
    /// Teams keeps a tile's room under the bar for each edge its hub pins,
    /// one with none (barFit).
    property int hubPinned: 0
    signal upgradeRequested()
    /// Teams free's app bar (Teams desktop 26304 and teams.live.com,
    /// 2026-11-28; its app ids): Chat, Meet, People, Copilot, Communities,
    /// Calendar and Activity, fixed (no app menu, no Store). OST shows the
    /// ones it can open: Copilot is Teams' upsell page for an account
    /// without a Microsoft 365 plan and Communities its retirement page;
    /// Meet and Calendar (TASK-0298/0299) and People (TASK-0295) are
    /// Teams free's own views; an app without one stays off the bar
    /// (personalReady).
    readonly property var personalApps: [
        { key: "chat", icon: "chat", label: qsTr("Chat"), appId: "86fcd49b-61a2-4701-b771-54728cd291fb" },
        { key: "meet", icon: "video-24", label: qsTr("Meet"), appId: "40472f6e-248f-4599-842c-ff3ed8f0ae34" },
        { key: "people", icon: "contact-card-24", label: qsTr("People"), appId: "40472f6e-248f-4599-842c-ff3ed8f0ae35" },
        // Teams draws Copilot's colour mark, not a glyph.
        { key: "tfl-copilot", image: "https://tflteams.public.onecdn.static.microsoft/evergreen-assets/fre/monetization/copilot.png", label: qsTr("Copilot"), appId: "43a6e7fb-bd10-4c0a-b02e-6a9c86ba272a" },
        { key: "tfl-communities", icon: "people-community-24", label: qsTr("Communities"), appId: "3b95919f-59d8-4441-a975-2a8c2643c852" },
        { key: "calendar", icon: "calendar", label: qsTr("Calendar"), appId: "ef56c0de-36fc-4ef8-b417-3d82ba9d073c" },
        { key: "activity", icon: "alert", label: qsTr("Activity"), appId: "14d6962d-6eeb-4f48-8890-de55454bb136" }
    ]
    /// The personal apps OST has a view for (false: left off the bar).
    property var personalReady: ({ meet: true, people: true, calendar: true })
    readonly property var personalEntries: personalApps.filter(a => personalReady[a.key] !== false)
    /// The app bar menu's Pin / Unpin (Events).
    signal pinRequested(string key, bool on)
    /// The app bar menu of an app Teams hosts (measured on winpc
    /// 2026-11-20: Open in new window, About, Share app, …): its window,
    /// its details, sharing it.
    signal popOutRequested(string key)
    /// The pointer came onto an app's tile or View more apps row.
    signal appHovered(string key)
    signal aboutRequested(string key)
    signal shareRequested(string key)
    /// The apps whose personal page OST hosts as Teams does (key → app id).
    readonly property var hostedIds: ({
        whiteboard: "95de633a-083e-42f5-b444-a4295d8e9314", planner: "com.microsoft.teamspace.tab.planner",
        onenote: "0d820ecd-def2-4297-adad-78056cde7c78", clipchamp: "com.microsoftstream.embed.skypeteamstab",
        shifts: "42f6c1da-a241-483a-a3cc-4f5be9185951", avatars: "96a116ab-6847-4d22-90f3-f4dd6af74938"
    })
    /// Asked before an app is picked (Main's leaving: the multiselect
    /// speedbump while messages are being picked to forward); it calls
    /// back to go on.
    property var leaveGuard: null
    function pick(key) {
        if (leaveGuard && key !== current) { leaveGuard(() => pickNow(key)); return }
        pickNow(key)
    }
    function pickNow(key) {
        if (split && (key === "chat" || key === "teams")) collabPicked(key === "teams" ? "teams" : "chats")
        else current = key
        if (autoCollapse) collapsed = true
    }
    property int unreadChats: 0
    property int unreadActivity: 0
    /// The separate view's Teams app: channels' unread @mentions and
    /// unread followed threads (Teams' 2026 badge model).
    property int unreadTeams: 0
    color: root.th.chrome
    width: collapsed ? 0 : root.th.railWidth
    visible: !collapsed
    clip: true

    readonly property var extraApps: [
        { key: "planner", icon: "clipboard-task-list-ltr-24", label: qsTr("Planner"), keys: "" },
        { key: "people", icon: "people-20", label: qsTr("People"), keys: "" },
        { key: "onenote", icon: "notebook-20", label: qsTr("OneNote"), keys: "" },
        { key: "whiteboard", icon: "board-20", label: qsTr("Whiteboard"), keys: "" },
        { key: "clipchamp", icon: "video", label: qsTr("Clipchamp"), keys: "" },
        { key: "shifts", icon: "calendar-clock-20", label: qsTr("Shifts"), keys: "" },
        // An app from Teams' store shows its own outline icon (the
        // manifest's), tinted as the rail's glyphs are.
        { key: "avatars", icon: "person-20", iconUrl: avatarHost.app.outline || "", label: qsTr("Avatars"), keys: "" },
        { key: "help", icon: "question-circle-20", label: qsTr("Help"), keys: "" },
        { key: "events", icon: "ticket-diagonal-20", label: qsTr("Events"), keys: "" },
        { key: "recaps", icon: "arrow-counterclockwise-20", label: qsTr("Meeting Recaps"), keys: "" },
        // A Word, Excel or PowerPoint file open in Office for the web takes
        // the slot as its app (Teams' "Teams" choice).
        { key: "office", icon: "document-20", label: officeLabel || qsTr("Office", "nova:k71egteo9"), keys: "" }
    ]
    property string officeLabel: ""
    /// Your personal apps as Teams keeps them (api::app_bar: your
    /// aggregated entitlements with isAppBarPinned / appBarOrder): the bar
    /// shows the pinned ones by order, View more apps the rest. Empty until
    /// loaded; Teams' default bar shows meanwhile.
    property var barApps: []
    signal barChangeRequested(string appId, string op, int target)
    signal uninstallRequested(string appId, string name)
    signal customizeRequested()
    signal newMessageRequested(bool inWindow)
    signal blockBotRequested(string chatId, bool block)
    /// The apps OST draws itself that open in a window of their own
    /// (CoreAppWindow): Teams' own apps its ECS core.allowedCoreAppsPopOut
    /// names (simple collab, chat, channel, activity, calling, events), and
    /// OneDrive, a platform app with a personal tab, which Teams pops out
    /// as such (Extensibility enablePersonalAppsPopOut; TASK-0402), and
    /// Calendar, which Teams pops out through Calendar's own app bar action
    /// (TASK-0414).
    readonly property var coreWindowKeys: ["chat", "teams", "activity", "calls", "events", "onedrive", "calendar"]
    /// A bot app's 1:1 chat with you, if you have one (Teams offers Block
    /// bot conversation only then; Unblock when its messaging is off).
    /// Blocks changed here since the bar loaded ({chat id: blocked}).
    property var botBlocks: ({})
    function botChat(a) {
        if (!a || !a.bot_chat) return null
        const b = botBlocks[a.bot_chat]
        return { id: a.bot_chat, messagingDisabled: b === undefined ? !!a.bot_blocked : b }
    }
    /// Teams' own apps' ids (async-entry module 318854) → OST's views.
    readonly property var coreKeys: ({
        "14d6962d-6eeb-4f48-8890-de55454bb136": "activity", "3b64df9d-7e97-4d9c-ac5c-2e0a5d8e6f40": "chat",
        "86fcd49b-61a2-4701-b771-54728cd291fb": "chat", "2a84919f-59d8-4441-a975-2a8c2643b741": "teams",
        "ef56c0de-36fc-4ef8-b417-3d82ba9d073c": "calendar", "20c3440d-c67e-4420-9f80-0e50c39693df": "calls",
        "5af6a76b-40fc-4ba1-af29-8f49b08e44fd": "onedrive", "b5abf2ae-c16b-4310-8f8a-d3bcdb52f162": "copilot",
        "a63f7012-8cc9-42d5-99c3-e35f526fab17": "events", "7831feaf-c4c4-4669-ba64-ce4ea0b56d31": "people",
        "981bbfd0-5eb8-4393-8158-bfff69d2d6b5": "recaps", "5a0e35f9-d3c8-45b6-9dd9-983ab47f1b83": "help",
        "ac40aa4a-fef1-4896-aea2-46d1c14dbfd5": "add"
    })
    // Teams' names for its own apps (the definitions say "Calling", "Meet").
    readonly property var coreLabels: ({
        activity: qsTr("Activity"), chat: qsTr("Chat"), teams: qsTr("Teams"), calendar: qsTr("Calendar"), calls: qsTr("Calls"),
        onedrive: qsTr("OneDrive"), events: qsTr("Events"), people: qsTr("People"), recaps: qsTr("Meeting Recaps"), copilot: qsTr("Copilot")
    })
    // The rail glyphs of the apps OST draws itself.
    readonly property var glyphs: ({
        activity: "alert", chat: "chat", teams: "people-team", calendar: "calendar", calls: "call", onedrive: "onedrive",
        events: "ticket-diagonal-20", people: "people-20", recaps: "arrow-counterclockwise-20", help: "question-circle-20"
    })
    /// The view an app opens in OST: Teams' own apps natively, the apps
    /// Teams hosts in OST's TeamsJS host (a key of hostedIds, else
    /// "app:<id>").
    function keyOf(id) {
        const l = (id || "").toLowerCase()
        if (coreKeys[l]) return coreKeys[l]
        for (const k in hostedIds) if (hostedIds[k].toLowerCase() === l) return k
        return "app:" + l
    }
    function idOf(key) {
        if (key.indexOf("app:") === 0) return key.substring(4)
        if (hostedIds[key]) return hostedIds[key]
        const own = barApps.find(a => keyOf(a.id) === key && inView(a.id))
        return own ? own.id : ""
    }
    function barApp(key) { const id = idOf(key).toLowerCase(); return id ? barApps.find(a => a.id.toLowerCase() === id) || null : null }
    // Chat and Teams are separate apps only in Teams' Separate view; the
    // unified one is "simple collab".
    function inView(id) {
        const l = id.toLowerCase()
        if (l === "3b64df9d-7e97-4d9c-ac5c-2e0a5d8e6f40") return !split
        if (l === "86fcd49b-61a2-4701-b771-54728cd291fb" || l === "2a84919f-59d8-4441-a975-2a8c2643b741") return split
        return true
    }
    function isPinnedApp(a) { return a.order !== null && a.order !== undefined }
    // An app OST has no glyph for shows what Teams' tile shows
    // (app_tile.mjs): an app that isn't core (Shifts, Loop, Avatars) its
    // outline icon, tinted; a core app its colour icon as it is.
    function entryFor(a) {
        const key = keyOf(a.id)
        const glyph = glyphs[key]
        const own = glyph ? { outline: "", color: "" } : AppTile.barIcon(a)
        return { key: key, appId: a.id, icon: glyph || "apps-20", iconUrl: own.outline,
                 image: own.color, imageSize: own.color ? 20 : 24,
                 label: coreLabels[key] || a.name, keys: "", app: a }
    }
    /// The pinned apps on the bar, in Teams' order (Store keeps its own
    /// place after them).
    readonly property var pinnedEntries: barApps.filter(a => isPinnedApp(a) && inView(a.id) && keyOf(a.id) !== "add")
        .sort((a, b) => a.order - b.order).map(a => entryFor(a))
    /// The unpinned apps (View more apps), in Teams' order.
    readonly property var flyoutApps: barApps.filter(a => a.flyout && !isPinnedApp(a) && inView(a.id) && keyOf(a.id) !== "add")
    /// Apps pinned to the bar before your apps load (Events' Pin app).
    property var pinned: settingsBackend.setting("eventsAppPinned") === "true" ? ["events"] : []
    // Teams' default bar until your apps load.
    // (A personal account's bar is personalEntries.)
    readonly property var defaultApps: (split ? [
        { key: "activity", icon: "alert", label: qsTr("Activity") },
        { key: "chat", icon: "chat", label: qsTr("Chat") },
        { key: "teams", icon: "people-team", label: qsTr("Teams") },
        { key: "calendar", icon: "calendar", label: qsTr("Calendar") },
        { key: "calls", icon: "call", label: qsTr("Calls") },
        { key: "onedrive", icon: "onedrive", label: qsTr("OneDrive") },
    ] : [
        { key: "activity", icon: "alert", label: qsTr("Activity") },
        { key: "chat", icon: "chat", label: qsTr("Chat") },
        { key: "calendar", icon: "calendar", label: qsTr("Calendar") },
        { key: "calls", icon: "call", label: qsTr("Calls") },
        { key: "onedrive", icon: "onedrive", label: qsTr("OneDrive") },
    ]).concat(extraApps.filter(a => pinned.indexOf(a.key) >= 0))
    // Teams' shortcuts: Ctrl+1 … the bar's apps in order.
    readonly property var barEntries: (personal ? personalEntries : barApps.length ? pinnedEntries : defaultApps)
        .map((a, i) => Object.assign({}, a, { keys: i < 9 ? "Ctrl+" + (i + 1) : "" }))
    /// The entry the bar draws for `key`: a pinned app's own, else that
    /// app's (null: not an app the bar can show).
    function entryOf(key) {
        const b = barEntries.find(e => e.key === key)
        if (b) return b
        const a = barApp(key)
        return a ? entryFor(a) : extraApps.find(e => e.key === key) || null
    }
    /// How many of barEntries the bar shows and its extra tile under them
    /// (app_tile.mjs barLayout, Teams' overflowIndex and hoistedItem):
    /// the pinned apps that fit the window, and the app in use while the
    /// bar doesn't show it, so it leaves as soon as you pick another app.
    /// Worked out again from what the bar showed whenever the app in use,
    /// the window or the bar changes.
    property var layout: ({ shown: -1, hoisted: "" })
    /// The app in use as the bar marks it: in Separate view Chat and
    /// Teams share the chat view (current "chat"), told apart by the pane.
    readonly property string activeKey: split && current === "chat" && collabPane === "teams" ? "teams" : current
    readonly property var layoutInputs: [activeKey, height, barEntries, showNames, storeUnpinned, hubPinned, personal]
    onLayoutInputsChanged: relayout()
    Component.onCompleted: relayout()
    function relayout() {
        if (personal) { layout = { shown: barEntries.length, hoisted: "" }; return }
        layout = AppTile.barLayout(barEntries.map(a => a.key), activeKey, {
            space: height, tile: showNames ? 56 : 44, anchored: storeUnpinned ? 0 : 1, accounts: 1 + hubPinned,
            anchoredKeys: ["add", "more"], isApp: k => !!entryOf(k)
        }, layout.shown)
    }
    /// The pinned apps the bar shows, and those that don't fit (View more
    /// apps lists them first).
    readonly property var shownEntries: layout.shown < 0 ? barEntries : barEntries.slice(0, layout.shown)
    readonly property var overflowEntries: layout.shown < 0 ? [] : barEntries.slice(layout.shown)
    readonly property var hoistedEntries: layout.hoisted ? [entryOf(layout.hoisted)].filter(e => !!e) : []
    readonly property string hoistedKey: hoistedEntries.length ? hoistedEntries[0].key : ""
    /// Store's Unpin (Teams' appBar client preference isStoreUnpinned, kept
    /// on this device): Store then sits at the end of View more apps.
    property bool storeUnpinned: settingsBackend.setting("appBarStoreUnpinned") === "true"
    function setStoreUnpinned(on) { settingsBackend.setSetting("appBarStoreUnpinned", on ? "true" : "false"); storeUnpinned = on }
    // The extra tile sits under an inset divider (Teams' Divider, margin
    // 2 px above and below: the tile 5 px lower, measured on testpc1).
    readonly property var apps: personal ? barEntries : shownEntries.concat(hoistedEntries.length ? [{ key: "", divider: true, label: "", icon: "", keys: "" }] : [])
        .concat(hoistedEntries).concat(storeUnpinned ? [] : [
        { key: "add", icon: "add-app", label: qsTr("Store"), keys: "", store: true }]).concat([
        { key: "more", icon: "more", label: qsTr("View more apps"), keys: "" },
    ])
    /// Teams' "Open 1st app on app bar" … (Ctrl+1 …), shown or not.
    function pickAt(i) { if (i < barEntries.length) pick(barEntries[i].key) }
    // An app opened from View more apps (or a link, or Back) shows on the
    // bar only while it's in use (hoistedEntries), as in Teams.
    function openApp(key) {
        if (leaveGuard && key !== current) { leaveGuard(() => openAppNow(key)); return }
        openAppNow(key)
    }
    function openAppNow(key) {
        // A pinned app (a search's pinned row, or one that doesn't fit)
        // as its tile picks it.
        if (barEntries.some(a => a.key === key)) pickNow(key)
        else current = key
    }
    /// The app bar menu of an app, as Teams builds it (TileContextMenu,
    /// measured on winpc 2026-11-20): Open in new window | About, Share
    /// app, the app's own actions | Move up, Move down, Pin or Unpin |
    /// Uninstall | Customize app bar. View more apps' rows have no
    /// Customize app bar and no moves.
    function menuFor(entry, inBar) {
        const a = entry.app || barApp(entry.key)
        const groups = []
        // (Teams free's app bar has no app menu.)
        if (entry.key === "more" || entry.divider || personal) return []
        if (entry.store) return inBar
            ? [[{ key: "unpinStore", label: qsTr("Unpin"), icon: "nmc-unpin" }], [{ key: "customize", label: qsTr("Customize app bar"), icon: "nmc-settings" }]]
            : [[{ key: "pinStore", label: qsTr("Pin"), icon: "nmc-pin" }]]
        // OST opens a hosted app's page in a window of its own, and the
        // apps of coreWindowKeys (Teams' core pop-outs and OneDrive).
        if (!!hostedIds[entry.key] || entry.key.indexOf("app:") === 0 || entry.key === "copilot" || coreWindowKeys.indexOf(entry.key) >= 0)
            groups.push([{ key: "popOut", label: qsTr("Open in new window"), icon: "open-window-20" }])
        const g2 = []
        if (a && !a.core) {
            g2.push({ key: "about", label: qsTr("About"), icon: "info-20" })
            g2.push({ key: "share", label: qsTr("Share app"), icon: "share-invite-20" })
            const bc = botChat(a)
            if (bc) g2.push(bc.messagingDisabled
                ? { key: "unblockBot", label: qsTr("Unblock bot conversation"), icon: "prohibited-20" }
                : { key: "blockBot", label: qsTr("Block bot conversation"), icon: "prohibited-20" })
        }
        if (entry.key === "chat") {
            g2.push({ key: "newMessage", label: qsTr("New message"), icon: "compose-20", keys: "Ctrl+N" })
            g2.push({ key: "newMessageWindow", label: qsTr("New message in new window"), icon: "window-new-24", keys: "Ctrl+Shift+N" })
        }
        if (g2.length) groups.push(g2)
        const g3 = []
        const on = a ? isPinnedApp(a) : pinned.indexOf(entry.key) >= 0
        if (inBar && on && barApps.length) {
            const i = barEntries.findIndex(e => e.key === entry.key)
            if (i > 0) g3.push({ key: "up", label: qsTr("Move up"), icon: "arrow-up-20" })
            if (i >= 0 && i < barEntries.length - 1) g3.push({ key: "down", label: qsTr("Move down"), icon: "arrow-down-20" })
        }
        if (a || entry.key === "events")
            g3.push(on ? { key: "unpin", label: qsTr("Unpin"), icon: "nmc-unpin" } : { key: "pin", label: qsTr("Pin"), icon: "nmc-pin" })
        if (g3.length) groups.push(g3)
        if (a && a.can_uninstall) groups.push([{ key: "uninstall", label: qsTr("Uninstall"), icon: "delete-20" }])
        if (inBar) groups.push([{ key: "customize", label: qsTr("Customize app bar"), icon: "nmc-settings" }])
        return groups
    }
    function flatMenu(groups) {
        const out = []
        groups.forEach((g, i) => { if (i > 0) out.push({ separator: true }); g.forEach(e => out.push(e)) })
        return out
    }
    function runMenu(entry, k) {
        const a = entry.app || barApp(entry.key)
        const id = a ? a.id : idOf(entry.key)
        if (k === "unpinStore" || k === "pinStore") setStoreUnpinned(k === "unpinStore")
        else if (k === "popOut") popOutRequested(entry.key)
        else if (k === "about") aboutRequested(entry.key)
        else if (k === "share") shareRequested(entry.key)
        else if (k === "newMessage") newMessageRequested(false)
        else if (k === "newMessageWindow") newMessageRequested(true)
        else if (k === "customize") customizeRequested()
        else if (k === "blockBot" || k === "unblockBot") { const bc = botChat(a); if (bc) blockBotRequested(bc.id, k === "blockBot") }
        else if (k === "uninstall") uninstallRequested(id, a ? a.name : entry.label)
        else if (k === "pin" || k === "unpin") {
            if (!a) { pinRequested(entry.key, k === "pin"); return }
            barChangeRequested(id, k, 0)
        } else if (k === "up" || k === "down") {
            // Teams moves an app to its neighbour's place (reorderApp).
            const i = barEntries.findIndex(e => e.key === entry.key)
            const n = barEntries[k === "up" ? i - 1 : i + 1]
            if (n && n.app) barChangeRequested(id, "move", n.app.order)
        }
    }

    Rectangle { width: 1; height: parent.height; anchors.right: parent.right; color: root.th.edge }

    /// Keyboard focus on the app `from + step` away (dividers skipped), or
    /// the first app with `from` -1.
    function focusApp(from, step) {
        for (let i = from + step; i >= 0 && i < railRepeater.count; i += step) {
            const it = railRepeater.itemAt(i)
            if (it && it.enabled && it.visible) { it.forceActiveFocus(Qt.TabFocusReason); return true }
        }
        return false
    }
    function focusFirst() { return focusApp(-1, 1) }

    /// The bar's item for app `i` (harness --rail-reorder-test).
    function itemForTest(i) { return railRepeater.itemAt(i) }
    // The drag in progress (the dragged app's index, the pointer's y).
    property int dragFrom: -1
    property real dragY: 0
    /// The pinned app under `y` (in the bar's column), or -1.
    function appAt(y) {
        for (let i = 0; i < railRepeater.count; i++) {
            const it = railRepeater.itemAt(i)
            if (it && it.visible && y >= it.y && y < it.y + it.height) return movable(apps[i]) ? i : -1
        }
        return -1
    }
    /// A pinned app (not Store, not one shown only while it's open): what
    /// Move up / Move down move.
    function movable(entry) {
        if (!entry || entry.divider || entry.store) return false
        const a = entry.app || barApp(entry.key)
        return !!a && isPinnedApp(a)
    }
    /// Open an app from the bar (More apps opens its flyout).
    function activate(key) { if (key === "more") moreApps.open(); else pick(key) }
    /// (Theme through one property, for the bar's delegates.)
    readonly property Theme th: theme
    function dropAt(from, y) {
        dragFrom = -1
        const to = appAt(y)
        const a = apps[from], b = to >= 0 ? apps[to] : null
        if (!a || !b || to === from) return
        const appA = a.app || barApp(a.key), appB = b.app || barApp(b.key)
        if (appA && appB) barChangeRequested(appA.id, "move", appB.order)
    }
    // Where it would land: a 2 px brand line over that app's edge.
    Rectangle {
        readonly property int over: root.dragFrom >= 0 ? root.appAt(root.dragY) : -1
        readonly property Item at: over >= 0 && over !== root.dragFrom ? railRepeater.itemAt(over) : null
        visible: !!at
        z: 2; x: 8; width: root.width - 16; height: 2; radius: 1
        y: at ? (over > root.dragFrom ? at.y + at.height - 1 : at.y - 1) : 0
        color: root.th.brand
    }
    Column {
        id: railColumn
        y: 0
        width: parent.width
        spacing: root.showNames ? 0 : 4
        Repeater {
            id: railRepeater
            model: root.apps
            delegate: Item {
                id: railItem
                required property var modelData
                readonly property bool selected: !root.noneChosen && (root.split && (modelData.key === "chat" || modelData.key === "teams")
                    ? root.current === "chat" && root.collabPane === (modelData.key === "teams" ? "teams" : "chats")
                    : root.current === modelData.key)
                width: root.width; height: modelData.divider ? (root.showNames ? 5 : 1) : root.showNames ? 56 : 40
                enabled: !modelData.divider
                Rectangle { visible: !!railItem.modelData.divider; x: 12; width: parent.width - 24; height: 1; anchors.verticalCenter: parent.verticalCenter; color: root.th.divider }
                // With app names (Teams, measured): the chosen app's whole 68 x 56
                // item is filled, its bar 3 x 47, the label 10 px under the icon.
                Rectangle {
                    id: hcFill2
                    // High contrast fills the selected app's whole 68 x 44 item
                    // with #1AEBFF (Teams, measured), names or not.
                    visible: (root.showNames || root.th.highContrast) && (parent.selected || hover.hovered && root.showNames)
                    anchors.fill: parent
                    color: parent.selected ? root.th.hc(root.th.surface, root.th.hcHighlight) : root.th.hover
                }
                Rectangle {
                    visible: parent.selected
                    width: 3; height: root.showNames ? 47 : 32; radius: 2
                    anchors.verticalCenter: parent.verticalCenter
                    color: root.th.highContrast ? "#000000" : root.th.brand
                }
                Rectangle {
                    id: hcFill1
                    visible: !root.showNames
                    anchors.centerIn: parent
                    width: 40; height: 40; radius: root.th.radius
                    color: hover.hovered && !parent.selected ? root.th.hover : "transparent"
                }
                // A colour mark as it is, the same selected or not: Teams
                // free's Copilot 24 px; an app's colour icon 20 px (Teams'
                // tile image size).
                Image {
                    id: appColour
                    visible: !!railItem.modelData.image
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: root.showNames ? 8 + (24 - height) / 2 : (parent.height - height) / 2
                    width: railItem.modelData.imageSize || 24; height: width; sourceSize: Qt.size(48, 48)
                    source: { backend.emoticonsVersion; return backend.appPicture(railItem.modelData.image || "") }
                    asynchronous: true; smooth: true
                }
                FluentIcon {
                    visible: !railItem.modelData.iconUrl && !railItem.modelData.image
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: root.showNames ? 8 : (parent.height - height) / 2
                    size: 24
                    name: railItem.modelData.iconUrl || railItem.modelData.image ? "" : parent.selected ? railItem.modelData.icon + "-filled" : railItem.modelData.icon
                    // Teams' tile colour (app_tile.mjs): #616161, brand
                    // when selected (measured on testpc1 2026-12-05).
                    color: root.th.onFill([hcFill1, hcFill2], AppTile.tint(parent.selected, root.th))
                }
                Image {
                    id: appOutline
                    visible: false
                    width: 20; height: 20
                    source: { backend.emoticonsVersion; return backend.appPicture(railItem.modelData.iconUrl || "") }
                    asynchronous: true
                    sourceSize: Qt.size(48, 48)
                    smooth: true
                    layer.enabled: true
                }
                // (The icon's shape as a mask over the glyph colour.)
                Rectangle {
                    id: appOutlineFill
                    visible: false
                    width: 20; height: 20
                    color: root.th.onFill([hcFill1, hcFill2], AppTile.tint(parent.selected, root.th))
                    layer.enabled: true
                }
                MultiEffect {
                    visible: !!railItem.modelData.iconUrl
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: root.showNames ? 10 : (parent.height - height) / 2
                    // Teams draws an app's outline icon 20 px (its manifest's
                    // smallImage, tinted by an SVG filter).
                    width: 20; height: 20
                    source: appOutlineFill
                    maskEnabled: true
                    maskSource: appOutline
                    // The icon's alpha as is (Teams' mask-image), edges
                    // soft: a smoothstep from 0 to 1. MultiEffect's
                    // defaults make any non-zero alpha opaque, which drew
                    // Shifts' cut-out clock hand thin and its corners hard.
                    maskThresholdMin: 0.5
                    maskSpreadAtMin: 1.0
                }
                Text {
                    visible: root.showNames && railItem.modelData.key !== "more"
                    x: 4; y: 34; width: parent.width - 8
                    horizontalAlignment: Text.AlignHCenter
                    elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: railItem.modelData.label
                    font.family: root.th.font; font.pixelSize: 10; lineHeight: 14; lineHeightMode: Text.FixedHeight
                    color: root.th.onFill([hcFill1, hcFill2], parent.selected ? root.th.brand : root.th.textSecondary)
                }
                Rectangle {
                    id: hcFill3
                    readonly property int count: railItem.modelData.key === "chat" ? root.unreadChats
                        : railItem.modelData.key === "activity" ? root.unreadActivity
                        : railItem.modelData.key === "teams" && root.split ? root.unreadTeams : 0
                    visible: count > 0
                    x: parent.width / 2 + 4; y: 6
                    width: Math.max(16, badgeText.implicitWidth + 8); height: 16; radius: 8
                    color: root.th.badge
                    border.color: root.th.chrome; border.width: 1
                    Text {
                        id: badgeText
                        anchors.centerIn: parent
                        textFormat: Text.PlainText
                        text: parent.count
                        color: root.th.onFill(hcFill3, "white")
                        font.family: root.th.font; font.pixelSize: root.th.caption; font.weight: Font.DemiBold
                    }
                }
                // The pointer on a web app's tile: Qt WebEngine loads (Main).
                HoverHandler { id: hover; onHoveredChanged: if (hovered) root.appHovered(railItem.modelData.key) }
                // (One path for a click and an assistive technology's press:
                // TASK-0662. A touch has no hover: the press, before the tap.)
                function activate() { if (!railItem.modelData.divider) root.activate(railItem.modelData.key) }
                TapHandler { onPressedChanged: if (pressed) root.appHovered(railItem.modelData.key); onTapped: railItem.activate() }
                // Keyboard (Teams' app bar: Ctrl+F6 lands on its first app;
                // Up / Down move, Enter or Space opens, the 2 px ring).
                Rectangle {
                    visible: railItem.activeFocus
                    anchors.centerIn: parent
                    width: 44; height: 44; radius: root.th.radius
                    color: "transparent"; border.color: root.th.text; border.width: 2
                }
                // Teams' drag to reorder (its app bar's sortable list): a
                // pinned app dragged up or down takes the place of the app
                // it's dropped on, as Move up / Move down do (reorderApp).
                DragHandler {
                    id: reorderDrag
                    enabled: root.movable(railItem.modelData)
                    target: null
                    xAxis.enabled: false
                    onActiveChanged: {
                        if (active) { root.dragFrom = railItem.index; return }
                        root.dropAt(railItem.index, railItem.mapToItem(railItem.parent, 0, centroid.position.y).y)
                    }
                    onCentroidChanged: if (active) root.dragY = railItem.mapToItem(railItem.parent, 0, centroid.position.y).y
                }
                Keys.onUpPressed: root.focusApp(railItem.index, -1)
                Keys.onDownPressed: root.focusApp(railItem.index, 1)
                Keys.onReturnPressed: root.activate(railItem.modelData.key)
                Keys.onEnterPressed: root.activate(railItem.modelData.key)
                Keys.onSpacePressed: root.activate(railItem.modelData.key)
                required property int index
                // Teams' app bar menu (TileContextMenu): beside the bar,
                // centred on the tile ("after", align center), kept in the
                // window.
                TapHandler {
                    enabled: railItem.modelData.key !== "more"
                    acceptedButtons: Qt.RightButton
                    onTapped: railItem.openMenu()
                }
                function openMenu() {
                    railMenu.entries = root.flatMenu(root.menuFor(modelData, true))
                    if (!railMenu.entries.length) return
                    railMenu.parent = root.Window.contentItem
                    const p = railItem.mapToItem(root.Window.contentItem, 0, 0)
                    railMenu.x = p.x + root.width
                    railMenu.y = Math.max(0, Math.min(p.y + railItem.height / 2 - railMenu.implicitHeight / 2, root.Window.height - railMenu.implicitHeight))
                    railMenu.open()
                }
                MenuPopup {
                    id: railMenu
                    property var entries: []
                    items: entries
                    onPicked: i => root.runMenu(railItem.modelData, entries[i].key)
                }
                function menuForTest() { openMenu(); return railMenu.entries.map(e => e.separator ? "|" : e.label) }
                function closeMenu() { railMenu.close() }
                function pickForTest(label) { const i = railMenu.entries.findIndex(e => e.label === label); if (i < 0) return false; railMenu.close(); root.runMenu(modelData, railMenu.entries[i].key); return true }
                ToolTipLabel { id: railTip; text: railItem.modelData.keys ? qsTr("%1 (%2)").arg(railItem.modelData.label).arg(railItem.modelData.keys) : railItem.modelData.label; shown: hover.hovered || railItem.tipShownForTest }
                property bool tipShownForTest: false
                function tipForTest() { return railTip }
                Accessible.role: modelData.divider ? Accessible.Separator : Accessible.Button
                Accessible.name: modelData.keys ? qsTr("%1 (%2)").arg(modelData.label).arg(modelData.keys) : modelData.label
                Accessible.onPressAction: railItem.activate()
            }
        }
    }

    // Teams free's Upgrade (data-testid premium-upgrade-button; Teams
    // desktop 26304, 2026-11-28): the diamond at the bottom of the bar,
    // over the other-accounts hub, 68 x 44 like the apps; it opens
    // Settings ▸ Plans and upgrades and Teams' purchase offer.
    Item {
        id: upgrade
        visible: root.personal && root.upgradeShown
        width: root.width; height: 44
        y: root.height - root.bottomReserve - height - 4
        Rectangle {
            anchors.centerIn: parent
            width: 40; height: 40; radius: root.th.radius
            color: uh.hovered ? root.th.hover : "transparent"
        }
        FluentIcon {
            anchors.centerIn: parent
            size: 24
            name: uh.hovered ? "premium-24-filled" : "premium-24"
            color: uh.hovered ? root.th.brand : root.th.icon
        }
        HoverHandler { id: uh; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.upgradeRequested() }
        ToolTipLabel { text: qsTr("Upgrade"); shown: uh.hovered }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Upgrade")
        Accessible.onPressAction: root.upgradeRequested()
    }
    function upgradeForTest() { return upgrade }

    // View more apps: Teams' flyout (measured on winpc 2026-11-20): 300
    // wide, centred on the button and kept in the window; a 268 x 32 search
    // box 15 in and 13 down; your unpinned apps in Teams' order, rows 269 x
    // 40 on a 42 px pitch (eight in view, the rest scroll), each the app's
    // colour icon (Teams' own apps a bordered glyph tile) and its name; an
    // unpinned Store last under a divider. Each row has the app's menu.
    readonly property var fallbackFlyout: [
        { key: "shifts", label: qsTr("Shifts"), icon: "calendar-clock-20" },
        { key: "planner", label: qsTr("Planner"), icon: "clipboard-task-list-ltr-24" },
        { key: "onenote", label: qsTr("OneNote"), icon: "notebook-20" },
        { key: "help", label: qsTr("Help"), icon: "question-circle-20" },
        { key: "clipchamp", label: qsTr("Clipchamp"), icon: "video" },
        { key: "whiteboard", label: qsTr("Whiteboard"), icon: "board-20" },
        { key: "events", label: qsTr("Events"), icon: "ticket-diagonal-20" },
        { key: "people", label: qsTr("People"), icon: "people-20" },
        { key: "avatars", label: qsTr("Avatars"), icon: "person-20" }
    ]
    readonly property var flyoutEntries: barApps.length
        ? flyoutApps.map(a => { var e = entryFor(a); return Object.assign(e, { tile: AppTile.flyoutTile(a, glyphs[e.key]) }) })
        : fallbackFlyout
    /// A bar tile as a View more apps row (its colour icon, as the
    /// flyout draws a platform app).
    function flyoutRow(e) { return e.app ? Object.assign({}, e, { tile: AppTile.flyoutTile(e.app, glyphs[e.key]) }) : e }
    /// View more apps' rows for `query`: the pinned apps that don't fit
    /// and your unpinned apps, but the one in use; a search finds any app
    /// (app_tile.mjs moreAppsRows).
    function moreAppsFor(query) {
        return AppTile.moreAppsRows({
            overflow: overflowEntries.map(e => flyoutRow(e)),
            flyout: flyoutEntries, bar: barEntries.map(e => flyoutRow(e)), hoisted: hoistedEntries.map(e => flyoutRow(e)),
            anchored: storeUnpinned ? [] : [{ key: "add", icon: "add-app", label: qsTr("Store"), store: true }]
        }, hoistedKey, query)
    }
    /// View more apps' rows' keys for `query` (harness); `type` also
    /// types it into the open flyout's search box.
    function moreAppsRowsForTest(query, type) { if (type) appSearch.text = query; return moreAppsFor(query).map(e => e.divider ? "|" : e.key) }
    /// The open flyout as drawn (harness): its height, the list's, the
    /// clear button's and No results found's state.
    function flyoutStateForTest() {
        return { open: moreApps.opened, height: moreApps.height, list: listView.visible ? listView.height : 0, fits: moreApps.fits, cap: moreApps.cap,
                 clear: clearSearch.visible, noResults: moreApps.noResults, store: storeRow.visible, text: appSearch.text }
    }
    function clearSearchForTest() { clearSearch.clear() }
    function searchInStoreForTest() { searchInStore.go() }
    /// Search in Store (No results found): the Store's search for `query`.
    signal storeSearchRequested(string query)
    function openFlyout() { moreApps.open() }
    function repeaterForTest() { return railRepeater }
    function closeMenusForTest() {
        for (let i = 0; i < railRepeater.count; i++) { const it = railRepeater.itemAt(i); if (it) it.closeMenu() }
        flyoutMenu.close(); moreApps.close()
    }
    Popup {
        id: moreApps
        parent: root.Window.contentItem
        x: root.width
        // Centred on View more apps, kept in the window.
        function place() {
            let button = null
            for (let i = 0; i < railRepeater.count; i++) { const it = railRepeater.itemAt(i); if (it && it.modelData.key === "more") button = it }
            if (!button) return
            const p = button.mapToItem(root.Window.contentItem, 0, 0)
            y = Math.max(8, Math.min(p.y + button.height / 2 - height / 2, root.Window.height - height - 8))
        }
        onAboutToShow: place()
        onHeightChanged: if (visible) place()
        width: 300; padding: 0
        height: listView.y + listView.height + (storeRow.visible ? 1 + 8 + 42 : 0) + 11
        // The list's height (app_tile.mjs flyoutListCap / Fits): Teams'
        // 420 px, at most half the window, fitting its rows only while
        // there are fewer than 10 apps to list without a search, so a
        // search keeps the flyout's height. (Teams' list box starts 4 px
        // above OST's first row.)
        readonly property real cap: AppTile.flyoutListCap(root.Window.height) - 4
        readonly property bool noResults: appSearch.text.length > 0 && shown.length === 0
        readonly property bool fits: AppTile.flyoutListFits(root.moreAppsFor("").filter(e => !e.divider).length, noResults)
        onOpened: { appSearch.text = ""; appSearch.forceActiveFocus() }
        background: FluentSurface { depth: 16; radius: 8; color: root.th.menu }
        readonly property var shown: root.moreAppsFor(appSearch.text)
        contentItem: Item {
            // Teams' filled search box: grey, a brand line under it while
            // focused.
            Rectangle {
                x: 15; y: 13; width: 268; height: 32; radius: root.th.radius
                color: root.th.inputFilledDark
                Rectangle { visible: appSearch.activeFocus; anchors.bottom: parent.bottom; x: 1; width: parent.width - 2; height: 2; radius: 1; color: root.th.brand }
                FluentIcon { x: 8; anchors.verticalCenter: parent.verticalCenter; name: "search-20"; size: 16; color: root.th.textSecondary }
                TextInput {
                    id: appSearch
                    x: 32; width: (clearSearch.visible ? clearSearch.x - 4 : parent.width - 8) - x; anchors.verticalCenter: parent.verticalCenter
                    font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.text; clip: true
                    Text { visible: !appSearch.text; text: qsTr("Search apps"); color: root.th.textSecondary; font: appSearch.font }
                    // Escape empties a search first, then closes (Teams).
                    Keys.onEscapePressed: { if (appSearch.text) appSearch.text = ""; else moreApps.close() }
                    Accessible.name: qsTr("Search apps")
                }
                // Teams' clear button (a small transparent Button, Dismiss
                // 20, "Clear search"; testpc1: 24 x 24, 10 px in from the
                // box's end) while there is text: it empties the box and
                // focuses it.
                Rectangle {
                    id: clearSearch
                    function clear() { appSearch.text = ""; appSearch.forceActiveFocus() }
                    visible: appSearch.text.length > 0
                    x: parent.width - 10 - width; anchors.verticalCenter: parent.verticalCenter
                    width: 24; height: 24; radius: root.th.radius
                    color: "transparent"
                    FluentIcon {
                        anchors.centerIn: parent; size: 20
                        name: clearHover.hovered ? "dismiss-20-filled" : "dismiss-20"
                        color: clearHover.hovered ? root.th.brand : root.th.textStrong
                    }
                    HoverHandler { id: clearHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: clearSearch.clear() }
                    Accessible.role: Accessible.Button
                    Accessible.name: qsTr("Clear search")
                    Accessible.onPressAction: clear()
                }
            }
            ListView {
                id: listView
                x: 13; y: 55; width: 271
                height: moreApps.fits ? Math.max(40, Math.min(contentHeight, moreApps.cap)) : moreApps.cap
                visible: !moreApps.noResults
                clip: true; spacing: 2
                boundsBehavior: Flickable.StopAtBounds
                // (Rows only while the flyout is up: TASK-0492.)
                model: moreApps.visible ? moreApps.shown : []
                // A search's divider between the pinned apps and the rest
                // (Teams, measured on testpc1: 4 px under the row above, 4
                // above the next).
                delegate: Item {
                    id: slot
                    required property var modelData
                    readonly property Item row: flyoutRow
                    width: 269; height: modelData.divider ? 5 : 40
                    Rectangle { visible: !!slot.modelData.divider; x: 2; y: 2; width: 268; height: 1; color: root.th.dividerSoft }
                    FlyoutRow {
                        id: flyoutRow; visible: !slot.modelData.divider; entry: slot.modelData
                        onActivated: root.openFlyoutEntry(slot.modelData)
                        // The pointer on a web app's row: Qt WebEngine loads (Main).
                        onWarmUp: if (!slot.modelData.store) root.appHovered(slot.modelData.key)
                    }
                }
            }
            // Nothing found: Teams' "No results found", a divider and its
            // app acquisition link, "Search in Store", which opens the
            // Store's search for the text (measured on testpc1: the text
            // 17 in and 61 down, the divider at 93, the 32 px button at
            // 101, icon AddSquare 20 and the label in brand colour).
            Item {
                id: noResults
                visible: moreApps.noResults
                anchors.fill: parent
                Text {
                    x: 17; y: 61
                    textFormat: Text.PlainText
                    text: qsTr("No results found")
                    font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.textStrong
                }
                Rectangle { x: 17; y: 93; width: 266; height: 1; color: root.th.dividerSoft }
                Item {
                    id: searchInStore
                    function go() { const q = appSearch.text.trim(); moreApps.close(); root.storeSearchRequested(q) }
                    x: 17; y: 101; width: storeLink.x + storeLink.implicitWidth + 12; height: 32
                    FluentIcon { x: 0; anchors.verticalCenter: parent.verticalCenter; size: 20; name: storeHover.hovered ? "add-square-20-filled" : "add-square-20"; color: root.th.brand }
                    Text {
                        id: storeLink
                        x: 26; anchors.verticalCenter: parent.verticalCenter
                        textFormat: Text.PlainText
                        text: qsTr("Search in Store")
                        font.family: root.th.font; font.pixelSize: root.th.base; font.weight: Font.DemiBold; color: root.th.brand
                    }
                    HoverHandler { id: storeHover; cursorShape: Qt.PointingHandCursor }
                    TapHandler { onTapped: searchInStore.go() }
                    Accessible.role: Accessible.Button
                    Accessible.name: storeLink.text
                    Accessible.onPressAction: go()
                }
            }
            Rectangle { visible: storeRow.visible; x: 15; y: listView.y + listView.height + 4; width: 268; height: 1; color: root.th.dividerSoft }
            FlyoutRow {
                id: storeRow
                // An unpinned Store stays at the foot of a search unless
                // nothing is found (Teams).
                visible: root.storeUnpinned && (!appSearch.text || moreApps.shown.length > 0)
                x: 13; y: listView.y + listView.height + 9
                entry: ({ key: "add", icon: "add-app", label: qsTr("Store"), store: true })
                onActivated: root.openFlyoutEntry(storeRow.entry)
            }
        }
    }
    /// The open row menu of View more apps (Teams' flyout TileContextMenu).
    MenuPopup {
        id: flyoutMenu
        property var entry: null
        property var entries: []
        parent: root.Window.contentItem
        items: entries
        onPicked: i => { const e = entry, k = entries[i].key; moreApps.close(); root.runMenu(e, k) }
    }
    function flyoutMenuForTest(key) {
        const e = flyoutEntries.find(f => f.key === key) || (key === "add" ? { key: "add", label: qsTr("Store"), store: true } : null)
        if (!e) return []
        return flatMenu(menuFor(e, false)).map(x => x.separator ? "|" : x.label)
    }
    function flyoutPickForTest(key, label) {
        const e = flyoutEntries.find(f => f.key === key) || (key === "add" ? { key: "add", label: qsTr("Store"), store: true } : null)
        if (!e) return false
        const m = flatMenu(menuFor(e, false)).find(x => x.label === label)
        if (!m) return false
        runMenu(e, m.key)
        return true
    }
    /// A View more apps row's click: the flyout closes and the app (or the
    /// Store) opens.
    function openFlyoutEntry(e) {
        moreApps.close()
        if (e.store) root.pick("add")
        else root.openApp(e.key)
    }
    /// View more apps' rows as drawn (harness --onedrive-narrow-test).
    function flyoutRowsForTest() {
        const out = []
        for (let i = 0; i < listView.count; i++) { const r = listView.itemAtIndex(i); if (r && !r.modelData.divider) out.push(r.row.tileForTest()) }
        return out
    }
    component FlyoutRow: Rectangle {
        id: row
        property var entry: ({})
        function tileForTest() { return { label: entry.label, tile: tile.visible, at: [tile.x, Math.round(tile.y * 100) / 100, tile.width, tile.height], text: rowLabel.x } }
        width: 269; height: 40; radius: root.th.radius
        color: rowHover.hovered ? root.th.rowHover : "transparent"
        // A platform app's colour icon; Teams' own apps a 28 px tile with
        // a hairline edge around the glyph.
        Rectangle {
            visible: !row.entry.tile
            x: 4; anchors.verticalCenter: parent.verticalCenter
            width: 28; height: 28; radius: 6
            color: root.th.surface; border.color: root.th.stroke; border.width: 1
            FluentIcon { anchors.centerIn: parent; name: row.entry.icon || "apps-20"; size: 20; color: root.th.onFill(row, root.th.text) }
        }
        // A platform app's tile as Teams draws it (read on winpc
        // 2026-11-30, TASK-0402): its icon stretched over a 24 px <img> 4
        // in, on colorNeutralBackground2 (#FAFAFA), clipped to a squircle
        // (border-radius 50% with corner-shape squircle) with a 1 px
        // colorNeutralStrokeAlpha outline inside its edge.
        Item {
            id: tile
            visible: !!row.entry.tile
            x: 4; anchors.verticalCenter: parent.verticalCenter
            width: 24; height: 24
            Rectangle { anchors.fill: parent; color: root.th.pick("#FAFAFA", "#1F1F1F", "#000000") }
            Image {
                anchors.fill: parent; sourceSize: Qt.size(48, 48)
                source: { backend.emoticonsVersion; return backend.appPicture(row.entry.tile || "") }
                fillMode: Image.Stretch; smooth: true; asynchronous: true
            }
            RoundedCorners {
                anchors.fill: parent; squircle: true
                background: rowHover.hovered ? root.th.rowHover : root.th.menu
                outline: root.th.pick(Qt.rgba(0, 0, 0, 0.05), Qt.rgba(1, 1, 1, 0.1), "#FFFFFF")
            }
        }
        Text {
            id: rowLabel
            x: 40; width: parent.width - 48; anchors.verticalCenter: parent.verticalCenter
            textFormat: Text.PlainText
            text: row.entry.label || ""; elide: Text.ElideRight
            font.family: root.th.font; font.pixelSize: root.th.base; color: root.th.onFill(row, root.th.text)
        }
        HoverHandler { id: rowHover; cursorShape: Qt.PointingHandCursor; onHoveredChanged: if (hovered) row.warmUp() }
        // (Its user opens the entry, and loads Qt WebEngine ahead of a web
        // app's open: an inline component can't reach this file's root;
        // TASK-0662.)
        signal activated()
        /// The pointer on the row, or a press on it (TASK-0492).
        signal warmUp()
        function activate() { row.activated() }
        // (A touch has no hover: the press, before the tap.)
        TapHandler { onPressedChanged: if (pressed) row.warmUp(); onTapped: row.activate() }
        TapHandler {
            acceptedButtons: Qt.RightButton
            onTapped: ev => {
                flyoutMenu.entry = row.entry
                flyoutMenu.entries = root.flatMenu(root.menuFor(row.entry, false))
                if (!flyoutMenu.entries.length) return
                const p = row.mapToItem(root.Window.contentItem, ev.position.x, ev.position.y)
                flyoutMenu.x = p.x
                flyoutMenu.y = Math.max(0, Math.min(p.y - flyoutMenu.implicitHeight / 2, root.Window.height - flyoutMenu.implicitHeight))
                flyoutMenu.open()
            }
        }
        Accessible.role: Accessible.Button
        Accessible.name: entry.label || ""
        Accessible.onPressAction: row.activate()
    }

    // Teams' app bar tooltip (Fluent's Tooltip, "after" the button; read
    // over CDP in Teams 2026-11-29): 4 px right of the bar, centred on the
    // button, 28 tall; colorNeutralBackground1 with the depth-8 shadow,
    // radius 4, a 1 px transparent border and padding 4 11 6, 12/16 text; after Fluent's 250 ms. A popup,
    // so it shows over the list or pane beside the bar.
    component ToolTipLabel: ToolTip {
        id: tipBox
        property bool shown
        visible: shown
        delay: 250
        x: parent ? parent.width + 4 : 0
        y: parent ? (parent.height - height) / 2 : 0
        // (Fluent's padding inside its 1 px transparent border: 28 tall.)
        padding: 0
        leftPadding: 12; rightPadding: 12; topPadding: 5; bottomPadding: 7
        background: FluentSurface { depth: 8; radius: 4 }
        contentItem: Text {
            textFormat: Text.PlainText
            text: tipBox.text
            color: root.th.text
            font.family: root.th.font; font.pixelSize: root.th.small; lineHeight: 16; lineHeightMode: Text.FixedHeight
        }
    }
}
