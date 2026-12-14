pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Window
import "calendar_place.mjs" as CalPlace

// One of Teams' own apps in a window of its own: the app bar menu's "Open
// in new window" on Chat, Teams, Activity, Calls or Events (Teams' ECS
// core.allowedCoreAppsPopOut: simple collab, chat, channel, activity,
// calling, events; TASK-0241).
// - Teams' child-window title row titled with the app's name; no app bar.
// - Chat (Teams): its chat (team and channel) list and, beside it, the chat picked there (kept live
//   by the backend under "win:<chat>", whatever the main window shows).
// - Activity: the feed and, beside it, the item's chat.
// - Calls and Events: the app's page as in the main window; what they open
//   (a chat, a meeting) goes to the main window.
// - OneDrive (Teams pops it out as a platform app with a personal tab,
//   TASK-0402): the whole app, its own place apart from the main window's;
//   at 946 wide it has no left pane (OneDrive's shows from 1024).
// - Calendar (Teams offers it through Calendar's own app bar action, not
//   the core pop-outs; TASK-0414): the whole calendar, its own range,
//   forms and answers apart from the main window's calendar
//   (calendar_place.mjs); a meeting it joins, its chat, Meet now and the
//   like go to the main window as Teams' do. At 946 wide its pane folds
//   and the toolbar narrows as the main window's would.
Window {
    id: win
    /// The app: "chat", "activity", "calls", "events", "onedrive" or
    /// "calendar".
    property string app: "chat"
    /// OneDrive's For you offers Summarize (Copilot on for you).
    property bool copilotOn: false
    property string appName: ""
    property bool pinned: false
    /// The main window shows chats and channels apart (Teams' split view).
    property bool splitView: false
    /// The main window has mentions (the list's Mentions quick view).
    property bool hasMentions: false
    property int mentionsUnread: 0
    /// The list's Copilot row (as the main window's).
    property bool showCopilot: false
    /// New chats always open in a window (the list leaves out New message in new window).
    property bool newChatInWindow: false
    /// The list's pills, sections and quick views as shown (harness wlist).
    function listForTest() {
        const l = side.item
        if (!l || !l.pillRows) return null
        return { chat: win.chatId, pills: l.pillRows.first.map(p => p.label), more: l.pillRows.second.map(p => p.label),
                 sections: l.sections.map(s => [s.folder ? s.folder.kind : s.kind, (s.rows || []).filter(r => r.type === "slice").map(r => r.label)]) }
    }
    /// The Calls app shown in this window (harness --calls-app-test).
    function callsViewForTest() { return callsLoader.item }
    /// The chat shown beside the list or the feed.
    property string chatId: ""
    property string chatName: ""
    signal openInMain(string kind, var data)
    readonly property string key: "win:" + chatId
    readonly property var messages: {
        const all = chatBackend.threadWindowsJson ? JSON.parse(chatBackend.threadWindowsJson) : {}
        return all[key] || []
    }
    readonly property var chats: chatStore.list
    title: appName
    // 946 x 593, as Teams opens them (measured on winpc 2026-11-20).
    width: 946; height: 593
    minimumWidth: 588; minimumHeight: 400
    color: theme.surface
    flags: Qt.Window | (pinned ? Qt.WindowStaysOnTopHint : 0)

    readonly property bool isChannel: chatId.endsWith("@thread.tacv2")
    function closeShown() { if (!chatId) return; if (isChannel) chatBackend.closeChannelWindow(chatId); else chatBackend.closeChatWindow(chatId) }
    // The Calendar window: its calendar's token (whose actions' answers
    // come back here) and its events under "calwin:<token>" in the
    // backend's calendar_windows_json.
    readonly property int calendarToken: app === "calendar" ? CalPlace.newToken() : 0
    readonly property string calendarKey: CalPlace.windowKey(calendarToken)
    readonly property var calendarEvents: {
        if (app !== "calendar") return []
        const all = calendarBackend.calendarWindowsJson ? JSON.parse(calendarBackend.calendarWindowsJson) : {}
        return all[calendarKey] || []
    }
    /// An answer to one of this window's calendar actions (Main routes
    /// calendarBackend.calendarActionDone here when calendar_place.mjs says so).
    function calendarActionDone(op, result, error) {
        const v = calendarLoader.item
        if (v) v.actionDone(op, result, error)
    }
    function showChat(id, name) {
        if (id === chatId) return
        closeShown()
        chatId = id; chatName = name || ""
        if (!id) return
        if (isChannel) chatBackend.openChannelWindow(id); else chatBackend.openChatWindow(id)
    }
    onClosing: {
        closeShown()
        if (calendarToken) calendarBackend.closeCalendarWindow(calendarKey)
    }

    readonly property Item titleRowForTest: titleRow
    ChildWindowTitleBar {
        id: titleRow
        title: win.title
        pinned: win.pinned
        onTogglePin: win.pinned = !win.pinned
    }

    Item {
        id: body
        anchors { top: titleRow.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }

        Loader {
            id: side
            anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
            active: win.app === "chat" || win.app === "teams" || win.app === "activity"
            sourceComponent: win.app === "activity" ? activitySide : chatSide
        }
        Component {
            id: chatSide
            ChatList {
                // Teams' Chat window has the whole list (chats, teams and
                // channels), 280 wide.
                // (Split view's Chat window: chats only; Teams: teams and channels.)
                pane: win.app === "teams" ? "teams" : win.splitView ? "chats" : "combined"
                chats: win.chats
                teams: JSON.parse(chatBackend.teamsJson || "[]")
                currentId: win.chatId
                windowWidth: win.contentItem.width
                onChatSelected: (id, name) => win.showChat(id, name)
                draftIds: (chatBackend.draftsJson ? JSON.parse(chatBackend.draftsJson) : []).map(d => d.id)
                hasMentions: win.hasMentions
                mentionsUnread: win.mentionsUnread
                showCopilot: win.showCopilot
                onOpenCopilot: win.openInMain("copilot", {})
                onOpenMentions: win.openInMain("mentions", {})
                onOpenDrafts: win.openInMain("drafts", {})
                onOpenQuick: kind => win.openInMain("quick", { kind: kind })
                onNewChat: win.openInMain("newChat", {})
                // New items ▸ (the list's own New channel and New section
                // open here; the rest in the main window).
                newChatInWindow: win.newChatInWindow
                onNewChatWindow: win.openInMain("newChatWindow", {})
                onNewStorylinePost: win.openInMain("storyline", {})
                onJoinTeam: win.openInMain("joinTeam", {})
                onNewTeam: win.openInMain("newTeam", {})
                onOpenCommunities: win.openInMain("communities", {})
                // A community's page opens beside the main window's list.
                onOpenCommunity: c => win.openInMain("community", c)
                onOpenChatWindow: (id, name, photo, presence) => win.openInMain("chatWindow", { id: id, name: name, photo: photo, presence: presence })
            }
        }
        Component {
            id: activitySide
            ActivityView {
                // Teams' Activity window keeps the feed 280 wide.
                width: 280
                items: chatBackend.activityJson ? JSON.parse(chatBackend.activityJson) : []
                onMarkAllRead: {
                    for (const it of items) if (it.unread) chatBackend.markActivityItemRead(it.id)
                    chatBackend.markActivityRead()
                }
                onNotificationSettings: win.openInMain("notificationSettings", {})
                onOpenItem: item => {
                    selectedId = item.id
                    chatBackend.markActivityItemRead(item.id)
                    if (item.kind === "missedCall" || item.kind === "voicemail") {
                        win.openInMain("callsHistory", { filter: item.kind === "voicemail" ? "voicemail" : "missed" })
                        return
                    }
                    if (item.thread_id) {
                        const c = win.chats.find(c => c.id === item.thread_id)
                        win.showChat(item.thread_id, c ? c.name : (item.actor_name || ""))
                    } else if ((item.actor_mri || "").startsWith("8:orgid:")) {
                        win.openInMain("chatWith", { oid: item.actor_mri.slice(8), name: item.actor_name })
                    }
                }
                onChatWith: item => { if ((item.actor_mri || "").startsWith("8:orgid:")) win.openInMain("chatWith", { oid: item.actor_mri.slice(8), name: item.actor_name }) }
                onCallBack: item => { if ((item.actor_mri || "").startsWith("8:orgid:")) win.openInMain("callBack", { oid: item.actor_mri.slice(8), name: item.actor_name }) }
            }
        }
        // The chat beside the list or the feed.
        // More chat options ▸ View Copilot history, at the window's right.
        CopilotHistoryPane {
            id: history
            visible: chat.visible && chat.copilotHistoryOpen
            anchors { top: parent.top; bottom: parent.bottom; right: parent.right }
            width: visible ? 360 : 0
            onClosed: chat.copilotHistoryOpen = false
        }
        Conversation {
            id: chat
            visible: side.active && win.chatId !== ""
            anchors { top: parent.top; bottom: parent.bottom; left: side.right; right: history.left }
            popout: true
            // Teams' Chat window keeps the chat's tabs row.
            windowTabs: true
            chatId: win.chatId
            chatName: win.chatName
            // (A 19:uni01_… one-on-one the chat list knows as such isn't.)
            isGroup: (win.chatId.endsWith("@thread.v2") || win.chatId.indexOf("meeting_") >= 0) && ((chatStore.byId[win.chatId] || {}).isGroup !== false)
            isChannel: win.isChannel
            myName: backend.userName
            messages: win.messages
            onCall: win.openInMain("call", { id: win.chatId, name: win.chatName })
            onVideoCall: win.openInMain("videoCall", { id: win.chatId, name: win.chatName })
            // Teams' "+" (Add a tab) beside the tabs: its picker opens in
            // this window, as Teams' does.
            onOpenTabPicker: (id, kind, team) => tabPicker.showTabs(id, kind, team)
            onUpdateTabRequested: t => tabConfig.startUpdate(t, chat.chatId, chat.teamId, chat.isChannel)
            // The channel's team (its Channel calendar tab and channel
            // meetings need it), as the main window's conversation reads it.
            readonly property var team: win.isChannel ? ((JSON.parse(chatBackend.teamsJson || "[]")).find(t => (t.channels || []).some(c => c.id === win.chatId)) || null) : null
            teamId: team ? team.id : ""
            teamName: team ? team.name : ""
            onJoinMeetingRequested: (url, title) => win.openInMain("joinMeeting", { url: url, subject: title, events: win.calendarEvents })
            onOpenChannelMeeting: m => win.openInMain("channelMeeting", { meeting: m, team: chat.teamId })
            onScheduleMeeting: if (chat.isChannel) win.openInMain("channelSchedule", { team: chat.teamId, teamName: chat.teamName, channel: chat.chatId, channelName: win.chatName })
            onReact: (id, key, on) => chatBackend.toggleReaction(id, key, on)
            onEditMessage: (id, text) => chatBackend.editMessage(id, text)
            onDeleteMessage: id => chatBackend.deleteMessage(id)
        }

        Loader {
            id: callsLoader
            anchors.fill: parent
            active: win.app === "calls"
            sourceComponent: CallsView {
                calls: callBackend.callsJson ? JSON.parse(callBackend.callsJson) : []
                people: chatBackend.peopleJson ? JSON.parse(chatBackend.peopleJson) : []
                onSearchPeople: q => chatBackend.searchPeople(q)
                onOpenChatWith: (mri, name) => win.openInMain("chatWithMri", { mri: mri, name: name })
                onCallPerson: (oid, name) => win.openInMain("callBack", { oid: oid, name: name })
                // More Settings, Device settings and the delegation pane's
                // links: Settings in the main window, at Teams' section id.
                onOpenSettings: id => win.openInMain("settings", { id: id })
                // Speed dial: your contacts' speed dial tag, kept by the
                // main window's People (TASK-0630).
                contacts: chatBackend.contactsJson ? (JSON.parse(chatBackend.contactsJson).contacts || []) : []
                onAddSpeedDial: p => win.openInMain("addSpeedDial", { person: p })
                onRemoveSpeedDial: c => win.openInMain("removeSpeedDial", { contact: c })
                // A call's recording card: its recap window. (Share's menu is
                // the main window's chat's, so the card offers none here.)
                canShareRecap: false
                onOpenCallRecap: (ref, tab) => win.openInMain("callRecap", { ref: ref, tab: tab })
                // A Source the call's Copilot opened: the main window's link
                // handler (a message link jumps to its message there).
                onCopilotLink: url => win.openInMain("copilotLink", { url: url })
            }
        }
        Loader {
            id: oneDriveLoader
            anchors.fill: parent
            active: win.app === "onedrive"
            sourceComponent: OneDriveView {
                id: popOneDrive
                feed: filesBackend.driveJson ? JSON.parse(filesBackend.driveJson) : ({})
                busy: filesBackend.driveBusy
                userName: backend.userName
                copilotOn: win.copilotOn
                onLoad: (v, d, i) => filesBackend.driveLoad(v, d, i)
                onDownload: json => filesBackend.driveDownload(json)
                onUpload: (d, f, paths) => filesBackend.uploadTo(popOneDrive.uploadTag, d, f, paths)
                onNewFolder: (d, p, name) => filesBackend.driveNewFolder(d, p, name)
                onRemove: (d, i) => filesBackend.driveDelete(d, i)
                onFavorite: (d, i, on) => filesBackend.driveFavorite(d, i, on)
                onRestore: ids => filesBackend.driveRestore(ids)
                onPurge: ids => filesBackend.drivePurge(ids)
            }
        }
        Loader {
            id: calendarLoader
            anchors.fill: parent
            active: win.app === "calendar"
            sourceComponent: CalendarView {
                events: win.calendarEvents
                teams: JSON.parse(chatBackend.teamsJson || "[]")
                people: chatBackend.peopleJson ? JSON.parse(chatBackend.peopleJson) : []
                me: ({ name: backend.userName, mail: backend.userMail, mri: backend.userMri })
                // Its actions are marked as this window's, so their answers
                // come back here (calendar_place.mjs).
                onCalendarAction: (op, args) => calendarBackend.calendarAction(op, CalPlace.tag(args, win.calendarKey))
                onJoinWithId: (id, pass) => calendarBackend.calendarAction("joinById", CalPlace.tag(JSON.stringify({ meetingId: id, passcode: pass }), win.calendarKey))
                onRangeChanged: (s, e) => calendarBackend.loadCalendarWindow(win.calendarKey, s, e)
                onSearchPeople: q => chatBackend.searchPeople(q)
                onCreateEvent: (subject, s, e, who, teams) => backend.createEvent(subject, s, e, who, teams)
                onDeleteEvent: id => backend.deleteEvent(id)
                onUpdateEvent: (id, subject, s, e) => backend.updateEvent(id, subject, s, e)
                onJoinMeeting: (url, subject) => win.openInMain("joinMeeting", { url: url, subject: subject, events: win.calendarEvents })
                onStartMeetNow: (url, subject) => win.openInMain("meetNowLink", { url: url, subject: subject })
                onOpenMeetingChat: (url, subject, recap) => win.openInMain("meetingChat", { url: url, subject: subject, events: win.calendarEvents, recap: recap })
                onUpgradeRequested: win.openInMain("plans", {})
                onNewEventTemplate: key => win.openInMain("eventTemplate", { key: key })
                onAddMeetingTab: (home, teamId) => win.openInMain("meetingTabPicker", { home: home })
                onUpdateMeetingTab: (t, home, team) => win.openInMain("meetingTabUpdate", { tab: t, home: home, team: team })
            }
        }
        Loader {
            anchors.fill: parent
            id: eventsLoader
            active: win.app === "events"
            sourceComponent: EventsView {
                onToast: d => win.openInMain("toast", d)
                onJoinEvent: (url, title, start, end) => win.openInMain("joinEvent", { url: url, title: title, start: start, end: end })
                onOpenEventChat: (id, title) => win.openInMain("chat", { id: id, name: title })
                onViewMeetings: win.openInMain("calendar", {})
            }
        }
    }

    // Teams' Add a tab in this window: the picker, then the app's tab
    // configuration (Back returns to the picker). An app's details, Get
    // more apps and Manage apps go to the main window.
    AgentStore {
        id: tabPicker
        onOpenApp: id => { tabPicker.close(); win.openInMain("appDetails", { id: id, conversation: tabPicker.conversationId, channel: tabPicker.channel }) }
        onGetMoreApps: { tabPicker.close(); win.openInMain("store", {}) }
        onManageApps: { tabPicker.close(); win.openInMain("manageApps", { channel: tabPicker.channel }) }
        onPickTabApp: app => {
            tabPicker.close()
            tabConfig.placeName = tabPicker.channel ? win.chatName : ""
            tabConfig.start(app, tabPicker.conversationId, tabPicker.channel ? chat.teamId : "", tabPicker.channel)
        }
    }
    TabConfigDialog {
        id: tabConfig
        teamThread: chat.isChannel ? chat.teamThread : ""
        onBack: tabPicker.reopen()
        onSaved: chat.reloadTabs()
        onUpdated: tabId => { chat.tabRevision++; chat.reloadTabs() }
        onAbout: app => win.openInMain("appDetails", { id: app.id })
    }

    // Test hooks.
    function sideForTest() { return side.item }
    function conversationForTest() { return chat }
    function tabPickerForTest() { return tabPicker }
    function eventsForTest() { return eventsLoader.item }
    function oneDriveForTest() { return oneDriveLoader.item }
    function calendarForTest() { return calendarLoader.item }
    /// The Calendar window's calendar (a channel meeting's tab settings saved
    /// in the main window reload its form's tabs).
    readonly property var calendar: calendarLoader.item

    // Teams' picture viewer for this window's chat (its messages' pictures
    // and a personal chat's Photos tab), as the main window's.
    ImageLightbox {
        id: lightbox
        z: 50
        anchors.fill: parent
        onShowMessage: id => { if (chat.tab === "Photos" || chat.tab === "Shared" || chat.tab === "Files") chat.tab = ""; chat.showFound(id, []) }
    }
    Connections {
        target: chat
        function onOpenImageViewer(list, i, m) {
            const d = new Date(m.time)
            const at = chat.daysAgo(d) === 0 ? qsTr("Today %1").arg(theme.time(d)) : chat.stamp(m.time)
            lightbox.show(list, i, m.sender || "", at, m.id)
        }
    }
}
