import QtQuick
import QtWebEngine
import "pinned_nav.mjs" as PinnedNav

// A recording's player page (a recap's, an event's highlights), kept on its
// own site: a link off it opens in the browser (pinned_nav.mjs). Loaded by
// its address where it shows, so Qt WebEngine is loaded only once a web
// page is first shown (TASK-0492).
WebEngineView {
    id: view
    /// The player's address, OST's shared web profile (Main's
    /// webAppsProfile) and the backend.
    required property string player
    required property var webProfile
    required property var backend
    url: player
    settings.javascriptCanOpenWindows: false
    settings.localContentCanAccessRemoteUrls: false
    onNewWindowRequested: req => { const u = req.requestedUrl.toString(); if (u.indexOf("https://") === 0) view.backend.openExternal(u) }
    onNavigationRequested: req => {
        const u = req.url.toString()
        if (PinnedNav.navigation(u, req.isMainFrame, PinnedNav.originOf(view.player || "")) !== "reject") return
        req.reject()
        if (req.isMainFrame && req.navigationType === WebEngineNavigationRequest.LinkClickedNavigation && u.indexOf("https://") === 0) view.backend.openExternal(u)
    }
    Component.onCompleted: profile = view.webProfile.shared()
}
