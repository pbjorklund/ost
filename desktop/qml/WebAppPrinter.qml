import QtQuick
import QtWebEngine

// A web app's printing view (WebApp.qml loads it by its address at the
// app's first print, so Qt WebEngine is loaded only once a web page is
// first shown; TASK-0492).
WebEngineView {
    id: printer
    /// The app (WebApp.qml) and its page's view (for the PDF's name).
    required property var app
    required property var web
    // The printer's own profile: off the record (no storage name), so
    // nothing it loads carries the apps' sign-in or keeps anything. Made
    // at the view's first print only.
    Component { id: printProfileMaker; WebEngineProfilePrototype {} }
    property bool pending: false
    property var ownProfile: null
    function useOwnProfile() {
        if (ownProfile) return
        ownProfile = printProfileMaker.createObject(printer)
        profile = ownProfile.instance()
    }
    // The one load printHtml started may begin; nothing after it.
    property bool expectLoad: false
    visible: false
    settings.javascriptEnabled: false
    settings.javascriptCanOpenWindows: false
    settings.localContentCanAccessRemoteUrls: false
    settings.localContentCanAccessFileUrls: false
    width: 816; height: 1056
    onLoadingChanged: req => {
        if (req.status === WebEngineView.LoadSucceededStatus || req.status === WebEngineView.LoadFailedStatus) expectLoad = false
        if (pending && req.status === WebEngineView.LoadSucceededStatus) { pending = false; printToPdf(printer.web.printTo()) }
        else if (pending && req.status === WebEngineView.LoadFailedStatus) pending = false
    }
    // The snapshot itself only: no refresh to another page, no frames
    // loading other sites.
    onNavigationRequested: req => {
        if (req.isMainFrame && expectLoad) { expectLoad = false; return }
        if (!req.isMainFrame && /^about:(blank|srcdoc)$/.test(req.url.toString())) return
        req.reject()
    }
    onNewWindowRequested: req => {}
    onPermissionRequested: p => p.deny()
    onPdfPrintingFinished: (filePath, success) => printer.app.printed(filePath, success)
}
