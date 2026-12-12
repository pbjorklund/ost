import QtQuick
import QtWebEngine
import "ka_tools_url.mjs" as KaTools

// OneDrive's Copilot page (OdspCopilotPane.qml loads it by its address the
// first time the pane opens, so Qt WebEngine is loaded only once a web page
// is first shown; TASK-0492).
WebEngineView {
    id: web
    /// The pane (OdspCopilotPane.qml), OST's shared web profile (Main's
    /// webAppsProfile), the app host backend and the backend.
    required property var pane
    required property var webProfile
    required property var appHost
    required property var backend
    /// Run `code` in the page's isolated world (the pane's scripts).
    function runInApp(code) { web.runJavaScript(code, WebEngineScript.ApplicationWorld) }
    backgroundColor: "transparent"
    Component.onCompleted: profile = web.webProfile.shared()
    onLoadingChanged: r => {
        if (r.status === WebEngineView.LoadSucceededStatus && web.pane.state_ === "loading" && !web.pane.framed) {
            web.pane.framed = true
            // Signed in to your OneDrive's host first, as Teams' frames
            // are (its SPOIDCRL cookie), so chat.aspx comes with your
            // page context; then the page.
            web.appHost.appHostRequest("", "", "", "", "odspToken", web.pane.tag + ":spsignin", JSON.stringify({ type: "SharePoint", resource: "https://" + web.pane.mySite }))
        } else if (r.status === WebEngineView.LoadFailedStatus && web.pane.state_ === "loading") web.pane.state_ = "failed"
    }
    onJavaScriptConsoleMessage: (level, message, line, sourceId) => {
        if (message.indexOf(web.pane.nonce) !== 0) return
        let m = {}
        try { m = JSON.parse(message.slice(web.pane.nonce.length)) } catch (e) { return }
        if (m.event === "signedIn") {
            console.info("ODSPCHAT OneDrive sign-in " + (m.ok ? "ok" : "failed"))
            web.runJavaScript(web.pane.hostScript(), WebEngineScript.ApplicationWorld)
        } else if (m.event === "kaContext") {
            // The agent is hosted when the page context turns it on
            // and names Microsoft's CDN for its tools (ka_tools_url.mjs).
            const urls = (Array.isArray(m.urls) ? m.urls : []).filter(u => typeof u === "string" && KaTools.isKaToolsUrl(u))
            web.pane.ka = web.pane.kaBase && m.on && urls.length > 0
                ? { state: Object.assign({}, web.pane.kaBase.state, { kaToolsUrls: urls, kaToolsDevMode: !!m.dev }), tools: web.pane.kaBase.tools } : null
            console.info("ODSPCHAT knowledge agent " + (web.pane.ka ? "on" : "off") + " (page " + !!m.on + ", tools " + urls.length + ")")
        } else if (m.event === "ready") {
            console.info("ODSPCHAT messenger up")
            web.pane.state_ = "ready"
            // First the page's options, as Teams' OneDrive sends them
            // (chatConfig.isKnowledgeAgent when it hosts the agent).
            const url = web.pane.chatUrl()
            const opts = JSON.parse(decodeURIComponent(url.slice(url.indexOf("chatodsp=") + 9)))
            const options = Object.assign({}, web.pane.configure, opts)
            if (web.pane.ka) options.chatConfig = Object.assign({}, options.chatConfig || {}, { isKnowledgeAgent: true })
            web.pane.send({ command: "configure", options: options })
            web.pane.restartReadyWait()
        } else if (m.event === "paneReady") {
            web.pane.sendPrompt()
        } else if (m.event === "command") {
            if (web.pane.commandsSeen.indexOf(m.command) < 0) { web.pane.commandsSeen = web.pane.commandsSeen.concat([m.command]); console.info("ODSPCHAT command " + m.command + (m.kind ? " " + m.kind : "")) }
            if (m.command === "fetchAuthToken")
                web.appHost.appHostRequest("", "", "", "", "odspToken", web.pane.tag + ":" + m.id, JSON.stringify({ type: m.kind, resource: m.resource }))
            else if (m.command === "preProcessQuery" || m.command === "hydrateAadRefreshToken") return
            else if (/close|dismiss/i.test(m.command)) { web.pane.reply(m.id, { result: "success" }); web.pane.close() }
            else web.pane.reply(m.id, { result: "error", isExpected: true, error: { code: "unsupportedCommand", message: m.command } })
        } else if (m.event === "notification") {
            if (web.pane.commandsSeen.indexOf("~" + m.name) < 0) { web.pane.commandsSeen = web.pane.commandsSeen.concat(["~" + m.name]); console.info("ODSPCHAT notification " + m.name) }
            // The chat is up: the file and the prompt (Teams waits
            // for this too).
            if (m.name === "chat-loaded") { web.pane.sendStart(); web.pane.sendPrompt() }
            // The knowledge agent, as Teams' OneDrive hosts it: its
            // state once the pane opened, its tools when asked, and
            // Copilot's execute_plan calls.
            else if (m.name === "open-successful") web.pane.kaSendState()
            else if (m.name === "request-tool-registration") web.pane.kaRegister(m.data || {})
            else if (m.name === "request-tool-invocation") web.pane.kaInvoke(m.data || {})
            else if (/close|dismiss/i.test(m.name)) web.pane.close()
        }
    }
    // Only the host page loads in the view (on your OneDrive's own
    // host, review H-08.c); the chat's links open in the browser, as
    // Teams opens them. Its frames (the chat page on your OneDrive,
    // sign-in, the knowledge agent's tools on Microsoft's CDN) load
    // https pages, blank or srcdoc documents and blob: addresses
    // only (Q25, TASK-0572): no javascript:, data:, file: or other
    // schemes.
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (!req.isMainFrame) {
            if (!/^(https:\/\/|blob:https:\/\/|about:(blank|srcdoc)([?#]|$))/i.test(u)) {
                console.warn("ODSPCHAT frame navigation refused (" + u.split(":")[0].slice(0, 16) + ")")
                req.reject()
            }
            return
        }
        if (/^(about:|data:)/.test(u) || (web.pane.mySite && u.toLowerCase() === web.pane.hostPageUrl().toLowerCase())) return
        req.reject()
    }
    onNewWindowRequested: req => web.backend.openExternal(String(req.requestedUrl))
}
