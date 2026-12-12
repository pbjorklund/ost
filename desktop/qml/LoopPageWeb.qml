import QtQuick
import QtWebEngine

// A Loop component's view (LoopPage.qml loads it by its address, so Qt
// WebEngine is loaded only once a web page is first shown; TASK-0492).
WebEngineView {
    id: web
    /// The page (LoopPage.qml), its web channel, OST's shared web profile
    /// (Main's webAppsProfile), the app host backend and the web.backend.
    required property var page
    required property var channel
    required property var webProfile
    required property var appHost
    required property var backend
    Component.onCompleted: web.profile = web.webProfile.shared()
    settings.javascriptCanOpenWindows: true
    // No view-wide clipboard settings (with both on, Qt grants every
    // frame the clipboard without asking): Loop's own pages get it
    // through onPermissionRequested below.
    settings.localContentCanAccessRemoteUrls: false
    settings.localContentCanAccessFileUrls: false
    webChannel: web.channel
    webChannelWorld: WebEngineScript.ApplicationWorld
    onLoadingChanged: req => {
        if (!web.page.hostLoading || req.status !== WebEngineView.LoadSucceededStatus) return
        web.page.hostLoading = false
        web.runJavaScript(web.page.channelJs + "\n" + web.appHost.loopBridgeScript(), WebEngineScript.ApplicationWorld)
        web.runJavaScript(web.appHost.loopHostScript(), WebEngineScript.MainWorld)
    }
    // The host page itself, then only the page's own frames (srcdoc,
    // https); links open in the browser.
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (req.isMainFrame) {
            if (web.page.hostLoading || u === "about:blank") return
            req.reject()
            if (u.indexOf("https://") === 0) web.backend.openExternal(u)
            return
        }
        if (!/^(https:|about:|blob:|data:)/.test(u)) req.reject()
    }
    onNewWindowRequested: req => {
        const u = req.requestedUrl.toString()
        if (u.indexOf("https://") === 0) web.backend.openExternal(u)
    }
    // The clipboard for Loop's own sites and the host page only
    // (token_hosts.rs's loop_clipboard_allowed).
    onPermissionRequested: p => {
        const ok = p.permissionType === WebEnginePermission.PermissionType.ClipboardReadWrite && web.backend.loopClipboardAllowed(p.origin.toString())
        console.info("LOOPHOST", web.page.kind, "permission", p.permissionType, p.origin.toString().slice(0, 80), ok ? "granted" : "denied")
        if (ok) p.grant()
        else p.deny()
    }
}
