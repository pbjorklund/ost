import QtQuick
import QtWebEngine
import "pinned_nav.mjs" as PinnedNav

// The Custom Filters video app's view (VideoFilterHost.qml loads it by its
// address when a filter is first used, so Qt WebEngine is loaded only once
// a web page is first shown; TASK-0492).
WebEngineView {
    id: web
    /// The filter host (VideoFilterHost.qml), the app host and call
    /// backends.
    required property var host
    required property var appHost
    required property var call
    // The page's user scripts (Qt WebEngine doesn't describe their
    // collection's type to qmllint).
    // qmllint disable unresolved-type
    readonly property var scripts: web.userScripts
    // qmllint enable unresolved-type
    settings.webGLEnabled: true
    settings.localContentCanAccessRemoteUrls: false
    // The TeamsJS host and frame socket, for documents of the app's origin
    // only.
    function setHostScript() {
        if (web.host.hostOrigin === web.host.appOrigin) return
        for (const old of scripts.find("ost-teamsjs-host")) scripts.remove(old)
        web.host.hostOrigin = web.host.appOrigin
        const script = WebEngine.script()
        script.name = "ost-teamsjs-host"
        // The socket's address (with its secret) stays in the shim's
        // closure, never in a global of the page's (Q25, TASK-0572); OST's
        // server takes only this origin's page, one connection at a time.
        script.sourceCode = "if (location.origin === " + JSON.stringify(web.host.appOrigin) + ") {\n" + web.host.shim
            + "(" + JSON.stringify(web.call.videoFilterSocket(web.host.appOrigin)) + ")\n}"
        script.injectionPoint = WebEngineScript.DocumentCreation
        script.worldId = WebEngineScript.MainWorld
        script.runsOnSubFrames = false
        scripts.insert(script)
    }
    function addHost() {
        setHostScript()
        // Its frames come from OST: it never needs a camera device
        // (src/media_gate.js; this view isn't in OST's web profile).
        const gate = WebEngine.script()
        gate.name = "ost-media-gate"
        gate.sourceCode = web.appHost.mediaGateScript()
        gate.injectionPoint = WebEngineScript.DocumentCreation
        gate.worldId = WebEngineScript.MainWorld
        gate.runsOnSubFrames = true
        scripts.insert(gate)
        web.url = web.host.running && web.host.appOrigin ? web.host.appUrl : "about:blank"
    }
    // The app's own pages only; nothing it asks for is granted (its
    // frames come from OST, not a camera).
    onNavigationRequested: req => {
        if (PinnedNav.navigation(req.url.toString(), req.isMainFrame, web.host.appOrigin) === "reject") {
            if (req.isMainFrame) console.warn("filter app: refused a page off", web.host.appOrigin)
            req.reject()
        }
    }
    onPermissionRequested: p => p.deny()
    onJavaScriptConsoleMessage: (level, message, line, source) => {
        if (message.startsWith("OSTVFX") || level === WebEngineView.ErrorMessageLevel) console.warn("filter app:", message)
    }
    // Only the app's page is polled (not about:blank once it's off).
    onLoadingChanged: req => { if (req.status === WebEngineView.LoadSucceededStatus && web.host.running) web.host.pageLoaded() }
}
