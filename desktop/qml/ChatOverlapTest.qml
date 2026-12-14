import QtQuick
import "overlap_check.mjs" as Overlap

// --chat-overlap-test (TASK-0785): the chat view checked for what it draws
// over itself (overlap_check.mjs: text over text, text over an icon, text
// covered by a fill painted after it, text past its box, past a list's side
// or past the window) in a one-on-one chat, a group chat and a channel, at
// 1008 x 650, 1184 x 712, 1384 x 900 and 1600 x 712, in Light, Dark and High
// contrast; and each chat once more opened without its name (as a call or a
// notification opens it), where "Select a chat to start messaging" used to
// show over the messages. CHATOVERLAP ok / FAIL lines (each finding logged),
// then `CHATOVERLAP done, failures: N`. `--open-chat=<id>,<id>…` picks the
// chats (default: the chat list's first one-on-one, group chat and channel);
// with --shots=<dir>, chatoverlap-*.png. Nothing is sent or changed.
Item {
    id: root
    property var win
    property var refs
    property var fails: []
    property var steps: []
    property int at: 0
    property int waits: 0
    readonly property var sizes: [[1008, 650], [1184, 712], [1384, 900], [1600, 712]]
    readonly property var themes: ["light", "dark", "hc"]
    readonly property var conv: refs ? refs.kConversation : null
    readonly property var enums: ({ ElideNone: Text.ElideNone, NoWrap: Text.NoWrap, AlignRight: Text.AlignRight, AlignHCenter: Text.AlignHCenter, AlignBottom: Text.AlignBottom, AlignVCenter: Text.AlignVCenter })
    function log(...a) { console.warn("CHATOVERLAP", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x))) }
    function check(name, ok) { console.warn("CHATOVERLAP", ok ? "ok  " : "FAIL", name); if (!ok) fails.push(name) }
    function shot(name) {
        const p = Qt.application.arguments.find(a => a.startsWith("--shots="))
        if (p) root.win.contentItem.grabToImage(r => r.saveToFile(p.slice(8) + "/chatoverlap-" + name + ".png"))
    }
    // (The theme through the conversation's own reference to it.)
    function setTheme(t) { const th = root.conv.th; th.highContrast = t === "hc"; th.dark = t === "dark" }
    /// The chats to check: --open-chat's, else the list's first one-on-one,
    /// group chat and channel.
    function pickChats() {
        const chats = root.refs.kChatList.chats
        const arg = Qt.application.arguments.find(a => a.startsWith("--open-chat="))
        if (arg) return arg.slice(12).split(",").map(id => chats.find(c => c.id === id) || { id: id, name: "" })
        const one = chats.find(c => c.id.endsWith("@unq.gbl.spaces"))
        const group = chats.find(c => c.id.endsWith("@thread.v2") && !c.isMeeting)
        // (Channels aren't in the chat list: the first team's first channel.)
        const teams = root.refs.kChatBackend.teamsJson ? JSON.parse(root.refs.kChatBackend.teamsJson) : []
        const team = teams.find(t => (t.channels || []).length > 0)
        const channel = team ? { id: team.channels[0].id, name: team.channels[0].name } : null
        // (Each kind is checked: one the account hasn't fails the run.)
        root.check("a one-on-one chat to check", !!one)
        root.check("a group chat to check", !!group)
        root.check("a channel to check", !!channel)
        return [one, group, channel].filter(c => !!c)
    }
    function plan() {
        const out = []
        for (const c of pickChats()) {
            out.push({ open: c, name: c.name })
            for (const t of root.themes)
                for (const s of root.sizes) out.push({ check: c.name + " " + s[0] + "x" + s[1] + " " + t, size: s, theme: t })
            // Opened without its name, as a call or a notification opens it.
            out.push({ open: c, name: "" })
            out.push({ check: c.name + " opened without its name", size: [1384, 900], theme: "light", nameless: c.name })
        }
        return out
    }
    function runCheck(s) {
        const found = Overlap.findOverlaps(root.conv, root.win.contentItem.width, root.enums)
        root.check(s.check + (found.length ? " (" + found.length + " found)" : ""), found.length === 0)
        for (const f of found) root.log("  ", f)
        if (s.nameless !== undefined) {
            // The chat's header and compose box show, with its name.
            const named = root.refs.kChatBackend.currentChatName
            root.check(s.check + ": named " + named, named === s.nameless)
        }
        root.shot(s.check.replace(/[^A-Za-z0-9]+/g, "-"))
    }
    Timer {
        interval: 1500; repeat: true; running: !!root.win && !!root.refs && root.refs.backendReady
        onTriggered: {
            if (root.steps.length === 0) {
                root.steps = root.plan()
                root.log("steps", root.steps.length)
                if (root.steps.length === 0) { root.check("chats to check", false); Qt.quit(); return }
            }
            if (root.at >= root.steps.length) {
                root.setTheme("light")
                console.warn("CHATOVERLAP done, failures:", root.fails.length, JSON.stringify(root.fails))
                Qt.quit()
                return
            }
            const s = root.steps[root.at]
            if (s.open) {
                root.refs.kRail.current = "chat"
                root.refs.kChatBackend.selectChat(s.open.id, s.name)
                root.at++
                return
            }
            // A size and theme set on one tick, checked on the next (the
            // messages and their layout settle between).
            if (!s.ready) {
                root.win.width = s.size[0]; root.win.height = s.size[1]
                root.setTheme(s.theme)
                s.ready = true
                return
            }
            root.runCheck(s)
            root.at++
        }
    }
}
