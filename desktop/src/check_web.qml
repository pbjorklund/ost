// ost-desktop --check-web (TASK-0794): a local page in Qt WebEngine and a
// script run in it, then exit 0; anything else exits 1. The packaging checks
// run it on every package (build-appimage.sh, test-installed-app.sh, the
// Flatpak's test): a package without Qt WebEngine's helper process, its
// resources or its locales aborts here, as OST would at its first web page.
import QtQuick
import QtQuick.Window
import QtWebEngine

Window {
    id: win
    width: 400
    height: 300
    visible: true
    property bool finished: false

    function done(code, text) {
        if (finished) return
        finished = true
        console.warn("check-web: " + text)
        Qt.exit(code)
    }

    WebEngineView {
        anchors.fill: parent
        url: "data:text/html;charset=utf-8,<title>ost-check-web</title><p>OST</p>"
        onLoadingChanged: req => {
            if (req.status === WebEngineView.LoadSucceededStatus) {
                // (The title back from the renderer: Qt WebEngine's helper
                // process ran the page and its script.)
                runJavaScript("document.title + '|' + navigator.userAgent", r => {
                    const parts = String(r).split("|")
                    if (parts[0] === "ost-check-web") win.done(0, "ok, " + parts[1])
                    else win.done(1, "the page's script returned " + r)
                })
            } else if (req.status === WebEngineView.LoadFailedStatus) {
                win.done(1, "the page didn't load: " + req.errorString)
            }
        }
        onRenderProcessTerminated: (status, code) => win.done(1, "the page's process ended (status " + status + ", code " + code + ")")
    }

    Timer {
        interval: 60000
        running: true
        onTriggered: win.done(1, "no page after 60 s")
    }
}
