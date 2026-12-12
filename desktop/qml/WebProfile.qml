import QtQuick
import QtWebEngine

// The one web profile every embedded page shares (apps, channel Pages):
// signed in once, stored on disk. Qt allows one profile per storage name,
// so the views all take this one. Each OST profile (account) has its own
// storage, and signing out clears it. Main.qml's webAppsProfile makes this
// by its address the first time a view takes the profile (shared()), so Qt
// WebEngine and its zygote processes start only then (TASK-0492).
QtObject {
    id: wp
    required property var backend
    required property var appHost
    property WebEngineProfilePrototype prototype: WebEngineProfilePrototype {
        storageName: wp.backend.webStorageName()
        // As a browser keeps them: persistent cookies on disk
        // (Microsoft's "Stay signed in" session, which the silent
        // renewal uses), session cookies only for this run.
        persistentCookiesPolicy: WebEngineProfile.AllowPersistentCookies
        httpCacheType: WebEngineProfile.DiskHttpCache
        // Every permission request reaches OST's own check (the app,
        // its pages, its App permissions), so turning a permission off
        // takes effect: Qt would otherwise remember a site's location
        // and notification grants on disk and stop asking.
        persistentPermissionsPolicy: WebEngineProfile.PersistentPermissionsPolicy.AskEveryTime
    }
    // Every page and frame: no camera device is touched until the page
    // holds the camera or microphone (src/media_gate.js). Added when the
    // first view takes the profile, before any of them has a document.
    property bool gated: false
    function shared() {
        const p = prototype.instance()
        if (gated) return p
        gated = true
        const gate = WebEngine.script()
        gate.name = "ost-media-gate"
        gate.sourceCode = (Qt.application.arguments.indexOf("--media-gate-log") >= 0 ? "const __OST_MEDIA_LOG = true;\n" : "") + wp.appHost.mediaGateScript()
        gate.injectionPoint = WebEngineScript.DocumentCreation
        gate.worldId = WebEngineScript.MainWorld
        gate.runsOnSubFrames = true
        // (Qt WebEngine doesn't describe the scripts' collection to qmllint.)
        // qmllint disable unresolved-type
        p.userScripts.insert(gate)
        // qmllint enable unresolved-type
        return p
    }
}
