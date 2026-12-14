import QtQuick

// --perf-test (TASK-0458, TASK-0476): times what using OST feels like, for
// the benchmarks in docs/perf/benchmarks.md (tools/perf/ runs it).
// --perf-t0=<epoch ms> is when the launch began (else when this loaded).
// Each measurement waits for its content and then for one presented frame
// (frameSwapped). Logs PERF lines on stderr:
//   PERF qml_ready <ms since t0>                 Main.qml created (no sign-in needed)
//   PERF first_frame <ms since t0>               the first frame presented
//   PERF chatlist <ms since t0> chats <n>        the chat list first shown
//   PERF interactive <ms since t0>               … and the chat open at start shows its messages
//   PERF chat <i> "<name>" open <ms> since_t0 <ms>   a chat's messages shown
//   PERF channel "<team>/<channel>" open <ms> since_t0 <ms>
//   PERF <metric> <value> [details]              the --perf-suite steps below
//   PERF done
// --perf-suite=<step,step…> picks the steps (default "chats,channel", the
// TASK-0458 set). Steps:
//   chats     open --perf-chats=<name>|<name>|… (~ for spaces; default the
//             first three in the list other than the one open at start)
//   channel   open --perf-channel=<team>/<channel> (default the first
//             team's first channel)
//   scroll    the chat list scrolled top to bottom and back, 5 times, at 4000 px/s:
//             chatlist_scroll_p50 / _p90 (frame interval ms), _jank (% of
//             frames over 25 ms)
//   older     in the first --perf-chats chat, scroll to the top until the
//             200th message behind the newest is loaded and shown:
//             scrollback_200 (scrollback_all: the oldest of a shorter chat)
//   send      --perf-send-runs (5) messages "OST perf <nonce>" to the first
//             --perf-chats chat: send_delivered (sent to the server's id);
//             each is deleted again
//   receive   for --perf-receive-secs (120), in --perf-receive-chat=<name>:
//             receive_latency for each "OST perf ping <epoch ms>" that
//             arrives (tools/perf/ping.sh sends them), to the frame that
//             shows it ("model": to the timeline that has it)
//   teams     switch_teams: in the unified Chat and Teams view, a team
//             (--perf-switch-team, default --perf-channel's team) chosen
//             to its channels shown, --perf-switch-runs (5) times; in the
//             separate layout, the Teams app picked to its team list
//   thread    in the --perf-channel channel, the post with most replies:
//             open_thread
//   search    --perf-search ("ost te") typed in the search box:
//             search_people (people suggestions shown); then
//             --perf-search-messages ("perf") and Enter: search_messages
//             (the results page's first hits)
//   calendar  calendar_week
//   popups    popup_open: the title bar's, the chat list's and the open
//             chat's menus and flyouts, the emoji picker, your profile card
//             and a Calendar event's card, each opened twice
//   onedrive  My files: onedrive_root; the "OST perf 300" folder's
//             first page shown: onedrive_folder300
//   seedchats make the --perf-seed-chats (2) group chats "OST perf chat <n>"
//             with --perf-seed-oids, each with a message (chats20's set)
//   seed300 / unseed300   make / delete (and purge) the "OST perf 300"
//             folder with 300 folders in it
//   meeting   schedule "OST perf meeting" (--perf-meeting-subject), a Teams
//             meeting starting in 5 min, unless this week has one; logs
//             meeting_url <join link> for --perf-meeting and Teams' runs
//   unmeeting delete this week's "OST perf meeting" (the join step's
//             meeting) from the calendar
//   join      --perf-meeting=<join url>: pre-join, then Join now to
//             connected: join_meeting; leaves after 5 s
//   call      Teams' echo-bot test call: call_connect; call_cpu_start /
//             call_cpu_end mark 15 s of the call for CPU sampling
//   chats20   open 20 chats 1.5 s apart (--perf-chats20=<id>|…, else the
//             first 20), then chats20_done (RAM sampling)
//   gifs      in the first --perf-chats chat, each GIF and sticker played
//             through once: gif_each per picture, then gif_kept_mb (the
//             memory playing them kept, MB), gifs, decoded_mb (all their
//             frames decoded) and looped (how many started over)
//   idle      idle_start, --perf-idle-secs (600) later idle_sample, 60 s
//             later idle_end (RAM and CPU sampling); idle_activity <what>
//             for each banner, call state or other-device call in between
//             (the run is then not a clean idle)
// --perf-startup: only qml_ready and first_frame (or "first_frame timeout"
// at --perf-startup-deadline), then quit (CI guard; no
// sign-in needed). Quits at the end unless --perf-stay. Nothing is changed
// except by send (deleted again) and seed300/unseed300.
Item {
    id: perf
    property var win
    // The window's views by name (HarnessTests.qml).
    property var refs
    visible: false

    function arg(name, dflt) {
        const a = Qt.application.arguments.find(x => x.startsWith(name + "="))
        return a ? a.slice(name.length + 1).replace(/~/g, " ") : (dflt === undefined ? "" : dflt)
    }
    function has(flag) { return Qt.application.arguments.indexOf(flag) >= 0 }
    readonly property real t0: Number(arg("--perf-t0")) || Date.now()
    function since() { return Math.round(Date.now() - t0) }
    function log(...a) { console.warn("PERF", ...a) }

    // ---- Waiting: conditions polled every 10 ms, then one frame ----
    property var waits: []
    property var frameWaits: []
    function waitFor(cond, timeoutMs, cb) {
        waits = waits.concat([{ cond: cond, until: Date.now() + timeoutMs, cb: cb }])
    }
    function afterFrame(cb) {
        frameWaits = frameWaits.concat([cb])
        if (win) win.requestUpdate()
        frameFallback.restart()
    }
    // A window that isn't exposed (another desktop, minimized) presents no
    // frame: the waits go on after 250 ms rather than never.
    Timer {
        id: frameFallback
        interval: 250
        onTriggered: {
            const cbs = perf.frameWaits
            perf.frameWaits = []
            if (cbs.length) perf.log("noframe", cbs.length)
            for (const cb of cbs) cb(false)
        }
    }
    // cond, then a presented frame: cb(ms since start, true), or (…, false)
    // on a timeout or when no frame was presented (an unexposed window:
    // nothing was measured, and the steps log no number).
    function timed(start, cond, timeoutMs, cb) {
        waitFor(cond, timeoutMs, ok => {
            if (!ok) { cb(Math.round(Date.now() - start), false); return }
            afterFrame(presented => cb(Math.round(Date.now() - start), presented))
        })
    }
    // A pause: a one-shot timer of its own, not the 10 ms poll above (which
    // woke the app 100 times a second for the whole idle measurement and
    // was most of the CPU it measured; TASK-0492).
    Component { id: pauseTimer; Timer { property var cb; running: true; onTriggered: { const f = cb; destroy(); f() } } }
    function later(ms, cb) { pauseTimer.createObject(perf, { interval: Math.max(1, ms), cb: cb }) }
    Timer {
        interval: 10; repeat: true; running: perf.waits.length > 0
        onTriggered: {
            const now = Date.now(), keep = [], fire = []
            for (const w of perf.waits) {
                let ok = false
                try { ok = !!w.cond() } catch (e) {}
                if (ok) fire.push([w, true])
                else if (now > w.until) fire.push([w, false])
                else keep.push(w)
            }
            perf.waits = keep
            for (const f of fire) f[0].cb(f[1])
        }
    }
    property real lastFrame: 0
    property var frameLog: null
    Connections {
        target: perf.win
        function onFrameSwapped() {
            const now = Date.now()
            if (perf.frameLog && perf.lastFrame > 0) perf.frameLog.push(now - perf.lastFrame)
            perf.lastFrame = now
            if (perf.firstFrame < 0) { perf.firstFrame = perf.since(); perf.log("first_frame", perf.firstFrame) }
            if (perf.frameWaits.length) {
                const cbs = perf.frameWaits
                perf.frameWaits = []
                for (const cb of cbs) cb(true)
            }
        }
    }
    property int firstFrame: -1

    // ---- Helpers ----
    readonly property var be: refs ? refs.kBackend : null
    readonly property var callBe: refs ? refs.kCallBackend : null
    readonly property var chatBe: refs ? refs.kChatBackend : null
    readonly property var files: refs ? refs.kFilesBackend : null
    readonly property var cal: refs ? refs.kCalendarBackend : null
    function messages() { try { return JSON.parse(chatBe.messagesJson || "[]") } catch (e) { return [] } }
    function chats() { return refs.kChatList.chats }
    function findChat(n) {
        const cs = chats()
        return cs.find(c => c.name === n) || cs.find(c => (c.name || "").indexOf(n) >= 0) || null
    }
    function wantedChats() {
        return arg("--perf-chats").split("|").filter(s => s.length > 0)
    }
    function pickChats() {
        const want = wantedChats()
        // (Named chats keep their places: a missing one is null, so chat i
        // is always the i-th --perf-chats name.)
        if (want.length > 0) return want.map(findChat)
        const open = chatBe.currentChatId
        return chats().filter(c => c.id !== open && !c.id.startsWith("48:")).slice(0, 3)
    }
    function pickChannel() {
        let teams = []
        try { teams = JSON.parse(chatBe.teamsJson || "[]") } catch (e) {}
        const spec = arg("--perf-channel").split("/")
        const team = spec.length === 2 ? teams.find(t => t.name === spec[0]) : teams.find(t => (t.channels || []).length > 0)
        if (!team) return null
        const ch = spec.length === 2 ? (team.channels || []).find(c => c.name === spec[1]) : team.channels[0]
        return ch ? { id: ch.id, name: team.name + "/" + ch.name } : null
    }
    function shownFor(id) { return () => chatBe.currentChatId === id && (chatBe.messagesJson || "[]").length > 2 }
    // Open a chat or channel: cb(ms, ok) once its messages are shown.
    function openTimed(id, name, cb) {
        if (refs.kRail.current !== "chat") refs.kRail.pickNow("chat")
        var start = Date.now()
        chatBe.selectChat(id, name)
        timed(start, shownFor(id), 60000, cb)
    }
    // Leave the open chat, so the next open isn't a no-op.
    function neutral(cb) {
        if (refs.kRail.current !== "chat") refs.kRail.pickNow("chat")
        later(1500, cb)
    }
    // The flickables under an item (depth first).
    function flickables(item, out) {
        for (const c of item.children) {
            if (c.contentHeight !== undefined && c.flick !== undefined && c.visible) out.push(c)
            flickables(c, out)
        }
        return out
    }
    function quantile(xs, q) {
        if (!xs.length) return -1
        const s = xs.slice().sort((a, b) => a - b)
        return s[Math.min(s.length - 1, Math.max(0, Math.ceil(q * s.length) - 1))]
    }

    // ---- Steps ----
    property var steps: []
    property int stepIndex: 0
    function next() {
        if (stepIndex >= steps.length) { finish(); return }
        const s = steps[stepIndex++]
        const f = perf["step_" + s]
        if (!f) { log("unknown_step", s); next(); return }
        neutral(() => f(() => perf.next()))
    }

    function step_chats(done) {
        const targets = pickChats()
        log("chats", JSON.stringify(targets.map(c => c ? c.name : null)), JSON.stringify(targets.map(c => c ? c.id : null)))
        var i = 0
        var one = () => {
            if (i >= targets.length) { done(); return }
            var c = targets[i]
            if (!c) { log("chat", i, "missing"); i++; one(); return }
            // A chat open already is first left for another one.
            if (chatBe.currentChatId === c.id) {
                var other = chats().find(x => targets.indexOf(x) < 0 && !x.id.startsWith("48:"))
                if (other) { chatBe.selectChat(other.id, other.name); later(3000, one); return }
            }
            openTimed(c.id, c.name, (ms, ok) => {
                log("chat", i, JSON.stringify(c.name), ok ? "open" : "timeout", ms, "since_t0", since())
                i++
                later(1500, one)
            })
        }
        one()
    }

    function step_channel(done) {
        waitFor(() => !!pickChannel(), 30000, ok => {
            var ch = pickChannel()
            if (!ch) { log("channel none"); done(); return }
            openTimed(ch.id, ch.name, (ms, ok2) => {
                log("channel", JSON.stringify(ch.name), ok2 ? "open" : "timeout", ms, "since_t0", since())
                done()
            })
        })
    }

    function step_scroll(done) {
        const fl = flickables(refs.kChatList, []).sort((a, b) => b.contentHeight - a.contentHeight)[0]
        if (!fl || fl.contentHeight <= fl.height) { log("chatlist_scroll none"); done(); return }
        const top = fl.originY, bottom = fl.originY + fl.contentHeight - fl.height
        const speed = 4.0  // px per ms
        let dir = 1, passes = 0, last = Date.now()
        fl.contentY = top
        frameLog = []
        lastFrame = 0
        const tick = () => {
            var now = Date.now(), dt = now - last
            last = now
            var y = fl.contentY + dir * speed * dt
            if (y >= bottom) { y = bottom; dir = -1; passes++ }
            else if (y <= top) { y = top; dir = 1; passes++ }
            fl.contentY = y
            if (passes >= 10) {
                var f = frameLog
                frameLog = null
                // No frames (an unexposed window): nothing was measured.
                if (f.length < 2) {
                    log("chatlist_scroll_p50 noframes")
                } else {
                    log("chatlist_scroll_p50", quantile(f, 0.5), "frames", f.length, "px", Math.round(bottom - top))
                    log("chatlist_scroll_p90", quantile(f, 0.9))
                    log("chatlist_scroll_jank", Math.round(1000 * f.filter(x => x > 25).length / f.length) / 10)
                }
                fl.contentY = top
                done()
                return
            }
            afterFrame(tick)
        }
        afterFrame(tick)
    }

    // Chat switches (TASK-0515): --perf-switches (default 50) opens, one
    // after another, the --perf-chats chats in turn, each time timed from
    // the switch to its messages shown. RUST_LOG=ost_perf=debug logs the
    // rows' delegate cost of each switch ("delegates made for the rows").
    function step_switches(done) {
        const targets = pickChats().filter(c => !!c)
        const n = Number(arg("--perf-switches", "50"))
        if (targets.length < 2) { log("switch none"); done(); return }
        const times = []
        var i = 0
        var one = () => {
            if (i >= n) {
                log("switch_p50", quantile(times, 0.5), "p90", quantile(times, 0.9), "n", times.length)
                done()
                return
            }
            var c = targets[i % targets.length]
            openTimed(c.id, c.name, (ms, ok) => {
                if (ok) times.push(ms)
                log("switch", JSON.stringify(c.name), ok ? "open" : "timeout", ms, "i", i)
                i++
                later(600, one)
            })
        }
        one()
    }

    // Scrolling a long chat (TASK-0515): the first --perf-chats chat with
    // all its older messages loaded, scrolled oldest to newest and back 10
    // times at 4 px/ms, as step_scroll does the chat list; frame intervals.
    function step_convscroll(done) {
        const c = pickChats()[0]
        if (!c) { log("convscroll none"); done(); return }
        openTimed(c.id, c.name, (openMs, opened) => {
            if (!opened) { log("convscroll timeout"); done(); return }
            later(1500, () => {
                var list = flickables(refs.kConversation, []).filter(l => l.positionViewAtEnd !== undefined)
                    .sort((a, b) => b.count - a.count)[0]
                if (!list) { log("convscroll nolist"); done(); return }
                var start = Date.now()
                var scroll = () => {
                    var speed = 4.0
                    var dir = -1, passes = 0, last = Date.now()
                    list.positionViewAtBeginning()
                    frameLog = []
                    lastFrame = 0
                    var tick = () => {
                        var now = Date.now(), dt = now - last
                        last = now
                        var top = list.originY, bottom = list.originY + list.contentHeight - list.height
                        var y = list.contentY + dir * speed * dt
                        if (y >= bottom) { y = bottom; dir = -1; passes++ }
                        else if (y <= top) { y = top; dir = 1; passes++ }
                        list.contentY = y
                        if (passes >= 10) {
                            var f = frameLog
                            frameLog = null
                            if (f.length < 2) log("convscroll_p50 noframes")
                            else {
                                log("convscroll_p50", quantile(f, 0.5), "frames", f.length, "rows", list.count, "px", Math.round(list.contentHeight))
                                log("convscroll_p90", quantile(f, 0.9), "p99", quantile(f, 0.99), "max", quantile(f, 1))
                                log("convscroll_jank", Math.round(1000 * f.filter(x => x > 25).length / f.length) / 10)
                            }
                            list.positionViewAtBeginning()
                            done()
                            return
                        }
                        afterFrame(tick)
                    }
                    afterFrame(tick)
                }
                var loadAll = () => {
                    if (!chatBe.messagesHasOlder && !chatBe.messagesLoadingOlder) { later(1500, scroll); return }
                    if (Date.now() - start > 120000) { log("convscroll older_timeout"); scroll(); return }
                    if (!chatBe.messagesLoadingOlder) list.positionViewAtEnd()
                    later(100, loadAll)
                }
                loadAll()
            })
        })
    }

    function step_older(done) {
        const c = pickChats()[0]
        if (!c) { log("scrollback_200 none"); done(); return }
        openTimed(c.id, c.name, (openMs, opened) => {
            // A chat whose messages never loaded has nothing to scroll back.
            if (!opened) { log("scrollback_200 timeout", "open failed"); done(); return }
            later(1500, () => {
                var lists = flickables(refs.kConversation, []).filter(l => l.positionViewAtEnd !== undefined)
                    .sort((a, b) => b.count - a.count)
                var list = lists[0]
                if (!list) { log("scrollback_200 nolist"); done(); return }
                var n0 = messages().length
                var start = Date.now()
                var push = () => list.positionViewAtEnd()
                push()
                var poll = () => {
                    var n = messages().length
                    // The 200th message behind the newest loaded, and the
                    // view at the top (OST's first page may hold them all).
                    if (n > 200 || (!chatBe.messagesHasOlder && !chatBe.messagesLoadingOlder)) {
                        afterFrame(presented => {
                            // A chat with 200 or fewer messages: the time to
                            // its oldest one (Teams' side: scrollback_all).
                            log(n > 200 ? "scrollback_200" : "scrollback_all", presented ? Math.round(Date.now() - start) : "noframe", "at_open", n0, "loaded", n - n0, "has_older", chatBe.messagesHasOlder)
                            done()
                        })
                        return
                    }
                    if (Date.now() - start > 120000) { log("scrollback_200 timeout", "at_open", n0, "loaded", n - n0); done(); return }
                    if (!chatBe.messagesLoadingOlder) push()
                    later(30, poll)
                }
                later(30, poll)
            })
        })
    }

    function step_send(done) {
        const c = pickChats()[0]
        if (!c) { log("send_delivered none"); done(); return }
        const runs = Number(arg("--perf-send-runs", "5"))
        var i = 0
        // Every test message is deleted, a late one (the outbox retries a
        // send for minutes) once it arrives: up to 5 minutes after the runs.
        let pending = []
        const sentOf = nonce => messages().find(m => (m.text || "").indexOf(nonce) >= 0 && m.mine && !m.send_state && /^\d+$/.test(m.id))
        const sweep = () => {
            pending = pending.filter(nonce => {
                var m = sentOf(nonce)
                if (m) chatBe.deleteMessage(m.id)
                return !m
            })
        }
        const cleanup = () => {
            var until = Date.now() + 300000
            var poll = () => {
                sweep()
                if (!pending.length) { done(); return }
                if (Date.now() > until) { log("send_cleanup_left", pending.length, "nonces", pending.join(",")); done(); return }
                later(2000, poll)
            }
            poll()
        }
        openTimed(c.id, c.name, () => {
            var one = () => {
                if (i >= runs) { cleanup(); return }
                var nonce = Math.random().toString(36).slice(2, 10)
                var text = "OST perf " + nonce
                pending.push(nonce)
                var start = Date.now()
                chatBe.sendMessage(text)
                timed(start, () => !!sentOf(nonce), 30000, (ms, ok) => {
                    log("send_delivered", ok ? ms : "timeout", "run", i)
                    later(2000, () => {
                        sweep()
                        i++
                        later(3000, one)
                    })
                })
            }
            later(1500, one)
        })
    }

    function step_receive(done) {
        const c = findChat(arg("--perf-receive-chat", "OST group test"))
        if (!c) { log("receive_latency nochat"); done(); return }
        const seen = {}, pings = []
        const secs = Number(arg("--perf-receive-secs", "120"))
        openTimed(c.id, c.name, () => {
            log("receive_chat", JSON.stringify(c.id))
            var end = Date.now() + secs * 1000
            // Each new "OST perf ping <epoch ms>" from someone else, timed
            // when the timeline that has it is set (one parse a change,
            // not a poll), to the frame that shows it, as Teams' side is
            // timed (teams_cdp.mjs receive).
            var check = () => {
                if (chatBe.currentChatId !== c.id) return
                if ((chatBe.messagesJson || "").indexOf("OST perf ping ") < 0) return
                var inModel = Date.now()
                for (var m of messages()) {
                    var g = /OST perf ping (\d{13})/.exec(m.text || "")
                    if (!g || seen[m.id] || m.mine) continue
                    seen[m.id] = true
                    pings.push(m.id)
                    // (No frame presented, an unexposed window: no number,
                    // as the other frame-timed steps. Arguments, so each
                    // ping's callback keeps its own sentAt and id.)
                    var timed = (sentAt, id) => afterFrame(presented => presented
                        ? log("receive_latency", Math.round(Date.now() - sentAt), "id", id, "model", Math.round(inModel - sentAt))
                        : log("receive_latency", "noframe", "id", id, "model", Math.round(inModel - sentAt)))
                    timed(Number(g[1]), m.id)
                }
            }
            // The pings already there aren't measured.
            for (var m of messages()) seen[m.id] = true
            receiveWatch.check = check
            var stop = () => {
                if (Date.now() < end) { later(1000, stop); return }
                receiveWatch.check = null
                log("receive_ids", pings.join(","))
                done()
            }
            stop()
        })
    }
    Connections {
        id: receiveWatch
        property var check: null
        target: receiveWatch.check ? perf.chatBe : null
        function onMessagesJsonChanged() { if (receiveWatch.check) receiveWatch.check() }
    }

    // switch_teams in the unified Chat and Teams view (Teams' simple
    // collaboration layout, which both clients show in this tenant):
    // choosing a team (its header in Teams and channels, collapsed) to its
    // channels shown, --perf-switch-runs (5) times. In the separate
    // layout: the Teams app picked to its team list.
    function step_teams(done) {
        if (refs.kRail.split) {
            var start = Date.now()
            refs.kRail.pickNow("teams")
            timed(start, () => win.collabPane === "teams" && (chatBe.teamsJson || "[]").length > 2, 30000, (ms, ok) => {
                log("switch_teams", ok ? ms : "timeout", "split")
                refs.kRail.pickNow("chat")
                done()
            })
            return
        }
        const name = arg("--perf-switch-team", (arg("--perf-channel") || "/").split("/")[0])
        const runs = Number(arg("--perf-switch-runs", "5"))
        let teams = []
        try { teams = JSON.parse(chatBe.teamsJson || "[]") } catch (e) {}
        const team = teams.find(t => t.name === name) || teams.find(t => (t.channels || []).length > 0)
        const header = team ? refs.kChatList.rowsForTest["team:" + team.id] : null
        const rows = header ? header.parent : null
        if (!rows || !(team.channels || []).length) { log("switch_teams noteam", JSON.stringify(name)); done(); return }
        const wasOpen = rows.userOpen
        // Its channel rows laid out (the header is the column's first child).
        const shown = () => rows.open && rows.children.some(ch => ch !== header && ch.visible && ch.height > 0)
        var i = 0
        var one = () => {
            if (i++ >= runs) { rows.userOpen = wasOpen; done(); return }
            rows.userOpen = false
            later(1500, () => {
                var start = Date.now()
                rows.userOpen = true
                timed(start, shown, 30000, (ms, ok) => {
                    log("switch_teams", ok ? ms : "timeout", "unified", JSON.stringify(team.name), "channels", team.channels.length)
                    later(1500, one)
                })
            })
        }
        one()
    }

    function step_thread(done) {
        const ch = pickChannel()
        if (!ch) { log("open_thread none"); done(); return }
        openTimed(ch.id, ch.name, () => {
            later(1500, () => {
                var ms = messages(), counts = {}
                for (var m of ms) if (m.root_id && m.root_id !== m.id) counts[m.root_id] = (counts[m.root_id] || 0) + 1
                var root = Object.keys(counts).sort((a, b) => counts[b] - counts[a])[0]
                if (!root) { log("open_thread noreplies"); done(); return }
                var has = () => {
                    var all = {}
                    try { all = JSON.parse(chatBe.threadWindowsJson || "{}") } catch (e) {}
                    var k = Object.keys(all).find(k => k.endsWith("messageid=" + root))
                    return k && all[k].length > 1
                }
                var start = Date.now()
                refs.kConversation.openPostView(root)
                timed(start, has, 30000, (t, ok) => {
                    log("open_thread", ok ? t : "timeout", "replies", counts[root])
                    refs.kConversation.postViewRoot = ""
                    done()
                })
            })
        })
    }

    function step_search(done) {
        const tb = refs.kTitleBar
        const q = arg("--perf-search", "ost te")
        tb.searchStepForTest("esc")
        tb.searchStepForTest("focus")
        later(1500, () => {
            var people = () => {
                var s = JSON.parse(tb.searchStateForTest())
                return s.text === q && s.groups.some(g => g[2].some(r => /person|people|contact/.test(r)))
            }
            var start = Date.now()
            tb.searchStepForTest("type:" + q)
            timed(start, people, 30000, (ms, ok) => {
                log("search_people", ok ? ms : "timeout")
                var before = chatBe.searchPageJson
                var hits = () => {
                    if (chatBe.searchPageJson === before) return false
                    return /"hits":\s*\[\s*\{/.test(chatBe.searchPageJson)
                }
                tb.searchStepForTest("esc")
                tb.searchStepForTest("focus")
                tb.searchStepForTest("type:" + arg("--perf-search-messages", "perf"))
                var s2 = Date.now()
                tb.searchStepForTest("enter")
                timed(s2, hits, 30000, (ms2, ok2) => {
                    log("search_messages", ok2 ? ms2 : "timeout")
                    tb.searchStepForTest("esc")
                    refs.kRail.pickNow("chat")
                    done()
                })
            })
        })
    }

    function step_calendar(done) {
        // The week's events, loaded now or (preloaded) already there.
        const preloaded = (cal.calendarJson || "").length > 2
        var start = Date.now()
        refs.kRail.pickNow("calendar")
        timed(start, () => refs.kCalendar.visible && (cal.calendarJson || "").length > 2, 30000, (ms, ok) => {
            log("calendar_week", ok ? ms : "timeout", "preloaded", preloaded ? 1 : 0)
            refs.kRail.pickNow("chat")
            done()
        })
    }

    // settings: Settings' first open (settings_open: made then, to its
    // first frame), then its Devices page (devices_open), then that page's
    // camera preview to its first frame (camera_preview; it needs a camera:
    // OST_CAMERA_DEVICE). Nothing is captured or saved (TASK-0492).
    function step_settings(done) {
        var findFrame = it => {
            if (!it) return null
            if (it.hasFrame !== undefined && it.source === "self") return it
            for (var c of it.children || []) { var r = findFrame(c); if (r) return r }
            return null
        }
        var start = Date.now()
        refs.kRail.pickNow("settings")
        timed(start, () => !!win.settingsView && win.settingsView.visible, 30000, (ms, ok) => {
            log("settings_open", ok ? ms : "timeout")
            later(1500, () => {
                var s2 = Date.now()
                win.settingsView.page = "devices"
                timed(s2, () => true, 5000, (ms2, ok2) => {
                    log("devices_open", ok2 ? ms2 : "timeout")
                    timed(s2, () => { var v = findFrame(win.settingsView); return !!v && v.hasFrame }, 15000, (ms3, ok3) => {
                        log("camera_preview", ok3 ? ms3 : "timeout")
                        win.settingsView.page = "general"
                        refs.kRail.pickNow("chat")
                        later(1000, done)
                    })
                })
            })
        })
    }

    // Popups' opens, first (made then, if made on first use) and second:
    // popup_open <ms> name <popup> open <1|2>, from the call that opens it
    // to the first frame presented after it (TASK-0492). Each is closed
    // again 1.5 s later. --perf-hover-ms=<ms> (default 0): the pointer
    // rests on the popup's button that long before the click, for the
    // popups a build makes on hover (a build without that ignores it).
    readonly property int hoverMs: Number(arg("--perf-hover-ms", "0"))
    // --perf-focus: the keyboard comes onto the button first (Tab, or a
    // screen reader's focus), not the pointer, for the same hoverMs.
    readonly property bool focusFirst: Qt.application.arguments.indexOf("--perf-focus") >= 0
    function step_popups(done) {
        var tb = refs.kTitleBar, cl = refs.kChatList, conv = refs.kConversation
        var chatId = chatBe.currentChatId
        var list = [
            ["profile_flyout", () => { tb.profileFlyoutForTest.visible = true }, () => tb.profileFlyoutForTest.opened, () => { tb.closeProfileForTest() }, () => focusFirst ? tb.focusProfileForTest() : tb.prepareProfileForTest()],
            ["status_menu", () => tb.openProfileForTest(), () => tb.profileFlyoutForTest.opened, () => { tb.closeProfileForTest() }],
            ["settings_more", () => tb.moreMenuForTest(true), () => tb.settingsFlyoutForTest.opened, () => { tb.moreMenuForTest(false) }, () => focusFirst ? tb.focusMoreForTest() : tb.prepareMoreForTest()],
            ["chat_more", () => conv.openChatMenuForTest(), () => true, () => conv.closeChatMenuForTest()],
            ["chat_row_more", () => cl.openRowMenuForTest(chatId), () => true, () => cl.closeRowMenuForTest()],
            ["new_items", () => cl.openNewItemsForTest(), () => cl.newItemsMenuForTest().opened, () => cl.newItemsMenuForTest().close()],
            ["list_menu", () => cl.openListMenuForTest(), () => cl.listMenuForTest().opened, () => cl.listMenuForTest().close()],
            ["emoji_picker", () => conv.funPickerForTest().open(), () => conv.funPickerForTest().opened, () => conv.funPickerForTest().close()],
            ["profile_card", () => win.needProfileCard().show(be.userMri), () => win.needProfileCard().opened, () => win.needProfileCard().close()],
            // The chat list's New section dialog and a chat's agent picker
            // (where the build has their hooks).
            ["section_dialog", () => cl.sectionDialogForTest().create("", ""), () => cl.sectionDialogForTest().opened, () => cl.sectionDialogForTest().close()],
            ["agent_store", () => refs.kAgentStore.show(chatId, false), () => refs.kAgentStore.opened, () => refs.kAgentStore.close()]
        ]
        var i = 0
        var one = () => {
            if (i >= list.length * 2) { step_eventCard(done); return }
            var [name, open, cond, close, hover] = list[i % list.length]
            var n = i < list.length ? 1 : 2
            i++
            // What the pointer resting on the popup's button does first
            // (where the build has it), hoverMs before the click.
            var click = () => {
                var start = Date.now()
                try { open() } catch (e) { log("popup_open", "error", "name", name, String(e)); later(500, one); return }
                timed(start, cond, 5000, (ms, ok) => {
                    log("popup_open", ok ? ms : "timeout", "name", name, "open", n)
                    later(1500, () => { try { close() } catch (e) {} later(1500, one) })
                })
            }
            if (hoverMs > 0 && hover) { try { hover() } catch (e) {} later(hoverMs, click) } else click()
        }
        one()
    }
    // Calendar's event card (the first event of the week), first and
    // second open.
    function step_eventCard(done) {
        refs.kRail.pickNow("calendar")
        waitFor(() => refs.kCalendar && refs.kCalendar.visible && (cal.calendarJson || "").length > 2, 30000, () => later(1500, () => {
            var evs = []
            try { evs = JSON.parse(cal.calendarJson) } catch (e) {}
            var ev = evs.find(e => e.subject)
            if (!ev) { log("popup_open none name event_card"); refs.kRail.pickNow("chat"); done(); return }
            var n = 0
            var one = () => {
                if (n >= 2) { refs.kRail.pickNow("chat"); done(); return }
                n++
                var click = () => {
                    var start = Date.now()
                    refs.kCalendar.cardForTest(ev.subject)
                    timed(start, () => refs.kCalendar.detailsForTest.visible, 5000, (ms, ok) => {
                        log("popup_open", ok ? ms : "timeout", "name", "event_card", "open", n)
                        // (Closed, then Calendar left and shown again.)
                        later(1500, () => { refs.kCalendar.detailsForTest.close(); refs.kRail.pickNow("chat"); later(1500, () => { refs.kRail.pickNow("calendar"); later(1500, one) }) })
                    })
                }
                if (hoverMs > 0 && refs.kCalendar.prepareCard) { refs.kCalendar.prepareCard(ev); later(hoverMs, click) } else click()
            }
            one()
        }))
    }

    // reader: Immersive Reader's first open on the open chat's newest
    // message, from launch to its web view made (reader_view, with a frame).
    // --perf-hover-ms: the message menu's Immersive Reader row highlighted
    // that long first (a build without the warm-up ignores it; TASK-0492).
    function step_reader(done) {
        var host = refs.kConversation.messageHostForTest ? refs.kConversation.messageHostForTest() : null
        var newest = () => {
            var msgs = []
            try { msgs = JSON.parse(chatBe.messagesJson || "[]") } catch (e) {}
            return msgs.filter(x => x && (x.content || x.html || x.text)).pop()
        }
        if (!host) { log("reader_view none"); done(); return }
        // (A chat with messages open first: --perf-chats' first, else the
        // chat list's first.)
        if (!newest()) {
            var want = (arg("--perf-chats", "").split("|")[0] || "").replace(/~/g, " ")
            var c = chats().find(x => x.name === want) || chats()[0]
            if (c) chatBe.selectChat(c.id, c.name)
        }
        var run = m => {
        var go = () => {
            var start = Date.now()
            host.openImmersiveReader(m)
            // (Its token comes over the network first: reader_block is from
            // the token's arrival, where the view is made, to the frame
            // that shows it, the app's own part.)
            var r0 = host.immersiveReaderObj
            var tokenAt = 0
            if (r0) r0.state_Changed.connect(() => { if (!tokenAt && r0.state_ === "loading") tokenAt = Date.now() })
            timed(start, () => { var r = host.immersiveReaderObj; return !!r && !!r.web }, 15000, (ms, ok) => {
                log("reader_view", ok ? ms : "timeout")
                if (ok && tokenAt) log("reader_block", Date.now() - tokenAt)
                later(1500, () => { try { host.immersiveReaderObj.close() } catch (e) {} later(1000, done) })
            })
        }
        if (hoverMs > 0 && host.warmWeb) { host.warmWeb(); later(hoverMs, go) } else go()
        }
        waitFor(() => !!newest(), 30000, () => later(1500, () => {
            var m = newest()
            if (!m) { log("reader_view none"); done(); return }
            run(m)
        }))
    }

    // sound: a notification banner's first sound, from the banner's
    // add() to its player playing (sound_play), and the device it plays
    // on against Settings ▸ Devices' speaker (sound_device); then the
    // ringtone's first start the same way (ring_play). Run it after the
    // start has settled (TASK-0492: Qt Multimedia's backend timing).
    function step_sound(done) {
        var b = refs.kBanners
        if (!b || !b.soundForTest) { log("sound_play none"); done(); return }
        // --perf-speaker=<device description>: chosen in Settings ▸ Devices
        // for the run, and the setting put back after.
        var sb = refs.kSettingsBackend
        var spk = arg("--perf-speaker", "").replace(/~/g, " ")
        var prev = sb.setting("speakerDevice")
        if (spk) sb.setSetting("speakerDevice", spk)
        var t = Date.now()
        b.add({ id: "perf-sound", kind: "message", title: "OST perf", text: "sound check", sound: "00_teams_basic_notification_r4_default", seconds: 3 })
        var p = () => b.soundForTest()
        waitFor(() => !!p() && p().playing, 10000, ok => {
            log("sound_play", ok ? Date.now() - t : "timeout")
            var dev = p() && p().audioOutput && p().audioOutput.device ? p().audioOutput.device.description : ""
            log("sound_device", JSON.stringify(dev), "chosen", JSON.stringify(refs.kSettingsBackend.setting("speakerDevice") || ""))
            later(3000, () => {
                b.dismiss("perf-sound")
                if (!refs.ringForTest) { log("ring_play none"); if (spk) sb.setSetting("speakerDevice", prev); done(); return }
                var t2 = Date.now()
                var r = refs.ringForTest(true)
                waitFor(() => !!r && r.playing, 10000, ok2 => {
                    log("ring_play", ok2 ? Date.now() - t2 : "timeout")
                    var rdev = r && r.audioOutput && r.audioOutput.device ? r.audioOutput.device.description : ""
                    log("ring_device", JSON.stringify(rdev))
                    later(1500, () => { refs.ringForTest(false); if (spk) sb.setSetting("speakerDevice", prev); done() })
                })
            })
        })
    }

    // renew: the silent renewal's block of the UI thread, from
    // backend.renewSignIn() to its return (its page, RenewWeb.qml, is made
    // in that call: renew_block), with Qt WebEngine's libraries opened off
    // the UI thread 3 s before (--perf-preload) or not (TASK-0492).
    function step_renew(done) {
        var pre = Qt.application.arguments.indexOf("--perf-preload") >= 0
        // --perf-renew-split: the web profile made first on its own
        // (renew_profile), then the renewal with it there (renew_view).
        var split = Qt.application.arguments.indexOf("--perf-renew-split") >= 0 && !!refs.webProfileForTest
        var go = () => {
            if (split) {
                var t0 = Date.now()
                refs.webProfileForTest()
                log("renew_profile", Date.now() - t0, "preloaded", pre ? 1 : 0)
            }
            var t = Date.now()
            be.renewSignIn()
            log(split ? "renew_view" : "renew_block", Date.now() - t, "preloaded", pre ? 1 : 0)
            later(10000, done)
        }
        if (pre && be.preloadWebEngine) { be.preloadWebEngine(); later(3000, go) } else go()
    }

    function driveItems() { return ((refs.kOneDrive || {}).driveData || {}).items || [] }
    // webapp: the first web app opened (Whiteboard, as View more apps
    // opens it): its view made, with a frame (webapp_view: Qt WebEngine
    // loaded and the view created), OST's host page loaded (webapp_host),
    // then the app loaded in it (webapp_load: its TeamsJS appLoaded or
    // success).
    function step_webapp(done) {
        var view = () => { var v = win.hostedAppView("whiteboard"); return v ? v.view : null }
        // --perf-webapp-via=link: as a Teams link to the app opens it
        // (openAppById), with nothing before it.
        var viaLink = arg("--perf-webapp-via", "") === "link"
        var click = () => {
            var start = Date.now()
            if (viaLink) win.openAppById("", "Whiteboard")
            else refs.kRail.openAppNow("whiteboard")
            timed(start, () => !!view(), 30000, (ms, ok) => {
                log("webapp_view", ok ? ms : "timeout")
                // OST's host page (a local page), then the app in its frame
                // telling TeamsJS it has loaded.
                timed(start, () => !!view() && view().loadProgress === 100, 60000, (ms2, ok2) => {
                    log("webapp_host", ok2 ? ms2 : "timeout")
                    var events = () => (win.hostedAppView("whiteboard") || {}).hostEvents || []
                    timed(start, () => events().some(e => e === "appLoaded" || e === "success"), 60000, (ms3, ok3) => {
                        log("webapp_load", ok3 ? ms3 : "timeout", "events", JSON.stringify(events()))
                        refs.kRail.pickNow("chat")
                        done()
                    })
                })
            })
        }
        // (--perf-hover-ms=<ms>: the pointer on the app's row that long
        // before the click.)
        var hoverMs = Number(arg("--perf-hover-ms", "0"))
        // (--perf-ctrl-ms=<ms>: Ctrl down that long before, as for Ctrl+1 …
        // 9 on a pinned web app; the press as the input watch reports it.)
        var ctrlMs = Number(arg("--perf-ctrl-ms", "0"))
        if (hoverMs > 0 && refs.kRail.appHovered) { refs.kRail.appHovered("whiteboard"); later(hoverMs, click) }
        else if (ctrlMs > 0 && be.ctrlPressed) { be.ctrlPressed(); later(ctrlMs, click) }
        else click()
    }

    function step_onedrive(done) {
        var start = Date.now()
        refs.kRail.pickNow("onedrive")
        // (OneDrive is made when first opened: its making is timed too.)
        const od = refs.kOneDrive
        od.open("myfiles")
        timed(start, () => !files.driveBusy && driveItems().length > 0, 30000, (ms, ok) => {
            log("onedrive_root", ok ? ms : "timeout", "items", driveItems().length)
            var f = driveItems().find(i => i.name === "OST perf 300")
            if (!f) { log("onedrive_folder300 nofolder"); refs.kRail.pickNow("chat"); done(); return }
            later(1500, () => {
                var s2 = Date.now()
                od.openFolder(f.name, f.drive_id, f.id)
                // Its first screen (OST lists 200 a page, Teams fewer).
                timed(s2, () => !files.driveBusy && driveItems().some(i => (i.name || "").startsWith("perf-")), 60000, (ms2, ok2) => {
                    log("onedrive_folder300", ok2 ? ms2 : "timeout", "items", driveItems().length)
                    refs.kRail.pickNow("chat")
                    done()
                })
            })
        })
    }

    // seedchats: ost-test1 has the --perf-seed-chats (2) group chats
    // "OST perf chat <n>" with --perf-seed-oids (object ids, comma-separated:
    // OST Test 2 and OST Test 3, test accounts only), each with a message,
    // for chats20's 20 chats with messages; the ones there already are kept.
    function step_seedchats(done) {
        const n = Number(arg("--perf-seed-chats", "2"))
        const oids = arg("--perf-seed-oids")
        if (!oids) { log("seedchats nooids"); done(); return }
        let k = 1, made = 0
        var one = () => {
            while (k <= n && chats().some(c => c.name === "OST perf chat " + k)) k++
            if (k > n) { log("seedchats_done", "made", made); done(); return }
            var topic = "OST perf chat " + k
            chatBe.createGroupChat(oids, topic, topic + ": one of the chats the RAM after 20 chats benchmark opens")
            k++
            waitFor(() => chats().some(c => c.name === topic), 60000, ok => {
                if (ok) made++
                else log("seedchats_failed", JSON.stringify(topic))
                later(1500, one)
            })
        }
        one()
    }

    function step_seed300(done) {
        refs.kRail.pickNow("onedrive")
        const od = refs.kOneDrive
        od.open("myfiles")
        waitFor(() => !files.driveBusy && driveItems().length > 0, 30000, () => {
            var make = () => {
                var f = driveItems().find(i => i.name === "OST perf 300")
                if (!f) { od.newFolderForTest("OST perf 300"); waitFor(() => driveItems().some(i => i.name === "OST perf 300"), 30000, make); return }
                od.openFolder(f.name, f.drive_id, f.id)
                waitFor(() => !files.driveBusy, 30000, () => {
                    // One at a time: each create (drive_busy until the
                    // folder's reload, or its error in the status text)
                    // finishes before the next, and failures are counted.
                    var n = 1, made = 0, failed = 0
                    var one = () => {
                        var have = driveItems().map(i => i.name)
                        while (n <= 300 && have.indexOf("perf-" + ("00" + n).slice(-3)) >= 0) n++
                        if (n > 300) {
                            log(failed ? "seed300_failed" : "seed300_done", "made", made, "failed", failed)
                            done()
                            return
                        }
                        var status = be.statusText
                        od.newFolderForTest("perf-" + ("00" + n).slice(-3))
                        n++
                        waitFor(() => files.driveBusy, 2000, () => waitFor(() => !files.driveBusy, 60000, ok => {
                            if (ok && be.statusText === status) made++
                            else failed++
                            later(200, one)
                        }))
                    }
                    one()
                })
            }
            make()
        })
    }

    function step_unseed300(done) {
        refs.kRail.pickNow("onedrive")
        const od = refs.kOneDrive
        od.open("myfiles")
        waitFor(() => !files.driveBusy && driveItems().length > 0, 30000, () => {
            log("unseed300_deleted", od.deleteForTest("OST perf 300"))
            later(5000, () => {
                od.open("recycle")
                waitFor(() => !files.driveBusy && !!(od.driveData || {}).deleted, 30000, () => {
                    var ids = ((od.driveData || {}).deleted || []).filter(d => d.name === "OST perf 300").map(d => d.id)
                    if (ids.length) od.purge(ids.join(","))
                    log("unseed300_purged", ids.length)
                    later(5000, () => { refs.kRail.pickNow("chat"); done() })
                })
            })
        })
    }

    // Schedule the benchmark's meeting (no invitees) unless this week's
    // calendar has it, and log its join link.
    function step_meeting(done) {
        const subject = arg("--perf-meeting-subject", "OST perf meeting")
        const find = () => {
            var evs = []
            try { evs = JSON.parse(cal.calendarJson || "[]") } catch (e) {}
            return evs.find(e => e.subject === subject && e.join_url) || null
        }
        const finish = ev => { log("meeting_url", ev ? ev.join_url : "none"); later(2000, () => { refs.kRail.pickNow("chat"); done() }) }
        refs.kRail.pickNow("calendar")
        waitFor(() => (cal.calendarJson || "").length > 2, 30000, () => {
            if (find()) { finish(find()); return }
            var start = new Date(Date.now() + 5 * 60000)
            be.createEvent(subject, start.toISOString(), new Date(start.getTime() + 3600000).toISOString(), "", true)
            // (The calendar reloads once it's scheduled.)
            waitFor(() => !!find(), 60000, () => finish(find()))
        })
    }

    // Delete the benchmark's meeting (subject --perf-meeting-subject, "OST
    // perf meeting") from this week's calendar, once no run needs it.
    function step_unmeeting(done) {
        const subject = arg("--perf-meeting-subject", "OST perf meeting")
        refs.kRail.pickNow("calendar")
        waitFor(() => (cal.calendarJson || "").length > 2, 30000, () => {
            var evs = []
            try { evs = JSON.parse(cal.calendarJson) } catch (e) {}
            var mine = evs.filter(e => e.subject === subject)
            for (var e of mine) be.deleteEvent(e.id)
            log("unmeeting_deleted", mine.length)
            later(5000, () => { refs.kRail.pickNow("chat"); done() })
        })
    }

    function endCall(done) {
        if (callBe.callState !== "" && callBe.callState !== "ended") callBe.hangUp()
        waitFor(() => callBe.callState === "" || callBe.callState === "ended", 30000, () => later(3000, () => {
            // The test call's report stays up until it's closed, and the
            // call isn't over until then (a join would be refused): close
            // it as its Close button does.
            if (callBe.callState === "ended" && callBe.callTest) { callBe.callTest = false; callBe.callState = "" }
            done()
        }))
    }

    function step_join(done) {
        const url = arg("--perf-meeting")
        if (!url) { log("join_meeting nourl"); done(); return }
        win.needPreJoin().openFor(url, "OST perf meeting", "", "")
        // On the pre-join screen as a user would be (it preheats there).
        later(8000, () => {
            win.needPreJoin().cameraOn = false
            var start = Date.now()
            win.needPreJoin().joinNow()
            timed(start, () => callBe.callState === "connected", 60000, (ms, ok) => {
                log("join_meeting", ok ? ms : "timeout", "state", callBe.callState)
                later(5000, () => endCall(done))
            })
        })
    }

    function step_call(done) {
        var start = Date.now()
        callBe.makeTestCall()
        timed(start, () => callBe.callState === "connected", 60000, (ms, ok) => {
            log("call_connect", ok ? ms : "timeout")
            // (The call window is made on first use, TASK-0505: it shows.)
            log("call_window", refs.kCallWindow ? (refs.kCallWindow.visible ? "shown" : "hidden") : "none")
            if (!ok) { endCall(done); return }
            later(2000, () => {
                log("call_cpu_start")
                // (3 s for the runner to read the end counters before
                // hanging up changes them.)
                later(15000, () => { log("call_cpu_end"); later(3000, () => endCall(done)) })
            })
        })
    }

    function step_chats20(done) {
        const open = chatBe.currentChatId
        // --perf-chats20=<id>|<id>|…: the chats Teams' side opens too
        // (targets.json chats20); else the first 20 in the list.
        const ids = arg("--perf-chats20").split("|").filter(s => s.length > 0)
        const list = ids.length > 0
            ? ids.map(id => chats().find(c => c.id === id) || { id: id, name: "" })
            : chats().filter(c => c.id !== open && !c.id.startsWith("48:")).slice(0, 20)
        // RAM is sampled (chats20_done) only after 20 chats all showed their
        // messages; otherwise chats20_incomplete, and no sample.
        let i = 0, opened = 0
        var one = () => {
            if (i >= list.length) {
                if (opened === 20) log("chats20_done", opened)
                else log("chats20_incomplete", "opened", opened, "of", list.length)
                later(5000, done)
                return
            }
            var c = list[i++]
            openTimed(c.id, c.name, (ms, ok) => { if (ok) opened++; later(1500, one) })
        }
        one()
    }

    // The GIFs and stickers in the first --perf-chats chat (the message
    // list walked top to bottom), each played until it shows its first
    // frame again or for 30 s: what that kept in memory (the allocator's
    // memory in use after, less before, while it is still on screen),
    // against what all its frames decoded take, and whether it looped
    // (TASK-0575).
    function step_gifs(done) {
        const c = pickChats()[0]
        if (!c) { log("gifs none"); done(); return }
        openTimed(c.id, c.name, (openMs, opened) => {
            if (!opened) { log("gifs timeout"); done(); return }
            later(1500, () => {
                var list = flickables(refs.kConversation, []).filter(l => l.positionViewAtEnd !== undefined)
                    .sort((a, b) => b.count - a.count)[0]
                if (!list) { log("gifs nolist"); done(); return }
                var seen = new Set()
                var n = 0, looped = 0, kept = 0, decoded = 0
                // The fun pictures' AnimatedImages built under an item.
                var anims = (item, out) => {
                    for (var ch of item.children) {
                        if (ch.frameCount !== undefined && ch.currentFrame !== undefined && ch.paused !== undefined
                                && ch.parent && ch.parent.fun === true && ch.visible)
                            out.push(ch)
                        anims(ch, out)
                    }
                    return out
                }
                var playOne = (img, cb) => {
                    seen.add(img)
                    gc()
                    var before = be.heapInUseMb()
                    var start = Date.now()
                    var last = img.currentFrame, wrapped = false, frames = 0
                    img.parent.playing = true
                    waitFor(() => {
                        var f = img.currentFrame
                        if (f !== last) { frames++; if (f < last) wrapped = true; last = f }
                        return wrapped
                    }, 30000, () => {
                        var after = be.heapInUseMb()
                        var s = img.sourceSize
                        var all = img.frameCount * s.width * s.height * 4 / 1048576
                        img.parent.playing = false
                        n++; if (wrapped) looped++
                        kept += after - before; decoded += all
                        log("gif_each", "frames", img.frameCount, "shown", frames, "size", s.width + "x" + s.height,
                            "decoded_mb", all.toFixed(1), "kept_mb", (after - before).toFixed(1), "looped", wrapped ? 1 : 0)
                        cb()
                    })
                }
                // Each stop: wait for its pictures to load, play the new ones.
                var stop = () => {
                    waitFor(() => anims(list.contentItem, []).every(a => a.status !== AnimatedImage.Loading && a.status !== AnimatedImage.Null), 15000, () => {
                        var todo = anims(list.contentItem, []).filter(a => !seen.has(a) && a.status === AnimatedImage.Ready)
                        var each = () => {
                            if (todo.length) { playOne(todo.shift(), each); return }
                            var bottom = list.originY + list.contentHeight - list.height
                            if (list.contentY >= bottom - 1) {
                                log("gif_kept_mb", kept.toFixed(1), "gifs", n, "decoded_mb", decoded.toFixed(1), "looped", looped)
                                done()
                                return
                            }
                            list.contentY = Math.min(bottom, list.contentY + list.height / 2)
                            later(500, stop)
                        }
                        each()
                    })
                }
                // Every message loaded (as convscroll), then from the top.
                var start = Date.now()
                var top = () => { list.contentY = list.originY; later(1500, stop) }
                var loadAll = () => {
                    if (!chatBe.messagesHasOlder && !chatBe.messagesLoadingOlder) { later(1500, top); return }
                    if (Date.now() - start > 120000) { log("gifs older_timeout"); top(); return }
                    if (!chatBe.messagesLoadingOlder) list.positionViewAtEnd()
                    later(100, loadAll)
                }
                loadAll()
            })
        })
    }

    function step_idle(done) {
        // The account's own activity while it idles: a banner (a message, a
        // call), the call state moving, or a call on another of its devices
        // (ost_bench also counts the backend's chat push lines). The account
        // lock keeps other runs from signing in as it, not other accounts
        // from messaging or calling it; a run with any of these is not a
        // clean idle, and ost_bench marks its results invalid (TASK-0492.01).
        // idle_activity <what> [detail]
        const onBanner = () => log("idle_activity", "banner")
        const onCall = () => { if (callBe.callState) log("idle_activity", "call", callBe.callState) }
        const onOther = () => { if (callBe.otherDeviceCallJson) log("idle_activity", "other_device_call") }
        be.bannerRequested.connect(onBanner)
        callBe.callStateChanged.connect(onCall)
        callBe.otherDeviceCallJsonChanged.connect(onOther)
        log("idle_start")
        later(Number(arg("--perf-idle-secs", "600")) * 1000, () => {
            log("idle_sample")
            // (3 s for the runner to read the end counters before the app
            // and its helpers quit.)
            later(60000, () => {
                log("idle_end")
                be.bannerRequested.disconnect(onBanner)
                callBe.callStateChanged.disconnect(onCall)
                callBe.otherDeviceCallJsonChanged.disconnect(onOther)
                later(3000, done)
            })
        })
    }

    // ---- Start: the chat list, then interactive, then the steps ----
    Component.onCompleted: log("qml_ready", since())
    property bool started: false
    Timer {
        interval: 20; repeat: true
        running: !!perf.win && !perf.started && !perf.has("--perf-startup")
        onTriggered: {
            const w = perf.win
            // (Its rows on screen: the list kept from the last run counts, as
            // Teams' cached list does, before the sign-in's check is back.)
            if (perf.refs.kChatList.chats.length === 0 || !perf.refs.kChatList.visible) return
            perf.started = true
            perf.afterFrame(presented => {
                perf.log("chatlist", presented ? perf.since() : "noframe", "chats", perf.refs.kChatList.chats.length)
                // (Which of the views made on first use exist by now: none.)
                if (w.lazyViewsMade) perf.log("lazy_made", JSON.stringify(w.lazyViewsMade()))
                var open = perf.refs.kChatBackend.currentChatId
                perf.timed(perf.t0, () => !open || perf.refs.kChatBackend.currentChatId !== open || (perf.refs.kChatBackend.messagesJson || "[]").length > 2, 60000, (ms, ok) => {
                    perf.log("interactive", ok ? perf.since() : "timeout", "open_at_start", open ? 1 : 0)
                    // (The steps pick their chats from the service's list, not
                    // the one kept from the last run: once signed in.)
                    perf.waitFor(() => perf.refs.kBackend.signedIn, 120000, () => {
                        perf.steps = perf.arg("--perf-suite", "chats,channel").split(",").filter(s => s.length > 0)
                        perf.next()
                    })
                })
            })
        }
    }
    // --perf-startup (the CI guard): quit once the first frame is in, or
    // at --perf-startup-deadline ms after t0 (default 180000, past the
    // guard's limits) with "first_frame timeout", which fails the guard.
    Timer {
        interval: 50; repeat: true
        running: !!perf.win && perf.has("--perf-startup")
        onTriggered: {
            if (perf.firstFrame < 0 && perf.since() <= Number(perf.arg("--perf-startup-deadline", "180000"))) return
            if (perf.firstFrame < 0) perf.log("first_frame timeout")
            perf.log("done")
            Qt.quit()
        }
    }

    function finish() {
        log("done")
        if (!has("--perf-stay")) Qt.quit()
    }
}
