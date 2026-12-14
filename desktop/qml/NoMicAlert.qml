import QtQuick
import QtQuick.Effects

// Teams' No Microphone calling alert (ufd_NoAvailableMicrophone), read over
// CDP in Teams 26334 on testpc2, which has no microphone (2026-12-12). It
// appears right after you join without one: a 320 x 90 card centred over the
// stage 8 below its top. The card is #FAFAFA (Dark #242424, High contrast
// black) with a 1 px NeutralStroke3 border, radius 8, and shadow 4 as a
// drop-shadow filter (0 0.6 1.8 0.11, 0 3.2 7.2 0.13). "No Microphone"
// (12/20 regular, NeutralForeground1) sits at 13, 13; Close (a 20 px dismiss
// glyph, NeutralForeground3) at 289, 13; the text (14/20, NeutralForeground3)
// at 13, 41, 296 wide, 8 above the bottom. It overlays the stage and moves
// nothing.
Item {
    id: root
    /// The window's theme (handed in: the card reads no globals of its own).
    property var th
    signal closed()
    width: 320
    height: body.y + body.implicitHeight + 9
    Accessible.role: Accessible.AlertMessage
    Accessible.name: title.text
    Accessible.description: body.text
    RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 0.6; blur: 1.8; color: root.th.shadowAmbient }
    RectangularShadow { anchors.fill: surface; radius: 8; offset.y: 3.2; blur: 7.2; color: root.th.shadowKey }
    Rectangle {
        id: surface
        anchors.fill: parent
        radius: 8
        color: root.th.pick("#FAFAFA", "#242424", "#000000")
        border.width: 1; border.color: root.th.quoteBorder
    }
    Text {
        id: title
        x: 13; y: 13; width: 270; height: 20
        verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText; elide: Text.ElideRight
        text: qsTr("No Microphone")
        font.family: root.th.font; font.pixelSize: 12; color: root.th.text
    }
    // Close: Tab reaches it; Enter, Space or Escape closes the card (as
    // CallAlert's dismiss).
    Item {
        id: closeButton
        x: 285; y: 9; width: 28; height: 28
        activeFocusOnTab: true
        Keys.onReturnPressed: root.closed()
        Keys.onEnterPressed: root.closed()
        Keys.onSpacePressed: root.closed()
        Keys.onEscapePressed: root.closed()
        FluentIcon {
            anchors.centerIn: parent; size: 20; name: "dismiss-20"
            color: closeHover.hovered ? root.th.text : root.th.textSecondary
        }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.closed() }
        Rectangle {
            visible: closeButton.activeFocus
            anchors.fill: parent; anchors.margins: -2; radius: 6
            color: "transparent"; border.width: 2; border.color: root.th.text
        }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("Close")
        Accessible.onPressAction: root.closed()
    }
    Text {
        id: body
        x: 13; y: 41; width: 296
        textFormat: Text.PlainText
        text: qsTr("No microphone was found, plug one in or enjoy just listening in.")
        wrapMode: Text.Wrap
        font.family: root.th.font; font.pixelSize: 14; lineHeight: 20; lineHeightMode: Text.FixedHeight
        color: root.th.textSecondary
    }
}
