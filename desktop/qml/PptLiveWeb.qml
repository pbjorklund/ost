import QtQuick
import QtWebEngine

// PowerPoint Live's slide show view (PptLiveStage.qml loads it by its
// address, so Qt WebEngine is loaded only once a web page is first shown;
// TASK-0492).
WebEngineView {
    id: web
    /// The stage (PptLiveStage.qml), its web channel, OST's shared web
    /// profile (Main's webAppsProfile) and the call backend.
    required property var stage
    required property var channel
    required property var webProfile
    required property var call
    // The page's user scripts (Qt WebEngine doesn't describe their
    // collection's type to qmllint).
    // qmllint disable unresolved-type
    readonly property var scripts: web.userScripts
    // qmllint enable unresolved-type
    backgroundColor: "transparent"
    settings.localContentCanAccessRemoteUrls: false
    // Cameo: the slide show plays the camera's stream in a video element of its own
    // (not muted, no click first), as Teams' WebView2 lets it; Chromium's default
    // gesture rule fails that play() (ErrorVideoPlaybackFailed).
    settings.playbackRequiresUserGesture: false
    webChannel: web.channel
    webChannelWorld: WebEngineScript.ApplicationWorld
    property bool hostLoading: false
    onLoadingChanged: req => {
        if (hostLoading && req.status === WebEngineView.LoadSucceededStatus) {
            hostLoading = false
            web.runJavaScript(web.stage.channelJs + "\n" + web.call.pptHostScript(), WebEngineScript.ApplicationWorld)
        }
    }
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (hostLoading && req.isMainFrame) return
        if (!req.isMainFrame && /^(about:|blob:|data:)/.test(u)) return
        if (u.indexOf("https://") !== 0 && u !== "about:blank") req.reject()
    }
    onPermissionRequested: p => p.deny()
    Component.onCompleted: {
        web.profile = web.webProfile.shared()
        // Cameo's camera in PowerPoint's frame (the host-provided stream).
        const cs = WebEngine.script()
        cs.name = "ost-cameo-stream"
        cs.sourceCode = web.call.pptCameoStreamScript()
        cs.injectionPoint = WebEngineScript.DocumentCreation
        cs.worldId = WebEngineScript.MainWorld
        cs.runsOnSubFrames = true
        scripts.insert(cs)
    }
}
