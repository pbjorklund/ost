pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import "audio_dropin.mjs" as AudioDropIn

// Teams' "Ring others to join" dialog (TASK-0652; Teams 26304 chunk 805363
// `W`, data-tid audio-dropin-add-participants-dialog-renderer): the title
// with Close, "Call people who haven't joined yet.", "Others in the chat",
// a checkbox list of the chat's members not in the call (avatar with
// presence and name; you and those in the call left out), then Ring all
// (secondary: rings everyone listed) and Ring (primary: rings the ticked
// ones). Each ring adds the person to the call (Teams' addParticipant).
// Measured on Teams desktop 2026-12-11 (testpc1, MSTeams 26304): 600 wide,
// padding 24; the title 20/28 semibold at 24 with Close (32) at the end;
// the text 12/16 #616161 at 60; "Others in the chat" 14/20 semibold 9
// under it; the list 5 under that, rows 39 apart (the 16 px box at 8, 9
// down; the 32 px avatar at 38, 2 down; the name 14 px at 79); Ring all
// (outline) and Ring (primary), 96 x 32, 8 apart, 8 under the list.
Popup {
    id: root
    /// The window's theme.
    required property Theme th
    /// The chat's members: [{mri, name, presence}].
    property var members: []
    /// Who is in the call: [{mri}].
    property var inCall: []
    property string me: ""
    /// The ticked members' ids.
    property var ticked: []
    readonly property var listed: AudioDropIn.ringable((members || []).map(m => ({ id: m.mri, name: m.name, presence: m.presence || "" })),
                                                        (inCall || []).map(p => ({ id: p.mri })), me)
    /// Ring these people: [{id, name}].
    signal ring(var people)

    function ask() { ticked = []; open() }
    // Keyboard: focus starts on Close (Fluent's dialog), Tab walks the
    // checkboxes and the buttons, Space ticks, Enter or Space presses.
    onOpened: closeButton.forceActiveFocus()

    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: Math.min(600, Overlay.overlay ? Overlay.overlay.width - 48 : 600)
    height: Math.min(body.y + body.height + 8 + 32 + 24, Overlay.overlay ? Overlay.overlay.height - 48 : 800)
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 8; color: root.th.surface }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }

    Text {
        id: title
        x: 24; y: 24; width: root.width - 24 - 56; height: 28
        verticalAlignment: Text.AlignVCenter
        textFormat: Text.PlainText
        text: qsTr("Ring others to join", "messaging:kdmm083gw")
        font.family: root.th.font; font.pixelSize: 20; font.weight: Font.DemiBold
        color: root.th.text
        Accessible.role: Accessible.Heading
        Accessible.name: text
    }
    Rectangle {
        id: closeButton
        x: root.width - 24 - 32; y: 24; width: 32; height: 32; radius: 4
        color: closeHover.hovered ? root.th.menuHover : "transparent"
        border.width: activeFocus ? 2 : 0; border.color: root.th.text
        activeFocusOnTab: true
        Keys.onReturnPressed: root.close()
        Keys.onSpacePressed: root.close()
        FluentIcon { anchors.centerIn: parent; name: "dismiss-20"; size: 20; color: root.th.onFill(closeButton, root.th.textStrong) }
        HoverHandler { id: closeHover; cursorShape: Qt.PointingHandCursor }
        TapHandler { onTapped: root.close() }
        Accessible.role: Accessible.Button
        Accessible.name: qsTr("close dialog", "messaging:k2v8btuvc")
        Accessible.onPressAction: root.close()
    }
    Column {
        id: body
        x: 24; y: title.y + title.height + 8; width: root.width - 48
        Text {
            width: parent.width
            wrapMode: Text.Wrap
            textFormat: Text.PlainText
            text: qsTr("Call people who haven't joined yet.", "messaging:k5a4mkkkp")
            font.family: root.th.font; font.pixelSize: 12; lineHeight: 16; lineHeightMode: Text.FixedHeight
            color: root.th.textSecondary
        }
        Item { width: 1; height: 9 }
        Text {
            textFormat: Text.PlainText
            text: qsTr("Others in the chat", "messaging:kahbhp6bw")
            font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold
            lineHeight: 20; lineHeightMode: Text.FixedHeight
            color: root.th.text
        }
        Item { width: 1; height: 5 }
        ListView {
            id: memberList
            width: parent.width
            height: Math.min(contentHeight, Math.max(120, (Overlay.overlay ? Overlay.overlay.height : 800) - 48 - 260))
            clip: true
            interactive: contentHeight > height
            boundsBehavior: Flickable.StopAtBounds
            model: root.listed
            Accessible.role: Accessible.List
            Accessible.name: qsTr("ring others to join dialog members not in the call list", "messaging:k66o5na6x")
            delegate: Item {
                id: member
                required property var modelData
                readonly property bool on: root.ticked.indexOf(modelData.id) >= 0
                width: ListView.view.width; height: 39
                activeFocusOnTab: true
                Keys.onSpacePressed: member.toggle()
                Keys.onReturnPressed: member.toggle()
                function toggle() {
                    var t = root.ticked.filter(id => id !== member.modelData.id)
                    if (!member.on) t.push(member.modelData.id)
                    root.ticked = t
                }
                Rectangle {
                    id: box
                    x: 8; y: 9
                    width: 16; height: 16; radius: 2
                    color: member.on ? root.th.brandFill : "transparent"
                    border.color: member.on ? root.th.brandFill : root.th.textSecondary; border.width: 1
                    Rectangle { visible: member.activeFocus; anchors.fill: parent; anchors.margins: -3; radius: 4; color: "transparent"; border.width: 2; border.color: root.th.text }
                    FluentIcon { visible: member.on; anchors.centerIn: parent; name: "checkmark-12"; size: 12; color: root.th.onFill(box, "white") }
                }
                Avatar {
                    x: 38; y: 2
                    size: 32
                    name: member.modelData.name || "?"
                    photoId: member.modelData.id
                    presence: member.modelData.presence || ""
                }
                Text {
                    x: 79; y: 2; height: 32; verticalAlignment: Text.AlignVCenter
                    width: parent.width - x
                    elide: Text.ElideRight
                    textFormat: Text.PlainText
                    text: member.modelData.name || ""
                    font.family: root.th.font; font.pixelSize: 14
                    color: root.th.text
                }
                HoverHandler { cursorShape: Qt.PointingHandCursor }
                TapHandler { onTapped: member.toggle() }
                Accessible.role: Accessible.CheckBox
                Accessible.name: member.modelData.name || ""
                Accessible.checked: member.on
                Accessible.onToggleAction: member.toggle()
                Accessible.onPressAction: member.toggle()
            }
        }
    }
    Row {
        anchors { right: parent.right; bottom: parent.bottom; rightMargin: 24; bottomMargin: 24 }
        spacing: 8
        // Ring all (secondary)
        Rectangle {
            id: ringAll
            width: Math.max(96, ringAllText.implicitWidth + 24); height: 32; radius: 4
            color: ringAllHover.hovered ? root.th.menuHover : root.th.surface
            border.color: activeFocus ? root.th.text : root.th.stroke; border.width: activeFocus ? 2 : 1
            activeFocusOnTab: true
            Keys.onReturnPressed: root.pick(true)
            Keys.onSpacePressed: root.pick(true)
            Text { id: ringAllText; anchors.centerIn: parent; textFormat: Text.PlainText; text: qsTr("Ring all", "messaging:k8uh28p9p"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(ringAll, root.th.text) }
            HoverHandler { id: ringAllHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.pick(true) }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Ring all", "messaging:k8uh28p9p")
            Accessible.onPressAction: root.pick(true)
        }
        // Ring (primary)
        Rectangle {
            id: ringOne
            width: Math.max(96, ringText.implicitWidth + 24); height: 32; radius: 4
            color: ringHover.hovered ? root.th.brandHover : root.th.brandFill
            border.width: activeFocus ? 2 : 0; border.color: root.th.text
            activeFocusOnTab: true
            Keys.onReturnPressed: root.pick(false)
            Keys.onSpacePressed: root.pick(false)
            Text { id: ringText; anchors.centerIn: parent; textFormat: Text.PlainText; text: qsTr("Ring", "messaging:kc3gw56ab"); font.family: root.th.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: root.th.onFill(ringOne, "white") }
            HoverHandler { id: ringHover; cursorShape: Qt.PointingHandCursor }
            TapHandler { onTapped: root.pick(false) }
            Accessible.role: Accessible.Button
            Accessible.name: qsTr("Ring", "messaging:kc3gw56ab")
            Accessible.onPressAction: root.pick(false)
        }
    }
    function pick(all) {
        var people = AudioDropIn.toRing(root.listed, root.ticked, all)
        root.ticked = []
        root.close()
        if (people.length) root.ring(people)
    }
    function stateForTest() { return { listed: root.listed.map(m => m.id), ticked: root.ticked, opened: root.opened } }
}
