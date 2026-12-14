import QtQuick
import QtTest

// --chat-keys-test (TASK-0599): Teams' keyboard in the chat list and the
// messages, pressed as real key events and checked step by step (CHATKEYS
// ok / FAIL lines, `CHATKEYS done, failures: N`; with --shots=<dir>,
// chatkeys-*.png). `--open-chat=<id>` picks the chat (default: the first
// one-on-one with messages in Chats). Nothing is written to the service
// except folding and unfolding the Chats section (put back at once);
// `--chat-keys-write` also presses S and P twice on the newest message
// (save and unsave, pin and unpin) and U (mark as unread), and drops a
// chat moved with Alt+Shift+Up into Favorites back where it was.
// Needs the QtTest QML module.
Item {
    id: root
    property var win
    property var refs
    property int step: 0
    property var fails: []
    property string chatId: ""
    property string newestId: ""
    readonly property bool write: Qt.application.arguments.indexOf("--chat-keys-write") >= 0
    function check(name, ok) { console.warn("CHATKEYS", ok ? "ok  " : "FAIL", name); if (!ok) fails.push(name) }
    function log(...a) { console.warn("CHATKEYS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
    function shot(name) {
        const p = Qt.application.arguments.find(a => a.startsWith("--shots="))
        if (p) win.contentItem.grabToImage(r => r.saveToFile(p.slice(8) + "/chatkeys-" + name + ".png"))
    }
    readonly property var list: refs ? refs.kChatList : null
    readonly property var conv: refs ? refs.kConversation : null
    function focusItem() { return win.activeFocusItem }
    function focusedMessageId() { const f = focusItem(); return f && f.modelData && f.modelData.id !== undefined && f.selfFocused !== undefined ? f.modelData.id : "" }
    TestCase { id: t; when: false; name: "chatkeys" }
    function k(key, mods) { t.keyClick(key, mods || Qt.NoModifier) }
    Timer {
        interval: 800; repeat: true; running: !!root.win && !!root.refs && root.refs.backendReady
        onTriggered: {
            const w = root.win, L = root.list, C = root.conv, s = root.step++
            if (root.filters) { root.filterStep(s); return }
            if (root.sectionsCheck) { root.sectionStep(s); return }
            if (root.channelPhase) { root.channelStep(s); return }
            if (root.meetingPhase) { root.meetingStep(s); return }
            if (root.iconPhase) { root.iconStep(s); return }
            if (root.communityCheck) { root.communityStep(s); return }
            if (root.badgeCheck) { root.badgeStep(s); return }
            if (root.overlapCheck) { root.overlapStep(s); return }
            switch (s) {
            case 0: {
                root.refs.kRail.current = "chat"
                const arg = Qt.application.arguments.find(a => a.startsWith("--open-chat="))
                const c = arg ? L.chats.find(x => x.id === arg.slice(12)) : L.others.find(x => x.peerMri && !x.isSelf && x.preview)
                if (!c) { root.check("a chat to test in", false); root.step = 200; return }
                root.chatId = c.id
                root.refs.kChatBackend.selectChat(c.id, c.name)
                return
            }
            case 1: w.requestActivate(); return
            case 3:
                root.log("window active", w.active, "current", L.currentId === root.chatId, "listed", !!L.navItem(root.chatId), "focus item", String(w.activeFocusItem))
                w.requestActivate()
                L.focusCurrentRow()
                root.log("after focusCurrentRow", L.focusId === root.chatId, L.activeFocus, String(w.activeFocusItem))
                root.check("the open chat's row has the keyboard and its ring", L.activeFocus && L.focusId === root.chatId && L.ringOn(root.chatId))
                root.shot("ring")
                root.k(Qt.Key_Down)
                return
            case 4: {
                const it = L.navItem(L.focusId)
                root.log("down", it ? it.kind + " " + it.label : "none")
                root.check("Down moves the ring to the next row", L.focusId !== root.chatId)
                // (Teams opens a chat 200 ms after the focus lands on it.)
                if (it && it.kind === "chat") root.check("Down opens the chat it lands on (focus follows selection)", L.currentId === it.id)
                root.k(Qt.Key_Up)
                return
            }
            case 5:
                root.check("Up comes back and opens it", L.focusId === root.chatId && L.currentId === root.chatId)
                root.k(Qt.Key_Left)
                return
            case 6: {
                const it = L.navItem(L.focusId)
                root.check("Left goes to the row's section header", !!it && it.kind === "section")
                root.shot("section")
                root.k(Qt.Key_Right)
                return
            }
            case 7: {
                const it = L.navItem(L.focusId)
                root.check("Right on an open section: its ··· if it has one, else the focus stays", !!it && it.kind === "section" && (L.focusOnMore === L.hasMore(it)))
                L.focusCurrentRow()
                root.k(Qt.Key_Right)
                return
            }
            case 8:
                root.check("Right on a chat moves to its ··· More chat options", L.focusOnMore && L.moreRingOn(root.chatId))
                root.shot("more")
                root.k(Qt.Key_Down)
                return
            case 9: {
                const row = L.rowsForTest[root.chatId]
                root.check("Down on the ··· opens the chat's menu", !!row && row.menuOpen)
                root.k(Qt.Key_Escape)
                return
            }
            case 10: {
                const row = L.rowsForTest[root.chatId]
                root.check("Esc closes the menu, the keyboard back on the ···", !!row && !row.menuOpen && L.activeFocus && L.focusOnMore)
                root.k(Qt.Key_Left)
                return
            }
            case 11: {
                root.check("Left from the ··· goes back to the row", !L.focusOnMore && L.ringOn(root.chatId))
                root.k(Qt.Key_F10, Qt.ShiftModifier)
                return
            }
            case 12: {
                const row = L.rowsForTest[root.chatId]
                root.check("Shift+F10 opens the row's menu", !!row && row.menuOpen)
                root.k(Qt.Key_Escape)
                return
            }
            case 13: {
                // Typeahead: the next row whose name starts with a letter.
                const items = L.navItems, at = items.findIndex(x => x.id === L.focusId)
                let target = null
                for (let n = 1; n < items.length && !target; n++) { const x = items[(at + n) % items.length]; if (x.label && /^[a-z]/i.test(x.label)) target = x }
                root.typed = target ? target.label.charAt(0).toLowerCase() : ""
                root.typedTarget = ""
                if (target) {
                    for (let n = 1; n <= items.length; n++) { const x = items[(at + n) % items.length]; if ((x.label || "").charAt(0).toLowerCase() === root.typed) { root.typedTarget = x.id; break } }
                    t.keyClick(root.typed)
                }
                return
            }
            case 14:
                root.check("a letter moves to the next row starting with it", !root.typed || L.focusId === root.typedTarget)
                root.k(Qt.Key_Home)
                return
            case 15:
                root.check("Home goes to the first row", L.focusId === L.navItems[0].id)
                root.k(Qt.Key_End)
                return
            case 16:
                root.check("End goes to the last row", L.focusId === L.navItems[L.navItems.length - 1].id)
                L.focusId = root.chatId
                root.k(Qt.Key_Return)
                return
            case 17:
                root.check("Enter opens the chat and puts the focus in its message box", L.currentId === root.chatId && C.composeFocused)
                root.shot("enter")
                L.focusCurrentRow()
                root.k(Qt.Key_Space)
                return
            case 19: {
                C.rowsNow()
                root.newestId = C.listRows.length ? C.listRows[0].id : ""
                const f = root.focusItem()
                root.check("Space puts the focus on the newest message, its ring and hover bar up", root.focusedMessageId() === root.newestId && !!f && f.selfFocused && !!C.hoverBarForTest(root.newestId) && C.hoverBarForTest(root.newestId).visible)
                root.shot("message")
                root.k(Qt.Key_Up)
                return
            }
            case 20:
                root.check("Up goes to the older message", C.listRows.length < 2 || root.focusedMessageId() === C.listRows[1].id)
                root.k(Qt.Key_Down)
                return
            case 21:
                root.check("Down comes back to the newest", root.focusedMessageId() === root.newestId)
                // (Shift+Up does nothing, as in Teams; keyClick is delivered at once.)
                root.k(Qt.Key_Up, Qt.ShiftModifier)
                root.check("Shift+Up leaves the focus where it is", root.focusedMessageId() === root.newestId)
                root.k(Qt.Key_Return)
                return
            case 22: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("Enter goes to the first quick reaction, the bar up", !!bar && bar.activeFocus && bar.kbIndex === 0 && bar.visible)
                root.shot("reaction")
                root.k(Qt.Key_Escape)
                return
            }
            case 23: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("Esc on the reactions comes back to the message, its bar still up", root.focusedMessageId() === root.newestId && !!bar && bar.visible)
                root.k(Qt.Key_R)
                return
            }
            case 24: {
                const bar = C.hoverBarForTest(root.newestId)
                root.check("R focuses the reactions, the bar up", !!bar && bar.activeFocus && bar.kbIndex === 0 && bar.visible)
                root.k(Qt.Key_Escape)
                return
            }
            case 25:
                root.k(Qt.Key_Q)
                return
            case 26:
                root.check("Q quotes the message in the message box, which takes the focus", !!C.quoting && C.quoting.message_id === root.newestId && C.composeFocused)
                root.shot("quote")
                C.quoting = null
                C.focusMessageAt(0)
                root.k(Qt.Key_Tab)
                return
            case 27:
                root.check("Tab from a message goes to the message box", C.composeFocused)
                root.k(Qt.Key_R, Qt.AltModifier | Qt.ShiftModifier)
                return
            case 28: {
                const m = C.listRows[0]
                const quotable = !!m && !m.deleted && m.kind !== "call" && m.kind !== "event"
                root.check("Alt+Shift+R quotes the last message (not a control message)", quotable ? !!C.quoting && C.quoting.message_id === m.id : !C.quoting)
                C.quoting = null
                C.focusMessageAt(0)
                root.k(Qt.Key_F)
                return
            }
            case 29: {
                const m = C.listRows[0]
                const fwd = !!m && !m.deleted && m.kind !== "call" && m.kind !== "event"
                const d = C.messageHostForTest ? C.messageHostForTest().forwardDialog : null
                root.check("F opens Forward for a message", !fwd || (!!d && d.opened))
                root.shot("forward")
                if (d && d.opened) d.close()
                C.focusMessageAt(0)
                return
            }
            case 30: {
                const m = C.listRows[0]
                root.mine = !!m && m.mine === true && !m.deleted && m.kind !== "call" && m.kind !== "event"
                root.k(Qt.Key_E)
                return
            }
            case 31:
                root.check("E edits your own message in place (nothing on someone else's)", root.mine ? C.editingId === root.newestId : C.editingId === "")
                C.editingId = ""
                C.focusMessageAt(0)
                return
            case 32:
                if (!root.write) { root.step = 40; return }
                root.k(Qt.Key_S)
                return
            case 34:
                root.check("S saves the message", C.listRows[0].saved === true)
                C.focusMessageAt(0); root.k(Qt.Key_S)
                return
            case 36:
                root.check("S again unsaves it", C.listRows[0].saved !== true)
                C.focusMessageAt(0); root.k(Qt.Key_P)
                return
            case 38:
                root.check("P pins it for everyone", C.listRows[0].pinned === true)
                C.focusMessageAt(0); root.k(Qt.Key_P)
                return
            case 40:
                if (root.write) root.check("P again unpins it", C.listRows[0].pinned !== true)
                C.focusMessageAt(0)
                root.k(Qt.Key_Escape)
                return
            case 41:
                root.check("Esc on a message goes to the chat list's open row", L.activeFocus && L.focusId === root.chatId && L.ringOn(root.chatId))
                // Teams' keyboard drag: Alt+Shift held, Up moves the row
                // (QtTest presses the modifiers with the key and lets them go
                // with its release).
                t.keyPress(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                return
            case 42: {
                root.check("Alt+Shift+Up picks the chat up (announced) and shows where it would go", !!L.kbDrag && /rearrange|position|moved/i.test(L.lastAnnounce))
                root.log("drag", L.lastAnnounce)
                root.shot("drag")
                if (root.write && L.kbDrag && L.kbDrag.at !== L.kbDrag.from) {
                    root.dropped = true
                    t.keyRelease(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                } else {
                    // Esc with the modifiers still down, then let go.
                    t.keyPress(Qt.Key_Escape, Qt.AltModifier | Qt.ShiftModifier)
                    t.keyRelease(Qt.Key_Escape, Qt.NoModifier)
                    t.keyRelease(Qt.Key_Up, Qt.AltModifier | Qt.ShiftModifier)
                }
                return
            }
            case 43:
                if (root.dropped) root.check("letting go of Alt / Shift drops it (announced)", !L.kbDrag && /placed|No changes/.test(L.lastAnnounce))
                else root.check("Esc puts it back (announced)", !L.kbDrag && !L.drag && /cancelled/.test(L.lastAnnounce))
                root.log("drop", L.lastAnnounce)
                return
            case 46:
                if (root.dropped) {
                    // Back where it was: down again, dropped.
                    L.focusId = root.chatId
                    t.keyClick(Qt.Key_Down, Qt.AltModifier | Qt.ShiftModifier)
                }
                return
            case 49: {
                L.focusId = root.chatId
                L.forceActiveFocus()
                const before = Object.keys(w.chatWindows || {}).length
                root.windowsBefore = before
                root.k(Qt.Key_Return, Qt.ControlModifier)
                return
            }
            case 51: {
                const ws = w.chatWindows || {}
                root.check("Ctrl+Enter opens the chat in a new window", !!ws[root.chatId])
                if (ws[root.chatId]) ws[root.chatId].close()
                return
            }
            case 53:
                console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails))
                Qt.quit()
                return
            }
            if (s > 200) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
        }
    }
    // --chat-filters-check (TASK-0608): the filters and header.
    readonly property bool filters: Qt.application.arguments.indexOf("--chat-filters-check") >= 0
    property var stickyBefore: null
    function filterStep(s) {
        const w = root.win, L = root.list
        if (s === 0) { root.refs.kRail.current = "chat"; w.requestActivate(); root.stickyBefore = root.refs.kSettingsBackend.setting("simpleCollabStickyFilter"); L.clearFilters() }
        else if (s === 2) { L.openFilter(); L.setFilterTextForTest("zzqq ost no match") }
        else if (s === 4) {
            root.check("a text with no match: \"We didn't find any matches.\"", L.nothingShown)
            root.check("the list is named \"Filter active\"", L.listNameForTest() === "Filter active")
            root.check("\"0 results\" announced", L.lastAnnounce === "0 results")
            root.shot("nomatch")
        }
        else if (s === 5) {
            L.clearFilters(); w.requestActivate(); L.focusCurrentRow(); root.log("active", w.active, String(w.activeFocusItem)); root.t.keyClick(Qt.Key_U, Qt.ControlModifier | Qt.AltModifier) }
        else if (s === 6) {
            const saved = JSON.parse(root.refs.kSettingsBackend.setting("simpleCollabStickyFilter") || "{}")
            root.check("Unread chosen is kept on the device (simpleCollabStickyFilter)", L.unreadOn && JSON.stringify(saved[L.stickyView]) === JSON.stringify({ pills: ["UNREAD"] }))
            // (As at the next start: nothing chosen, then the saved choice read.)
            L.stickyReady = false; L.unreadOn = false; L.restoreSticky()
            root.check("and restored", L.unreadOn)
            root.shot("unread")
            L.unreadOn = false
            root.t.keyClick(Qt.Key_Q, Qt.ControlModifier | Qt.AltModifier)
        }
        else if (s === 7) {
            root.check("Ctrl+Alt+Q toggles Unmuted", L.category === "unmuted" || L.pillOrder.indexOf("unmuted") < 0)
            root.t.keyClick(Qt.Key_Q, Qt.ControlModifier | Qt.AltModifier)
        }
        else if (s === 8) {
            root.check("Ctrl+Alt+Q again turns it off", L.category === "")
            root.log("new items to try", L.newItemsToTry)
            L.openListMenuForTest()
        }
        else if (s === 9) { root.shot("listmenu"); L.listMenuForTest().close(); L.clearFilters(); root.refs.kSettingsBackend.setSetting("simpleCollabStickyFilter", root.stickyBefore || "") }
        else if (s === 10) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    readonly property alias t: t
    // --chat-sections-check (TASK-0609/0610): the section and quick view
    // menus by kind (as Teams web showed them for OST Test 3), Favorites'
    // View ▸ Unread only and back, Teams and channels' Channels only and
    // back (both saved on the server, then put back), a team folded and
    // unfolded (saved), and General shown alone as its team.
    readonly property bool sectionsCheck: Qt.application.arguments.indexOf("--chat-sections-check") >= 0
    function folderOf(kind) { return root.list.folders.find(f => f.kind === kind) }
    function labels(items) { return items.filter(i => !i.separator).map(i => i.heading ? "[" + i.heading + "]" : i.label + (i.checked ? "*" : "")).join(", ") }
    function sectionStep(s) {
        const w = root.win, L = root.list
        if (s === 0) { root.refs.kRail.current = "chat"; w.requestActivate(); L.clearFilters() }
        else if (s === 2) {
            const want = {
                RecentChats: "[View], All*, Unread only",
                Favorites: "[View], All*, Unread only, [Sort], Custom*, Most recent, Rename section, Remove section",
                TeamsAndChannels: "[View], All*, Unread only, [Display], Teams and channels*, Channels only, Your teams and channels",
                EngageCommunities: "[Sort], Most recent*, A-Z, Join communities, Your communities"
            }
            for (const k in want) {
                const f = root.folderOf(k)
                if (!f) continue
                const got = root.labels(L.sectionMenuItems(f))
                root.check(k + " menu: " + want[k], got === want[k])
                if (got !== want[k]) root.log(k, got)
            }
            const qv = root.folderOf("QuickViews")
            root.check("Quick views has no menu", !!qv && !L.sectionHasMenu(qv))
            root.check("Followed threads: Show Always / When unread", root.labels(L.sliceMenuItems("followed")).indexOf("[Show], Always") === 0)
            root.check("Reminders: Show Always / When due", root.labels(L.sliceMenuItems("reminders")).indexOf("When due") > 0)
            root.check("Drafts: Hide", root.labels(L.sliceMenuItems("drafts")) === "Hide")
            root.check("Discover: Open in new window, Hide", root.labels(L.sliceMenuItems("discover")) === "Open in new window, Hide")
            const fav = root.folderOf("Favorites")
            root.favId = fav ? fav.id : ""
            if (fav) L.sectionPicked(fav, "view:UnreadOnly")
        }
        else if (s === 5) {
            const fav = root.folderOf("Favorites")
            root.check("Favorites ▸ Unread only shows only unread items and See read", !!fav && fav.view === "UnreadOnly" && L.sections.find(x => x.folder.kind === "Favorites").rows.every(r => !r.chat || r.chat.unread || r.chat.id === L.currentId))
            root.shot("unreadonly")
            L.sectionPicked(fav, "view:All")
        }
        else if (s === 8) {
            const fav = root.folderOf("Favorites")
            root.check("and back to All", !!fav && fav.view !== "UnreadOnly")
            const tc = root.folderOf("TeamsAndChannels")
            if (tc) L.sectionPicked(tc, "display:flat")
        }
        else if (s === 11) {
            const tc = root.folderOf("TeamsAndChannels")
            const sec = L.sections.find(x => x.folder.kind === "TeamsAndChannels")
            root.check("Channels only: the section is \"Channels\", its channels flat", !!tc && tc.hierarchical === false && L.folderTitle(tc) === "Channels" && !!sec && sec.rows.some(r => r.flat))
            const gen = sec ? sec.rows.find(r => r.flat && r.channel.general) : null
            root.check("General shown alone reads as its team", !gen || L.channelTitle(gen.channel, gen.team, true, true) === gen.team.name)
            root.shot("channelsonly")
            L.sectionPicked(tc, "display:tree")
        }
        else if (s === 14) {
            const tc = root.folderOf("TeamsAndChannels")
            root.check("and back to Teams and channels", !!tc && tc.hierarchical !== false)
            const t = L.teams[0]
            root.teamId = t ? t.id : ""
            if (t) { root.teamWasOpen = L.teamOpen(t); L.setTeamOpen(t, !root.teamWasOpen) }
        }
        else if (s === 17) {
            const t = L.teams.find(x => x.id === root.teamId)
            if (t) { root.check("a team folded or unfolded is saved (no failure)", !root.toastSeen); L.setTeamOpen(t, root.teamWasOpen) }
        }
        else if (s === 20) {
            // The channel menu: under its team, no Remove from section,
            // Manage team tags or Go to team; from a section (or Channels
            // only), Manage team tags and Go to team, and Remove from
            // section when a section holds it (Teams desktop 26304).
            const t = L.teams.find(x => (x.channels || []).length > 0)
            const m = L.channelMenuForTest()
            if (t) {
                const ch = t.channels[0]
                m.channel = ch; m.teamId = t.id; m.teamName = t.name
                m.fromHierarchy = true
                const under = root.labels(m.listRowItems)
                root.check("under its team: no Remove from section, Manage team tags or Go to team", ["Remove from section", "Manage team tags", "Go to team"].every(x => under.indexOf(x) < 0))
                m.fromHierarchy = false
                const inSec = root.labels(m.listRowItems)
                root.check("in a section: Manage team tags, and Go to team after Workflows", inSec.indexOf("Manage team tags") > 0 && inSec.indexOf("Go to team") > inSec.indexOf("Workflows"))
                root.check("Remove from section only when a section holds it", (inSec.indexOf("Remove from section") >= 0) === !!m.holder)
                root.log("channel menu in a section:", inSec)
                m.fromHierarchy = true
            }
            // See all channels under each open team with hidden channels.
            const hid = L.shownTeams.filter(x => x.someHidden && L.teamOpen(x))
            root.check("See all channels under a team with hidden channels", hid.every(x => { var r = L.rowsForTest["seeAllChannels:" + x.id]; return !!r && r.visible }))
            root.log("teams with hidden channels:", hid.length)
            // New message's To: a tag.
            L.openComposing()
        }
        else if (s === 22) {
            const nc = root.refs.kNewChat
            if (nc) nc.setFieldForTest("OST test")
        }
        else if (s === 26) {
            const nc = root.refs.kNewChat
            const tag = nc ? nc.suggestions.find(p => p.kind === "tag") : null
            root.check("To: a tag is suggested as \"tag (team)\"", !!tag && / \(.+\)$/.test(tag.name))
            if (tag) root.log("tag:", tag.name, tag.count)
            if (tag) nc.pick(tag)
        }
        else if (s === 38) {
            // (Its people come from the tag's members and the directory.)
            const nc = root.refs.kNewChat
            root.check("picking a tag adds its people", !!nc && nc.picked.length > 0)
            if (nc) root.log("picked:", nc.picked.map(p => p.name).join(", "))
            if (nc) nc.reset()
            root.win.composing = false
        }
        else if (s === 40) {
            // A chat dragged from Chats over Favorites would go there (and
            // is let go cancelled: nothing is saved).
            const fav = root.folderOf("Favorites")
            const c = L.others.find(x => !!L.rowsForTest[x.id])
            const row = c ? L.rowsForTest[c.id] : null
            const head = fav ? L.rowsForTest["sec:" + L.sectionKey(fav)] : null
            if (row && head && fav.expanded) {
                L.dragStart("", c.id, { name: c.name || "", kind: "chat", folder: null }, row, Qt.point(10, 10))
                const p = head.mapToItem(null, 20, head.height + 2)
                L.dragMove(p)
                const at = L.drag ? L.drag.slots[L.drag.at] : null
                root.check("a chat dragged from Chats can go into Favorites", !!L.dropAt && !!at && at.folder.kind === "Favorites")
                L.dragCancelled = true
                L.dragEnd()
            } else root.log("no chat row or Favorites to drag into")
        }
        else if (s === 42) {
            // A section header dragged below the next one would move it
            // there (let go cancelled); then the order saved and put back.
            const fav = root.folderOf("Favorites"), chats = root.folderOf("RecentChats")
            const fh = fav ? L.rowsForTest["sec:" + L.sectionKey(fav)] : null
            const ch = chats ? L.rowsForTest["sec:" + L.sectionKey(chats)] : null
            root.sectionOrder = L.groupOrder("sections")
            if (fh && ch && fav.id && chats.id) {
                L.dragStart("sections", fav.id, { name: "Favorites", kind: "section" }, fh, Qt.point(10, 10))
                L.dragMove(ch.mapToItem(null, 20, ch.height - 2))
                const o = L.dropAt ? L.dropAt.order : []
                root.check("a section header dragged past the next one moves it there", o.indexOf(fav.id) > o.indexOf(chats.id))
                L.dragCancelled = true
                L.dragEnd()
                const moved = root.sectionOrder.filter(k => k !== fav.id)
                moved.splice(moved.indexOf(chats.id) + 1, 0, fav.id)
                L.commitOrder("sections", moved)
            } else root.log("no Favorites and Chats to move")
        }
        else if (s === 48) {
            const fav = root.folderOf("Favorites"), chats = root.folderOf("RecentChats")
            const o = L.groupOrder("sections")
            root.check("the sections' new order is saved (ReorderFolders)", !!fav && !!chats && o.indexOf(fav.id) > o.indexOf(chats.id))
            root.log("sections now:", JSON.stringify(L.folders.map(f => f.kind)))
            if (root.sectionOrder.length) L.commitOrder("sections", root.sectionOrder)
        }
        else if (s === 54) {
            root.check("and put back", JSON.stringify(L.groupOrder("sections")) === JSON.stringify(root.sectionOrder))
            // Discover ▸ Open in new window.
            L.openDiscoverWindow()
        }
        else if (s === 66) {
            const dw = root.win.discoverWindow
            root.discoverWin = dw
            root.check("Discover ▸ Open in new window: the feed in a 1184 x 610 window, no header", !!dw && dw.visible && dw.width === 1184 && dw.height === 610 && dw.feedForTest.inWindow)
            root.check("and it loads there", !!dw && (dw.feedForTest.loaded || dw.feedForTest.failed))
            if (dw) root.log("feed posts:", dw.feedForTest.items.length)
            const shots = Qt.application.arguments.find(a => a.startsWith("--shots="))
            if (dw && shots) dw.contentItem.grabToImage(r => r.saveToFile(shots.slice(8) + "/chatkeys-discoverwindow.png"))
        }
        else if (s === 68) {
            L.openDiscoverWindow()
            root.check("asked again, the same window", root.win.discoverWindow === root.discoverWin)
            if (root.win.discoverWindow) root.win.discoverWindow.close()
        }
        else if (s === 70) {
            root.check("and closed", !root.win.discoverWindow)
            console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit()
        }
    }
    // --chat-icon-check=<phase> (TASK-0609 #9): a section's icon as Teams
    // desktop 26304 sets it. make: Create a new section with Add icon ▸
    // Heart, read back from the server; then Rename section ▸ Section icon
    // ▸ Remove (Save enabled by the icon alone) and Add icon ▸ Like, saved
    // as likeWithFaceMSER and read back as Like. The section stays for
    // Teams to show; cleanup removes every "OST icon check" section.
    readonly property string iconPhase: { const a = Qt.application.arguments.find(x => x.startsWith("--chat-icon-check=")); return a ? a.split("=")[1] : "" }
    readonly property string iconName: "OST icon check " + Qt.formatDateTime(new Date(), "MMdd-hhmm")
    function iconFolder() { return root.list.folders.find(f => f.title === root.iconName) }
    // --chat-icon-check=limits (TASK-0609 #9): the service's limits as
    // Teams words them. Sections named "OST limit check NN" are made one at
    // a time, each once the last is back from the server, until one is
    // refused with MaxFolderThreshold ("You've reached the 50-section
    // limit…"). One of them is removed again, and chats are added to
    // another one by one until one is refused with
    // MaxItemsPerFolderThreshold ("…50-item limit in this section…").
    // Then every "OST limit check" section is removed (its chats go back to
    // Chats). Watches folderLimit ("n|code").
    property int limitMade: 0
    property int limitAdded: 0
    property string limitSeen: ""
    property int limitWait: 0
    property string limitPhase: "sections"
    property var limitChats: []
    Connections {
        target: root.refs ? root.refs.kChatBackend : null
        enabled: root.iconPhase === "limits"
        function onFolderLimitChanged() { root.limitSeen = (root.refs.kChatBackend.folderLimit || "").split("|")[1] || ""; root.log("limit:", root.limitSeen) }
    }
    function limitSections() { return root.list.folders.filter(f => f.title.indexOf("OST limit check") === 0) }
    function limitStep(s) {
        const L = root.list, B = root.refs.kChatBackend
        if (s < 3) return
        if (root.limitPhase === "sections") {
            if (root.limitSeen === "MaxFolderThreshold") {
                root.check("the 51st section is refused: MaxFolderThreshold, Teams' 50-section message", true)
                root.log("sections now:", L.folders.length, "of them OST limit checks:", root.limitSections().length)
                root.shot("limitsections")
                root.limitPhase = "items"; root.limitSeen = ""
                const f = root.limitSections()[0]
                B.folderAction("delete", JSON.stringify({ id: f.id }))
                root.limitWait = 0
                return
            }
            // One at a time: the next once the last is listed.
            if (root.limitSections().length < root.limitMade && root.limitWait++ < 15) return
            if (root.limitMade >= 60) { root.check("a section limit within 60", false); root.limitPhase = "cleanup"; return }
            root.limitMade++; root.limitWait = 0
            B.folderAction("create", JSON.stringify({ name: "OST limit check " + (root.limitMade < 10 ? "0" : "") + root.limitMade, item: "", from: "" }))
        } else if (root.limitPhase === "items") {
            if (root.limitSeen === "MaxItemsPerFolderThreshold") {
                root.check("the 51st item is refused: MaxItemsPerFolderThreshold, Teams' 50-item message", true)
                root.shot("limititems")
                root.limitPhase = "cleanup"; root.limitWait = 0
                return
            }
            const f = root.limitSections()[0]
            if (!f) return
            if (root.limitChats.length === 0) root.limitChats = L.chats.filter(c => !(c.id in L.sectioned)).map(c => c.id)
            if (f.items.length < root.limitAdded && root.limitWait++ < 15) return
            if (root.limitAdded >= root.limitChats.length || root.limitAdded >= 60) { root.check("an item limit within " + root.limitAdded + " chats", false); root.limitPhase = "cleanup"; return }
            root.limitWait = 0
            B.folderAction("move", JSON.stringify({ item: root.limitChats[root.limitAdded++], to: f.id, from: "" }))
        } else if (root.limitPhase === "cleanup") {
            const left = root.limitSections()
            if (left.length === 0) {
                root.check("every OST limit check section is gone again", true)
                console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit()
                return
            }
            if (root.limitWait++ % 3 === 0) B.folderAction("delete", JSON.stringify({ id: left[0].id }))
        }
    }
    function iconStep(s) {
        const w = root.win, L = root.list, d = L.sectionDialogForTest()
        if (s === 0) { root.refs.kRail.current = "chat"; w.requestActivate(); L.clearFilters() }
        else if (root.iconPhase === "limits") { root.limitStep(s) }
        else if (root.iconPhase === "cleanup") {
            if (s === 2) {
                const mine = L.folders.filter(f => f.kind === "UserCreated" && f.title.indexOf("OST icon check") === 0)
                root.log("removing", mine.map(f => f.title).join(", "))
                for (const f of mine) root.refs.kChatBackend.folderAction("delete", JSON.stringify({ id: f.id }))
            }
            else if (s === 8) {
                root.check("no OST icon check section is left", !L.folders.some(f => f.title.indexOf("OST icon check") === 0))
                console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit()
            }
        }
        else if (s === 2) {
            d.create("", "")
            root.check("Create a new section: the icon button is Add icon, and has the focus", d.iconButtonForTest.Accessible.name === "Add icon" && d.emoji === "" && d.iconButtonForTest.activeFocus)
            d.iconPressed()
        }
        else if (s === 3) {
            const p = d.iconPickerForTest
            root.check("Add icon opens the emoji picker (318 x 427)", p.opened && p.width === 318 && p.height === 427)
            root.shot("iconpicker")
        }
        else if (s === 4) d.iconPickerForTest.contentItem.choose("heart")
        else if (s === 5) {
            root.check("a pick shows Heart on the button and gives it the focus", d.emoji === "heart" && !d.iconPickerForTest.opened && d.iconButtonForTest.Accessible.name === "Section icon heart" && d.iconButtonForTest.activeFocus)
            d.setNameForTest(root.iconName)
            root.shot("iconcreate")
            d.confirm()
        }
        else if (s === 10) {
            const f = root.iconFolder()
            root.check("the new section comes back with its icon (heart)", !!f && f.emoji === "heart")
            const h = f ? L.rowsForTest["sec:" + L.sectionKey(f)] : null
            root.check("its header draws the icon before the name", !!h && h.emoji === "heart")
            root.shot("iconheader")
            if (!f) root.step = 40
        }
        else if (s === 11) {
            const f = root.iconFolder()
            d.rename(f)
            root.check("Rename: the icon is there and Save waits for a change", d.emoji === "heart" && !d.canConfirm)
            d.iconPressed()
        }
        else if (s === 12) {
            const m = d.iconMenuForTest
            root.check("with an icon the button opens Section icon: Change / Remove", m.opened && root.labels(m.items) === "[Section icon], Change, Remove" && m.width === 128)
            root.shot("iconmenu")
        }
        else if (s === 13) {
            d.iconMenuForTest.close()
            d.iconMenuForTest.picked(2)
        }
        else if (s === 14) {
            root.check("Remove takes the icon off and enables Save", d.emoji === "" && d.canConfirm && d.iconButtonForTest.Accessible.name === "Add icon")
            d.iconPressed()
        }
        else if (s === 15) {
            d.iconPickerForTest.contentItem.choose("like")
        }
        else if (s === 16) {
            root.check("then Like", d.emoji === "like")
            d.confirm()
        }
        else if (s === 21) {
            const f = root.iconFolder()
            root.check("the icon change is saved and read back as Like (likeWithFaceMSER)", !!f && f.emoji === "like")
            root.shot("iconlike")
        }
        else if (s >= 23) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    // --chat-community-check (TASK-0609 #6): a community row's menu as
    // Teams desktop 26304's (OST Test 2, 2026-12-11): Move to section ▸,
    // Hide | Copy link | Leave; Copy link puts Teams' link; Leave asks
    // "Are you sure you want to leave {name}?" (answered No); Move to
    // section ▸ Favorites moves it there (out of Communities) with Remove
    // from section in its menu, held a minute for Teams to show, then
    // Remove from section puts it back. Hide and Leave themselves aren't
    // done (Teams has no way back from them).
    readonly property bool communityCheck: Qt.application.arguments.indexOf("--chat-community-check") >= 0
    // (Reads the clipboard's text.)
    TextEdit { id: clipReader; visible: false }
    property var community: null
    property int communityWaits: 0
    function communityRow(id) { return root.list.rowsForTest[id] }
    function sectionHas(kind, id) { const s = root.list.sections.find(x => x.folder.kind === kind); return !!s && s.rows.some(r => r.type === "community" && r.community.id === id) }
    function communityStep(s) {
        const w = root.win, L = root.list
        if (s === 0) { root.refs.kRail.current = "chat"; w.requestActivate(); L.clearFilters() }
        else if (s === 4) {
            // (The communities come with the sync: up to 40 s.)
            if (L.communities.length === 0 && root.communityWaits++ < 50) { root.step = 4; return }
            root.log("communities:", L.communities.map(c => c.name).join(", "))
            root.community = L.communities.find(c => c.name === "OST Test Community") || L.communities[0] || null
            const c = root.community
            const r = c ? root.communityRow(c.id) : null
            root.check("a community row to test", !!r)
            if (!r) { root.step = 200; return }
            root.check("it's in Communities", root.sectionHas("EngageCommunities", c.id))
            r.openMenu(0, 0, null)
            const m = r.menu
            root.check("its menu: Move to section, Hide, Copy link, Leave", !!m && m.opened && root.labels(m.items) === "Move to section, Hide, Copy link, Leave")
            const sub = m ? root.labels(m.items[0].submenu) : ""
            root.check("Move to section ▸ Favorites (and your sections), New section", sub.indexOf("Favorites") === 0 && sub.endsWith("New section"))
            root.log("menu:", m ? root.labels(m.items) : "", "| move to:", sub)
            root.shot("communitymenu")
        }
        else if (s === 5) {
            root.communityRow(root.community.id).menu.close()
            root.refs.kChatBackend.communityAction("link", root.community.id)
        }
        else if (s === 6) {
            clipReader.text = ""
            clipReader.paste()
            const link = clipReader.text
            root.check("Copy link: Teams' link to it", link.indexOf("https://teams.microsoft.com/l/entity/683f3525-d193-4a67-8d91-22093beab1ca?context=%7B%22contextType%22%3A%22engageCommunity%22%2C%22internalId%22%3A%22" + encodeURIComponent(root.community.id)) === 0 && link.indexOf(encodeURIComponent("/all")) > 0)
            L.askLeaveCommunity(root.community)
        }
        else if (s === 7) {
            const d = L.communityLeaveAskForTest()
            root.check("Leave asks \"Are you sure you want to leave " + root.community.name + "?\" (No / Yes), the keyboard on No", !!d && d.opened && d.community.id === root.community.id && root.win.activeFocusItem && root.win.activeFocusItem.Accessible.name === "No")
            root.shot("communityleave")
        }
        else if (s === 8) {
            const d = L.communityLeaveAskForTest()
            if (d) d.close()
            const fav = L.favoritesFolder
            root.check("there's a Favorites section to move it to", !!fav && !!fav.id)
            if (!fav || !fav.id) { root.step = 200; return }
            root.refs.kChatBackend.folderAction("add", JSON.stringify({ item: root.community.id, to: fav.id, from: "" }))
        }
        else if (s === 14) {
            const id = root.community.id
            root.check("Move to section ▸ Favorites: it's in Favorites and out of Communities", root.sectionHas("Favorites", id) && !root.sectionHas("EngageCommunities", id))
            const r = root.communityRow(id)
            if (r) {
                r.openMenu(0, 0, null)
                root.check("there, its menu adds Remove from section", root.labels(r.menu.items) === "Move to section, Remove from section, Hide, Copy link, Leave")
                root.shot("communityfav")
                r.menu.close()
            }
            root.log("in Favorites now; Teams can look for a minute")
        }
        else if (s === 90) {
            const fav = L.favoritesFolder
            root.refs.kChatBackend.folderAction("remove", JSON.stringify({ item: root.community.id, from: fav.id }))
        }
        else if (s === 97) {
            const id = root.community.id
            root.check("Remove from section: back in Communities", !root.sectionHas("Favorites", id) && root.sectionHas("EngageCommunities", id))
        }
        else if (s >= 99) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    // --chat-badge-check (TASK-0609 #5): the number badge a section would
    // show folded, as Teams desktop 26304 shows it (measured 2026-12-11 as
    // OST Test 2): Chats the unread, unmuted, unhidden chats; Teams and
    // channels none, and a team row none (only bold), even with an unread
    // channel post and a mention in it. Logs each section's count for a
    // side-by-side with Teams; changes nothing.
    readonly property bool badgeCheck: Qt.application.arguments.indexOf("--chat-badge-check") >= 0
    function badgeStep(s) {
        const L = root.list
        if (s === 0) { root.refs.kRail.current = "chat"; root.win.requestActivate(); L.clearFilters() }
        else if (s === 12 || s === 40 || s === 75) {
            root.log("chats loaded", L.chats.length, "others", L.others.length, "unread others", L.others.filter(c => c.unread).length, "muted unread", L.others.filter(c => c.unread && c.muted).length, "hidden unread", L.chats.filter(c => c.unread && c.hidden).length, "all unread", L.chats.filter(c => c.unread).length)
            for (const f of L.folders) root.log("badge", f.kind, f.title || "", L.sectionBadge(f))
            if (s === 75) {
                root.log("unread:", L.chats.filter(c => c.unread).map(c => c.name).join(" ; "))
                for (const c of L.chats.filter(c => /^OST perf chat (1|2|14)$|^OST TEST 350 copy$|^OST large chat test$/.test(c.name || ""))) root.log("chat", c.name, JSON.stringify({ unread: c.unread, hidden: c.hidden, muted: c.muted, shown: L.chatShown(c), time: c.time, read: c.readHorizon || c.consumption || c.read_at || "", lastMine: c.lastFromMe || c.last_mine || "" }))
            }
            const tc = root.folderOf("TeamsAndChannels")
            root.check("Teams and channels has no number badge", !tc || L.sectionBadge(tc) === 0)
            const chats = root.folderOf("RecentChats")
            root.check("Chats counts its unread, unmuted, unhidden chats", !!chats && L.sectionBadge(chats) === L.others.filter(c => c.unread && !c.muted && !c.hidden).length)
            const unread = L.teams.filter(t => (t.channels || []).some(c => c.unread))
            root.log("teams with unread channels:", unread.map(t => t.name).join(", "))
        }
        else if (s >= 77) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    // --chat-overlap-check (TASK-0784): with a row's ··· showing (keyboard
    // focus, as on hover), its name, however long, and a quick view's New
    // badge end before the ···; a community's name ends 58 from the
    // list's edge, as Teams' name area. Each row kind is given a long name
    // in place (nothing is written to the service).
    readonly property bool overlapCheck: Qt.application.arguments.indexOf("--chat-overlap-check") >= 0
    property var overlapRows: []
    property int overlapWaits: 0
    function overlapStep(s) {
        const L = root.list
        const longName = "Overlap check " + "W".repeat(60)
        const rowOf = id => L.rowsForTest[id] || null
        // (At the list's narrowest, 280; widthVw is set here only, not saved.)
        if (s === 0) { root.refs.kRail.current = "chat"; root.win.requestActivate(); L.clearFilters(); L.widthVw = 280 * 100 / L.windowWidth }
        else if (s === 6) {
            // (Waits up to 40 s for the chats and teams to be listed.)
            if ((!L.chats.length || !L.teams.length) && root.overlapWaits++ < 50) { root.step = 6; return }
            root.check("the list at its narrowest", Math.abs(L.width - 280) < 0.01)
            const chat = L.chats.find(c => !c.isSelf && rowOf(c.id) && rowOf(c.id).nameForTest)
            const community = (L.communities || []).find(c => rowOf(c.id))
            const links = Object.keys(L.rowsForTest).filter(k => { var r = rowOf(k); return r && r.newForTest !== undefined && r.moreLabel !== "" && r.moreForTest && r.moreForTest.parent === r })
            const team = L.teams.find(t => rowOf("team:" + t.id))
            const channel = team ? (team.channels || []).find(c => rowOf(c.id) && rowOf(c.id).nameForTest) : null
            root.overlapRows = [chat ? { kind: "chat", id: chat.id } : null, community ? { kind: "community", id: community.id } : null,
                team ? { kind: "team", id: "team:" + team.id } : null, channel ? { kind: "channel", id: channel.id } : null]
                .concat(links.map(k => ({ kind: "link", id: k }))).filter(x => !!x)
            root.check("a team and a channel row to check", !!team && !!channel)
            root.log("rows to check", JSON.stringify(root.overlapRows), "community", !!community)
            root.check("a chat row to check", !!chat)
            root.check("a link row with a ··· to check", links.some(k => rowOf(k).moreForTest))
        }
        else if (s >= 8 && s < 8 + 2 * root.overlapRows.length && (s - 8) % 2 === 0) {
            const it = root.overlapRows[(s - 8) / 2], r = rowOf(it.id)
            if (!r) return
            r.nameForTest.text = longName
            if (it.kind === "chat" && r.twoLine) r.previewForTest.text = longName
            if (it.kind === "link") r.isNew = true
            L.forceActiveFocus(); L.keyboardNav = true; L.focusId = it.kind === "channel" && r.navId ? r.navId : it.id
        }
        else if (s >= 8 && s < 8 + 2 * root.overlapRows.length) {
            const it = root.overlapRows[(s - 9) / 2], r = rowOf(it.id)
            if (!r) return
            const n = r.nameForTest, m = r.moreForTest
            const nameEnd = n.mapToItem(r, n.width, 0).x
            root.log(it.kind, it.id, "name ends", nameEnd, "··· starts", m.visible ? m.x : "hidden", "row", r.width)
            root.check(it.kind + ": its ··· shows with the keyboard focus", m.visible)
            root.check(it.kind + ": a long name ends before the ···", nameEnd <= m.x)
            if (it.kind === "chat" && r.twoLine) {
                const p = r.previewForTest, previewEnd = p.mapToItem(r, p.width, 0).x
                root.log("chat preview ends", previewEnd)
                root.check("chat: a long preview ends before the ···", previewEnd <= m.x)
            }
            if (it.kind === "community") root.check("community: the name ends 58 from the list's edge", nameEnd <= r.width - 58 + 0.5)
            if (it.kind === "link" && r.newForTest.visible) root.check("link: the New badge ends before the ···", r.newForTest.x + r.newForTest.width <= m.x)
        }
        else if (s > 9 + 2 * root.overlapRows.length) { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
    }
    // --chat-channel-check=<phase> (TASK-0609 #10/#11): a private and a
    // shared channel in OST Test Team. setup (ost-test1, the team's owner):
    // makes both with OST Test 2 and OST Test 3, checks the owner's menu
    // (Share channel ▸ on the shared one, Leave channel on both). leave (OST
    // Test 3): the member's menus (Leave channel, no Share channel), each
    // leave dialog's words, then leaves both. cleanup (ost-test1): deletes
    // both.
    readonly property string channelPhase: { const a = Qt.application.arguments.find(x => x.startsWith("--chat-channel-check=")); return a ? a.split("=")[1] : "" }
    readonly property var testChannelNames: ["OST leave check private", "OST leave check shared"]
    // (make: one private channel, named anew each time since a deleted
    // channel's name stays taken; cleanup deletes every "OST delete check"
    // and "OST leave check" channel through OST.)
    readonly property string deleteCheckName: "OST delete check " + Qt.formatDateTime(new Date(), "MMdd-hhmm")
    function isTestChannelName(n) { return n.startsWith("OST delete check") || n.startsWith("OST leave check") }
    property string cs: "start"
    property var tagLoads: []
    Connections {
        target: root.channelPhase === "tags" && root.refs ? root.refs.kChatBackend : null
        function onChannelActionResultChanged() {
            const r = JSON.parse(root.refs.kChatBackend.channelActionResult || "{}")
            if (r.op === "tags-load") root.tagLoads = root.tagLoads.concat([{ channel: r.channel, ok: r.ok, error: r.error || "" }])
        }
    }
    property var csData: ({})
    property int csDeadline: 0
    function testTeam() { return root.list.teams.find(t => t.name === "OST Test Team") || null }
    function testChannel(name) { const t = root.testTeam(); return t ? (t.channels || []).find(c => c.name === name) || null : null }
    function csGo(next, waitSteps) { root.cs = next; root.csDeadline = root.step + (waitSteps || 75) }
    function csResult() { return JSON.parse(root.refs.kChatBackend.channelActionResult || "{}") }
    function menuLabels(ch) {
        const m = root.list.channelMenuForTest(), t = root.testTeam()
        m.channel = ch; m.teamId = t.id; m.teamName = t.name; m.fromHierarchy = true
        return root.labels(m.listRowItems)
    }
    function channelStep(s) {
        const L = root.list, B = root.refs.kChatBackend
        const finish = () => { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
        if (s > 2 && root.step > root.csDeadline && root.cs !== "start") { root.check("channel check step " + root.cs + " in time", false); finish(); return }
        const t = root.testTeam()
        if (root.cs === "start") {
            if (s === 0) { root.refs.kRail.current = "chat"; return }
            if (!t) { if (s > 40) { root.check("OST Test Team listed", false); finish() } return }
            if (root.channelPhase === "setup") { B.channelAction("add-member-search", t.id, t.thread_id, "OST Test"); root.csGo("people") }
            else if (root.channelPhase === "leave") root.csGo("listed", 120)
            else if (root.channelPhase === "cleanup") root.csGo("delete")
            else if (root.channelPhase === "make") {
                if ((t.channels || []).some(c => (c.channel_type || 0) === 1 && c.name.startsWith("OST delete check"))) { root.log("a delete-check channel is already there"); finish(); return }
                B.channelAction("create-channel", t.id, t.thread_id, JSON.stringify({ name: root.deleteCheckName, description: "", type: "Private", layout: "PostReply", recommend: false }))
                root.csGo("made", 150)
            }
            else if (root.channelPhase === "tags") {
                // Manage channel tags on a private channel of the team: the
                // item, Manage channel on Tags, the channel's own tags read.
                const pv = (t.channels || []).find(c => (c.channel_type || 0) === 1)
                if (!pv) { root.check("a private channel in OST Test Team", false); finish(); return }
                const a = root.menuLabels(pv)
                root.log("private channel menu:", a)
                root.check("Manage channel tags after Manage channel on a private channel", a.indexOf("Manage channel tags") > a.indexOf("Manage channel") && a.indexOf("Manage team tags") < 0)
                root.csData = { ch: pv.id }
                L.manageChannelTags(pv.id)
                root.csGo("tagsRead", 60)
            }
            return
        }
        if (root.cs === "people") {
            const r = root.csResult()
            if (r.op !== "add-member-search" || !r.ok) return
            const p = r.data.people || []
            const mri = n => (p.find(x => x.name === n) || {}).mri || ""
            root.csData = { t2: mri("OST Test 2"), t3: mri("OST Test 3"), made: [] }
            root.log("members:", root.csData.t2, root.csData.t3)
            if (!root.csData.t2 || !root.csData.t3) { root.check("OST Test 2 and 3 found", false); finish(); return }
            root.csGo("create0")
            return
        }
        if (root.cs.startsWith("create")) {
            const i = Number(root.cs.slice(6))
            if (i >= 2) { root.csGo("owner", 120); B.reloadTeams(); return }
            const name = root.testChannelNames[i]
            const there = root.testChannel(name)
            if (there) {
                // (Made before: its members added again, which is harmless.)
                root.log("already there:", name)
                B.channelAction("channel-add-members", t.id, t.thread_id, JSON.stringify({ channel: there.id, users: [{ mri: root.csData.t2 }, { mri: root.csData.t3 }] }))
                root.csGo("added" + i)
                return
            }
            if (!root.csData["sent" + i]) {
                B.channelAction("create-channel", t.id, t.thread_id, JSON.stringify({ name: name, description: "", type: i === 0 ? "Private" : "Shared", layout: "PostReply", recommend: false }))
                const d = Object.assign({}, root.csData); d["sent" + i] = true; root.csData = d
                return
            }
            const r = root.csResult()
            if (r.op !== "create-channel") return
            root.check("made " + name, r.ok)
            if (!r.ok) { root.log(r.error); finish(); return }
            B.channelAction("channel-add-members", t.id, t.thread_id, JSON.stringify({ channel: r.data.id, users: [{ mri: root.csData.t2 }, { mri: root.csData.t3 }] }))
            root.csGo("added" + i)
            return
        }
        if (root.cs.startsWith("added")) {
            const i = Number(root.cs.slice(5))
            const r = root.csResult()
            if (r.op !== "channel-add-members") return
            root.check("OST Test 2 and 3 added to " + root.testChannelNames[i], r.ok)
            if (!r.ok) root.log(r.error)
            root.csGo("create" + (i + 1))
            return
        }
        if (root.cs === "owner") {
            const pv = root.testChannel(root.testChannelNames[0]), sh = root.testChannel(root.testChannelNames[1])
            if (!pv || !sh) { if (s % 10 === 0) B.reloadTeams(); return }
            const a = root.menuLabels(pv), b = root.menuLabels(sh)
            root.log("owner, private:", a); root.log("owner, shared:", b)
            root.check("owner: Leave channel on the private channel, no Share channel", a.indexOf("Leave channel") >= 0 && a.indexOf("Share channel") < 0)
            root.check("owner: Share channel on the shared channel, and Leave channel", b.indexOf("Share channel") >= 0 && b.indexOf("Leave channel") >= 0)
            root.check("Share channel ▸ With people, With team, With a team you own", JSON.stringify(L.channelMenuForTest().shareTargets.map(x => x.label)) === JSON.stringify(["With people", "With team", "With a team you own"]))
            finish()
            return
        }
        if (root.cs === "listed") {
            // (The member's test channels: either may be missing, as when
            // adding to one failed; given 40 steps to show.)
            const have = root.testChannelNames.filter(n => !!root.testChannel(n))
            if (have.length < 2 && root.step < root.csDeadline - 80) { if (s % 10 === 0) B.reloadTeams(); return }
            if (!have.length) { root.check("a test channel listed for the member", false); finish(); return }
            for (const n of have) {
                const a = root.menuLabels(root.testChannel(n))
                root.log("member,", n + ":", a)
                root.check("member: Leave channel, no Share channel, on " + n, a.indexOf("Leave channel") >= 0 && a.indexOf("Share channel") < 0)
            }
            root.csData = { i: 0, have: have }
            root.csGo("dialog")
            return
        }
        if (root.cs === "dialog") {
            const i = root.csData.i
            if (i >= root.csData.have.length) { root.csGo("gone", 120); return }
            const ch = root.testChannel(root.csData.have[i])
            const m = L.channelMenuForTest()
            root.menuLabels(ch)
            const d = m.leaveDialogForTest()
            d.start(ch)
            root.csGo("read")
            return
        }
        if (root.cs === "read") {
            const d = L.channelMenuForTest().leaveDialogForTest()
            if (!d.opened) return
            if (root.step < root.csDeadline - 72) return
            const nm = root.csData.have[root.csData.i]
            root.log("leave dialog", nm + ":", d.titleText, "|", d.actionText, "/", d.cancelText, "| owner:", d.lastOwner)
            root.shot("leave" + root.csData.i)
            root.check("leave dialog as Teams: Leave \"" + nm + "\" channel, Leave channel / Cancel", d.titleText === "Leave \"" + nm + "\" channel" && d.actionText === "Leave channel" && d.cancelText === "Cancel")
            d.close(); d.accepted()
            root.csData = { i: root.csData.i + 1, have: root.csData.have }
            root.csGo("dialog")
            return
        }
        if (root.cs === "gone") {
            if (root.csData.have.some(n => !!root.testChannel(n))) { if (s % 10 === 0) B.reloadTeams(); return }
            root.check("left: the channels are gone from the list", true)
            finish()
            return
        }
        if (root.cs === "tagsRead") {
            // (Every tags-load outcome is noted as it comes: Manage channel
            // makes other calls that would hide it from a look at the last.)
            const mc = root.refs.kManageChannel
            if (s % 5 === 0) root.log("manage channel:", mc ? mc.channelId : "-", "tab", mc ? mc.tab : "-", "tags seen", root.tagLoads.length)
            const mine = root.tagLoads.find(r => r.channel === root.csData.ch)
            if (!mine) return
            root.check("Manage channel opens on Tags", !!mc && mc.tab === "tags")
            root.check("Manage channel ▸ Tags reads the channel's own tags", mine.ok)
            if (!mine.ok) root.log(mine.error)
            root.shot("channel-tags")
            finish()
            return
        }
        if (root.cs === "made") {
            const r = root.csResult()
            if (r.op !== "create-channel") return
            root.check("made " + root.deleteCheckName, r.ok)
            if (r.ok) root.log("its thread:", r.data.id); else root.log(r.error)
            finish()
            return
        }
        if (root.cs === "delete") {
            const left = (t.channels || []).filter(c => root.isTestChannelName(c.name || ""))
            if (!left.length) { root.check("the test channels deleted through OST", true); finish(); return }
            if (!root.csData.sent) { for (const c of left) B.channelAction("delete-channel", t.id, c.id, ""); root.csData = { sent: true }; return }
            if (s % 10 === 0) B.reloadTeams()
            return
        }
    }
    // --chat-meeting-check=<phase> (TASK-0610 #8): a meeting chat you
    // declined leaves the list, as Teams. schedule (ost-test1): a Teams
    // meeting in 3 hours with OST Test 2 and 3, and a message in its chat.
    // decline (OST Test 2 or 3): the chat is listed, then the meeting is
    // declined and the chat leaves the list. cancel (ost-test1): cancels it.
    readonly property string meetingPhase: { const a = Qt.application.arguments.find(x => x.startsWith("--chat-meeting-check=")); return a ? a.split("=")[1] : "" }
    readonly property string meetingSubject: "OST declined meeting check"
    property var md: ({})
    property string ms: "start"
    property int msDeadline: 0
    function msGo(next, steps) { root.ms = next; root.msDeadline = root.step + (steps || 75) }
    function calEvents() { try { return JSON.parse(root.refs.kCalendarBackend.calendarJson || "[]") } catch (e) { return [] } }
    function testMeeting() { return root.calEvents().find(e => e.subject === root.meetingSubject && !e.is_cancelled) || null }
    /// Its chat: the event's chat id, else the thread in its join link.
    function meetingChat(ev) {
        if (!ev) return ""
        if (ev.chat_id) return ev.chat_id
        const m = decodeURIComponent(ev.join_url || "").match(/19:meeting_[^@\/]+@thread\.v2/)
        return m ? m[0] : ""
    }
    function loadCal() {
        const from = new Date(Date.now() - 3600 * 1000), to = new Date(Date.now() + 2 * 86400 * 1000)
        root.refs.kCalendarBackend.loadCalendar(from.toISOString(), to.toISOString())
    }
    Connections {
        target: root.meetingPhase && root.refs ? root.refs.kCalendarBackend : null
        function onCalendarActionDone(op, result, error) { root.md = Object.assign({}, root.md, { ["done_" + op]: error ? "error: " + error : "ok" }) }
    }
    function meetingStep(s) {
        const L = root.list, B = root.refs.kChatBackend, Cal = root.refs.kCalendarBackend
        const finish = () => { console.warn("CHATKEYS done, failures:", root.fails.length, JSON.stringify(root.fails)); Qt.quit() }
        if (s > 2 && root.ms !== "start" && root.step > root.msDeadline) { root.check("meeting check step " + root.ms + " in time", false); finish(); return }
        if (root.ms === "start") {
            if (s === 0) { root.refs.kRail.current = "chat"; return }
            if (s < 4) return
            root.loadCal()
            root.msGo(root.meetingPhase === "schedule" ? "made?" : root.meetingPhase === "decline" ? "find" : "cancel")
            return
        }
        if (root.ms === "made?") {
            if (s % 8 === 0) root.loadCal()
            if (root.step < root.msDeadline - 70) return
            const ev = root.testMeeting()
            if (ev) { root.log("already scheduled:", ev.id); root.msGo("post", 120); return }
            const start = new Date(Date.now() + 3 * 3600 * 1000), end = new Date(start.getTime() + 30 * 60 * 1000)
            const form = { subject: root.meetingSubject, start: start.toISOString(), end: end.toISOString(), online: true, showAs: "busy",
                           attendees: [{ address: "ost-test2@scnetsolutions.com", name: "OST Test 2", type: "Required" },
                                       { address: "ost-test3@scnetsolutions.com", name: "OST Test 3", type: "Required" }],
                           bodyHtml: "", location: "" }
            Cal.calendarAction("schedule", JSON.stringify({ form: form }))
            root.msGo("scheduled", 120)
            return
        }
        if (root.ms === "scheduled") {
            if (!root.md.done_schedule) return
            root.check("meeting scheduled", root.md.done_schedule === "ok")
            if (root.md.done_schedule !== "ok") { root.log(root.md.done_schedule); finish(); return }
            root.msGo("post", 120)
            return
        }
        if (root.ms === "post") {
            if (s % 6 === 0) { root.loadCal(); root.log("events:", root.calEvents().length, "meeting:", JSON.stringify(root.testMeeting() || {}).slice(0, 200)) }
            const ev = root.testMeeting()
            const chat = root.meetingChat(ev)
            if (!chat) return
            root.log("meeting chat:", chat)
            B.sendChatWindowMessage(chat, "OST declined meeting check: a message so the chat would be listed", "[]", "")
            root.msGo("posted", 20)
            return
        }
        if (root.ms === "posted") { if (root.step >= root.msDeadline - 2) { root.check("a message posted in the meeting chat", true); finish() } return }
        if (root.ms === "find") {
            if (s % 6 === 0) { root.loadCal(); B.retryChats() }
            const ev = root.testMeeting()
            const chat = root.meetingChat(ev)
            if (s % 6 === 0) { const c = L.chats.find(x => x.id === chat); root.log("find: event", !!ev, "response", ev ? ev.response : "", "chat", chat, "in list", !!c, c ? "hidden " + c.hidden : "") }
            if (!chat) return
            const listed = L.chats.some(c => c.id === chat && !c.hidden)
            if (!listed) return
            root.md = Object.assign({}, root.md, { ev: ev, chat: chat })
            root.check("the meeting chat is listed before declining", true)
            root.shot("meeting-before")
            Cal.calendarAction("respond", JSON.stringify({ id: ev.id, event: { id: ev.id, ical_uid: ev.ical_uid, event_type: ev.event_type, start_utc: ev.start_utc, series_master_id: ev.series_master_id }, series: false, response: "decline", send: true, note: "" }))
            root.msGo("declined", 200)
            return
        }
        if (root.ms === "declined") {
            if (!root.md.done_respond) return
            if (root.md.done_respond !== "ok") { root.check("declined", false); root.log(root.md.done_respond); finish(); return }
            if (s % 8 === 0) B.retryChats()
            const id = root.md.chat
            const c = L.chats.find(x => x.id === id)
            if (c && !c.hidden) return
            root.check("a declined meeting's chat leaves the list (Teams' rsvpStatus rule)", true)
            root.shot("meeting-after")
            finish()
            return
        }
        if (root.ms === "cancel") {
            if (s % 8 === 0) root.loadCal()
            if (!root.md.sent) {
                if (root.step < root.msDeadline - 70) return
                const ev = root.testMeeting()
                if (!ev) { root.check("no test meeting left", true); finish(); return }
                Cal.calendarAction("cancel", JSON.stringify({ event: ev, teamId: "", note: "", scope: "" }))
                root.md = { sent: true }
                return
            }
            if (!root.md.done_cancel) return
            root.check("the test meeting cancelled", root.md.done_cancel === "ok")
            finish()
            return
        }
    }
    property string favId: ""
    property var sectionOrder: []
    property var discoverWin: null
    property string teamId: ""
    property bool teamWasOpen: true
    property bool toastSeen: false
    Connections {
        target: root.refs ? root.refs.kChatBackend : null
        function onChannelActionResultChanged() {
            const r = JSON.parse(root.refs.kChatBackend.channelActionResult || "{}")
            if (r.op === "team-collapsed") { root.log("team-collapsed", r.ok); if (!r.ok) root.toastSeen = true }
        }
    }
    property string typed: ""
    property string typedTarget: ""
    property bool mine: false
    property bool dropped: false
    property int windowsBefore: 0
}
