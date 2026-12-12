import QtQuick
import QtQuick.Controls


// Teams' pre-meeting consent (calling-app "pre-meeting-consent" dialog,
// TASK-0625): the meeting's own title and text (its preMeetingConsentInfo,
// Markdown), "Loading consent…" while it comes, the organization's
// disclaimer, then Decline and Accept; Close (or Escape) declines. Its
// size follows OST's Fluent dialogs; not measured against Teams (the test
// tenant's meetings don't ask for consent).
Popup {
    id: root
    /// The window's theme and backend (its creator passes them in).
    property Theme th
    property var core: null
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    // (Narrower in a narrow pre-join, so the text and buttons stay in it.)
    width: Math.min(560, parent ? parent.width - 32 : 560)
    height: Math.min(parent ? parent.height - 48 : 520, 24.67 + 31.33 + 16 + body.implicitHeight + 24 + 44 + 24.67)
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
    property string title: ""
    property string content: ""
    /// "loading", "error" or "" (shown).
    property string status: ""
    signal accepted()
    signal declined()
    onClosed: if (!acceptedNow) declined()
    property bool acceptedNow: false
    /// Open with the meeting's title and text; without text, "Loading
    /// consent…" while it's still on its way (`loading`), else unavailable.
    function show(t, c, loading) { title = t; content = c; status = c ? "" : loading ? "loading" : "error"; acceptedNow = false; open() }
    function accept() { acceptedNow = true; close(); accepted() }

    Text {
        x: 24.67; y: 24.67; width: root.width - 89.33; height: 31.33
        verticalAlignment: Text.AlignVCenter
        elide: Text.ElideRight
        textFormat: Text.PlainText
        text: root.title
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: root.th.text
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    Rectangle {
        id: hcFill1
        x: root.width - 56.67; y: 24.67; width: 32; height: 31.33; radius: 4
        color: closeHover.hovered ? root.th.menuHover : "transparent"
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(hcFill1, root.th.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.close() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close")
    }
    Flickable {
        id: scroller
        x: 24.67; y: 24.67 + 31.33 + 16
        width: root.width - 49.33
        height: root.height - y - 24 - 32 - 24.67
        contentHeight: body.implicitHeight
        clip: true
        ScrollBar.vertical: ScrollBar {}
        Text {
            id: body
            width: scroller.width - 12
            wrapMode: Text.Wrap
            // The meeting's consent text is the organizer's Markdown: OST's
            // Markdown sanitizer renders it (links only to http(s)).
            textFormat: root.status === "" ? Text.MarkdownText : Text.PlainText
            text: root.status === "loading" ? qsTr("Loading consent…")
                : root.status === "error" ? qsTr("The org that's hosting this meeting requires your consent before you can join.")
                : root.th.safeMarkdown(root.content)
            font.family: root.th.font; font.pixelSize: 14
            color: root.th.text
            onLinkActivated: link => root.core.openExternal(link)
        }
    }
    Row {
        x: root.width - 24.67 - width; y: root.height - 24.67 - 32; spacing: 8
        // Loading or unavailable: only Close.
        Rectangle {
            id: hcFill3
            visible: root.status === ""
            width: Math.max(96, declineText.implicitWidth + 24); height: 32; radius: 4
            color: declineHover.hovered ? root.th.menuHover : root.th.surface
            border.color: root.th.stroke; border.width: 0.67
            Text { id: declineText; anchors.centerIn: parent; text: qsTr("Decline"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill3, root.th.text) }
            HoverHandler { id: declineHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.close() }
            Accessible.role: Accessible.Button
            Accessible.name: declineText.text
        }
        Rectangle {
            id: hcFill4
            width: Math.max(96, okText.implicitWidth + 24); height: 32; radius: 4
            color: okHover.hovered ? root.th.brandHover : root.th.brandFill
            Text { id: okText; anchors.centerIn: parent; text: root.status === "" ? qsTr("Accept") : qsTr("Close"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(hcFill4, root.th.textOnBrand) }
            HoverHandler { id: okHover; cursorShape: Qt.PointingHandCursor }
            TapHandler {
                onTapped: {
                    if (root.status !== "") { root.close(); return }
                    root.accept()
                }
            }
            Accessible.role: Accessible.Button
            Accessible.name: okText.text
        }
    }
}
