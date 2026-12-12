pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams' audio drop-in live roster popover (TASK-0652; Teams 26304 chunk
// 805363 `J`, data-tid audio-drop-in-participants-popover): opened from the
// chat header's live roster button, 16 below it and aligned to its end.
// "In this call" (messaging:k3hcxnl6a) over everyone in the call (a 20 px
// avatar with presence, then the name) and, while you're in the call, a
// divider and "Ring others to join" (audio-dropin-add-participants-roster-
// button), which opens the dialog of the chat's members not in the call.
// Measured on Teams desktop 2026-12-11 (testpc1, MSTeams 26304, a Meet now
// in a test group chat): 186 wide; the title 12/16 semibold #616161 at 14,
// 13.5; rows 33 tall from 36 (the avatar at 13, the name 14 px at 46); the
// divider (NeutralStroke2) at 79; the button 32 tall at 90 (the people-add
// glyph at 18, the text 14 px #424242 at 47); 132 tall in all.
Popup {
    id: root
    /// The window's theme.
    required property Theme th
    /// Who is in the call: [{mri, name, presence}].
    property var people: []
    /// You are in the call (Teams offers Ring others to join only then).
    property bool inCall: false
    /// The button it opens from (the popover aligns to its end).
    property Item anchorItem: null
    signal ringOthers()

    parent: Overlay.overlay
    padding: 0
    // (Focused, so Escape closes it.)
    focus: true
    // 186 wide, wider for a long name (Teams' menu sizes to its content).
    width: Math.max(186, 47 + ringMetrics.advanceWidth(qsTr("Ring others to join", "messaging:kdmm083gw")) + 15,
                    46 + 14 + Math.max(0, ...(people || []).map(p => nameMetrics.advanceWidth(p.name || ""))))
    FontMetrics { id: nameMetrics; font.family: root.th.font; font.pixelSize: 14 }
    FontMetrics { id: ringMetrics; font.family: root.th.font; font.pixelSize: 14 }
    height: list.implicitHeight
    /// The rows fit the window: past it they scroll and Ring others to
    /// join stays in view.
    readonly property real rowsRoom: Math.max(33, (Overlay.overlay ? Overlay.overlay.height : 800) - y - 8
                                              - 36 - (inCall ? 21 + 32 + 10 : 6))
    closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
    background: FluentSurface { depth: 16; radius: 4; color: root.th.surface }
    onAboutToShow: {
        if (!anchorItem) return
        var p = anchorItem.mapToItem(Overlay.overlay, anchorItem.width, anchorItem.height)
        x = Math.max(4, p.x - width)
        y = p.y + 16
    }

    contentItem: Column {
        id: list
        topPadding: 13.5
        bottomPadding: root.inCall ? 10 : 6
        Text {
            x: 14; height: 16
            verticalAlignment: Text.AlignVCenter
            textFormat: Text.PlainText
            text: qsTr("In this call", "messaging:k3hcxnl6a")
            font.family: root.th.font; font.pixelSize: 12; font.weight: Font.DemiBold
            lineHeight: 16; lineHeightMode: Text.FixedHeight
            color: root.th.textSecondary
            Accessible.role: Accessible.Heading
            Accessible.name: text
        }
        Item { width: 1; height: 6.5 }
        ListView {
            id: rows
            width: root.width
            height: Math.min(contentHeight, root.rowsRoom)
            clip: true
            interactive: contentHeight > height
            boundsBehavior: Flickable.StopAtBounds
            model: root.people
            delegate: Item {
                id: row
                required property var modelData
                width: root.width; height: 33
                Avatar {
                    x: 13; anchors.verticalCenter: parent.verticalCenter
                    size: 20
                    name: row.modelData.name || "?"
                    photoId: row.modelData.mri || ""
                    presence: row.modelData.presence || ""
                }
                Text {
                    id: rowName
                    x: 46; anchors.verticalCenter: parent.verticalCenter
                    width: row.width - 46 - 14
                    elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: row.modelData.name || ""
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.text
                }
                Accessible.role: Accessible.ListItem
                Accessible.name: row.modelData.name || ""
            }
        }
        Item {
            visible: root.inCall
            width: root.width; height: 21
            Rectangle { y: 9.5; width: parent.width; height: 1; color: root.th.divider }
        }
        // "Ring others to join"
        Rectangle {
            id: ringButton
            visible: root.inCall
            x: 3; width: root.width - 15; height: 32; radius: 4
            color: ringHover.hovered || activeFocus ? root.th.menuHover : "transparent"
            border.width: activeFocus ? 2 : 0; border.color: root.th.text
            activeFocusOnTab: true
            Keys.onReturnPressed: { root.close(); root.ringOthers() }
            Keys.onSpacePressed: { root.close(); root.ringOthers() }
            FluentIcon {
                x: 15; anchors.verticalCenter: parent.verticalCenter
                name: ringHover.hovered ? "people-add-20-filled" : "people-add-20"; size: 20
                color: root.th.onFill(ringButton, ringHover.hovered ? root.th.brand : root.th.textStrong)
            }
            Text {
                id: ringText
                x: 44; anchors.verticalCenter: parent.verticalCenter
                textFormat: Text.PlainText
                text: qsTr("Ring others to join", "messaging:kdmm083gw")
                font.family: root.th.font; font.pixelSize: 14
                color: root.th.onFill(ringButton, ringHover.hovered ? root.th.brand : root.th.textStrong)
            }
            HoverHandler { id: ringHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: { root.close(); root.ringOthers() } }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Ring others to join", "messaging:kdmm083gw")
            Accessible.onPressAction: { root.close(); root.ringOthers() }
        }
    }
}
