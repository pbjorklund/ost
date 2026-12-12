import QtQuick
import QtQuick.Window

// Quick views ▸ Discover ▸ Open in new window (Teams desktop 26304,
// measured on testpc2 2026-12-11): the Discover feed in a window of its
// own, 1184 x 610 inside. Teams' child-window title row ("Microsoft
// Teams") is over the feed; the feed has no header, and its cards are
// centred, at most 910 wide (137 in at 1184), from the row down. What it
// opens (a channel, a picture, Tell us why) goes to the main window.
Window {
    id: win
    property bool pinned: false
    /// Your name (the feed's Reply in thread).
    property string myName: ""
    signal openChannel(string channelId, string name)
    signal tellUsWhy()
    signal openImage(var images, int index, var message)
    title: qsTr("Microsoft Teams")
    width: 1184; height: 610
    color: feed.color
    flags: Qt.Window | (pinned ? Qt.WindowStaysOnTopHint : 0)
    readonly property var feedForTest: feed
    /// Closed: gone at once, or, with preference changes (Don't show …,
    /// Undo) still going out one by one, hidden until they're done (at most
    /// 20 s), so none is lost or sent out of order.
    signal gone()
    function finish() {
        if (feed.pendingPrefs.length === 0) { win.gone(); return }
        drainTimer.start()
    }
    Timer {
        id: drainTimer
        interval: 250; repeat: true
        property int ticks: 0
        onTriggered: if (feed.pendingPrefs.length === 0 || ++ticks > 80) { stop(); win.gone() }
    }
    // (The feed loads as it shows: here, when the window does.)
    onVisibleChanged: if (visible) feed.load(false)

    ChildWindowTitleBar {
        id: titleRow
        title: win.title
        pinned: win.pinned
        onTogglePin: win.pinned = !win.pinned
    }
    DiscoverView {
        id: feed
        anchors { top: titleRow.bottom; left: parent.left; right: parent.right; bottom: parent.bottom }
        inWindow: true
        myName: win.myName
        onOpenChannel: (id, name) => win.openChannel(id, name)
        onTellUsWhy: win.tellUsWhy()
        onOpenImage: (l, i, m) => win.openImage(l, i, m)
    }
}
