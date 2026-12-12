import QtQuick
import QtWebEngine

// Immersive Reader's web view (ImmersiveReader.qml loads it by its address
// when the reader first opens, so Qt WebEngine is loaded only once a web
// page is first shown; TASK-0492).
WebEngineView {
    id: web
    /// The reader (ImmersiveReader.qml), OST's shared web profile (Main's
    /// webAppsProfile) and the backend.
    required property var reader
    required property var webProfile
    required property var backend
    Component.onCompleted: profile = web.webProfile.shared()
    onLoadingChanged: r => {
        if (r.status !== WebEngineView.LoadSucceededStatus || !web.reader.pendingToken) return
        const t = web.reader.pendingToken
        web.reader.pendingToken = ""
        web.runJavaScript(web.reader.launchScript(t, web.reader.chunks), WebEngineScript.ApplicationWorld)
    }
    // Only the host page loads in the view itself; its frames (the
    // reader's) may load https pages only (and empty about: documents).
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (!req.isMainFrame) { if (!/^https:\/\//.test(u) && !/^about:(blank|srcdoc)$/.test(u)) req.reject(); return }
        if (web.reader.pendingToken || /^(about:|data:)/.test(u)) return
        req.reject()
        if (/^https:\/\//.test(req.url.toString())) web.backend.openExternal(String(req.url))
    }
    onTitleChanged: {
        if (title === "ost-ir-exit") web.reader.close()
        else if (title === "ost-ir-launched") web.reader.state_ = "launched"
        else if (title === "ost-ir-failed") web.reader.state_ = "failed"
    }
    // The reader's own links open in the browser, as elsewhere.
    onNewWindowRequested: req => web.backend.openExternal(String(req.requestedUrl))
}
