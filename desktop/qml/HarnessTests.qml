import QtQuick

// The desktop test harness's QtTest-driven checks (KeysTest.qml and the
// others, docs/desktop.md "Test harness"), moved out of Main.qml: built in
// only with the test-harness feature (desktop/build.rs), and created by
// Main.qml (harnessTests) in its own context, so the ids it names are Main
// .qml's window's. Unlike HarnessTimers.qml it is made for a --perf-test or
// --open-perf benchmark run too. Each check gets the window (win) and this
// object (refs), whose properties name the window's views for it.
// The names this file reads unqualified are Main.qml's (its context),
// which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    id: refs

    readonly property var kShortcuts: shortcutsDialogHolder.item
    readonly property var kRail: rail
    readonly property var kBanners: banners
    /// The ringers as a ring starts them (PerfTest's sound step), or
    /// stopped.
    function ringForTest(on) {
        if (on) { ringers.active = true; ringers.item.ringer.play(); return ringers.item.ringer }
        if (ringers.item) ringers.item.ringer.stop()
        return null
    }
    /// The web profile every page shares, made now if it isn't (PerfTest's
    /// renew step, --perf-renew-split).
    function webProfileForTest() { return webAppsProfile.shared() }
    readonly property var kChatList: chatList
    readonly property var kAgentStore: agentStore
    readonly property var kMentions: mentionsView
    readonly property var kQuickView: quickView
    readonly property var kConversation: conversation
    readonly property var kBackend: backend
    readonly property var kCallBackend: callBackend
    readonly property var kChatBackend: chatBackend
    readonly property var kAppHostBackend: appHostBackend
    readonly property var kFilesBackend: filesBackend
    readonly property var kSettingsBackend: settingsBackend
    readonly property var kCalendarBackend: calendarBackend
    readonly property var kCallWindow: callWindowHolder.item
    readonly property var kTitleBar: titleBar
    readonly property var kCalendar: calendarHolder.item
    readonly property var kOneDrive: oneDriveHolder.item
    readonly property var kPreJoin: preJoinHolder.item
    readonly property var kNewChat: newChatHolder.item
    readonly property var kManageChannel: manageChannelHolder.item
    readonly property bool backendReady: backend.signedIn && chatList.chats.length > 0

    // (A list, not a default property: a document's root can't take
    // children through a default property it declares itself.) Each loader
    // is in the window, as the checks were when Main.qml held them.
    property list<QtObject> loaders: [
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--keys-test") >= 0
            source: "KeysTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        // --perf-test (TASK-0458): load timings, PERF lines.
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--perf-test") >= 0
            source: "PerfTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--flyouts-test") >= 0
            source: "FlyoutsTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--kb-dialog-test") >= 0
            source: "KbDialogTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--quick-views-check") >= 0
            source: "QuickViewsTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--menu-keys-test") >= 0
            source: "MenuKeysTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        // --chat-keys-test (TASK-0599): the chat list's and messages' keys.
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--chat-keys-test") >= 0 || Qt.application.arguments.indexOf("--chat-filters-check") >= 0 || Qt.application.arguments.indexOf("--chat-sections-check") >= 0 || Qt.application.arguments.some(a => a.startsWith("--chat-channel-check=") || a.startsWith("--chat-meeting-check=") || a.startsWith("--chat-icon-check=")) || Qt.application.arguments.indexOf("--chat-community-check") >= 0 || Qt.application.arguments.indexOf("--chat-badge-check") >= 0 || Qt.application.arguments.indexOf("--chat-overlap-check") >= 0
            source: "ChatKeysTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        // --chat-overlap-test (TASK-0785): what the chat view draws over itself.
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--chat-overlap-test") >= 0
            source: "ChatOverlapTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--thread-open-test") >= 0
            source: "ThreadOpenTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        // --open-perf (TASK-0457): chat-open timings.
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.some(a => a.startsWith("--open-perf"))
            source: "OpenPerfTest.qml"
            onLoaded: { item.refs = refs; item.win = window }
        },
        // --drive-perf-test (TASK-0470): OneDrive and SharePoint timings,
        // DPERF lines.
        Loader {
            parent: window.contentItem
            active: Qt.application.arguments.indexOf("--drive-perf-test") >= 0
            source: "DrivePerfTest.qml"
            onLoaded: { item.oneDrive = window.needOneDrive(); item.rail = rail; item.conversation = conversation; item.refs = refs; item.win = window }
        }
    ]
}
