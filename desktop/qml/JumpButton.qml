import QtQuick
import QtQuick.Controls.Basic

// Teams' floating timeline buttons ("Jump to newest", "Jump to last read",
// "New messages"; 74041 `as`/`os`, 764262; measured in Teams on the web,
// 2026-12-09): a small primary Fluent button, 28 tall, radius 4, a 1 px
// NeutralStrokeAlpha2 edge, padding 0 8 1 5; the 20 px arrow (Fluent
// ArrowDown / ArrowUp, regular) 6 before 14 px semibold text. Brand fill,
// hover BrandBackgroundHover, pressed BrandBackgroundPressed (#383966);
// High contrast: white with black text and edge, #1AEBFF on hover. The
// tooltip repeats the label with the shortcut ("Jump to newest (Ctrl+J)").
Item {
    id: jb
    property string text: ""
    property bool up: false
    /// The keyboard shortcut (Teams' aria-keyshortcuts and tooltip).
    property string shortcut: ""
    signal clicked()
    /// The window's theme (its creator passes it in).
    property Theme th
    implicitWidth: 6 + 20 + 6 + label.implicitWidth + 8 + 1
    implicitHeight: 28
    width: implicitWidth; height: implicitHeight
    Rectangle {
        anchors.fill: parent
        radius: 4
        color: tap.pressed ? jb.th.brandPressed : hover.hovered ? jb.th.brandHover : jb.th.brandFill
        border.width: 1
        border.color: jb.th.pick(Qt.rgba(1, 1, 1, 0.2), Qt.rgba(1, 1, 1, 0.2), "#000000")
    }
    FluentIcon {
        x: 6; anchors.verticalCenter: parent.verticalCenter
        name: jb.up ? "arrow-up-20" : "arrow-down-20"; size: 20
        color: jb.th.textOnBrand
    }
    Text {
        id: label
        x: 32; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: -0.5
        textFormat: Text.PlainText
        text: jb.text
        font.family: jb.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
        color: jb.th.textOnBrand
    }
    HoverHandler { id: hover; cursorShape: Qt.PointingHandCursor }
    TapHandler { id: tap; onTapped: jb.clicked() }
    ToolTip.visible: hover.hovered
    ToolTip.delay: 500
    ToolTip.text: jb.shortcut ? jb.text + " (" + jb.shortcut + ")" : jb.text
    activeFocusOnTab: true
    Keys.onReturnPressed: jb.clicked()
    Keys.onEnterPressed: jb.clicked()
    Keys.onSpacePressed: jb.clicked()
    Rectangle {
        visible: jb.activeFocus
        anchors.fill: parent; anchors.margins: -2
        radius: 6; color: "transparent"
        border.width: 2; border.color: jb.th.pick("#000000", "#FFFFFF", "#1AEBFF")
    }
    Accessible.role: Accessible.Button
    Accessible.name: jb.text
    Accessible.description: jb.shortcut
    Accessible.onPressAction: jb.clicked()
}
