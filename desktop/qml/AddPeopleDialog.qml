pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams' Add (chat-add-participant-popup, measured on winpc): add people
// to a group chat and choose how much of its history they see.
Popup {
    id: root
    onAboutToShow: inside.active = true
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 402
    height: buttonsTop + 31.3 + 16.7
    // Where the buttons are (the dialog's height follows them), and the
    // people picker, once the dialog's inside is made.
    property real buttonsTop: 0
    property var pickerRef: null
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 4; color: theme.surface }
    Overlay.modal: Rectangle { color: "transparent" }

    /// MRIs already in the chat (not offered).
    property var members: []
    /// Teams' history choice: -1 none, 1 the past `days` days, 0 all.
    property int history: -1
    property int days: 1
    /// people, and days as add_chat_members takes them (< 0 none, 0 all).
    signal accepted(var people, int days)

    function start() {
        if (pickerRef) pickerRef.reset()
        history = -1; days = 1
        open()
        pickerRef.focusField()
    }
    // What it shows, made when it first opens (TASK-0492).
    Loader {
        id: inside
        active: false
        width: root.availableWidth; height: root.availableHeight
        sourceComponent: Component {
            Item {
                width: root.availableWidth; height: root.availableHeight
                Component.onCompleted: root.pickerRef = picker
                Binding { target: root; property: "buttonsTop"; value: buttons.y }
                Text {
                    x: 16.7; y: 16.7; height: 20; verticalAlignment: Text.AlignVCenter
                    text: qsTr("Add")
                    font.family: theme.font; font.pixelSize: 14; color: theme.pick("#424242", "#D6D6D6", "#FFFFFF")
                }
                // The history choice: 12 px labels at 44.7, 20 apart; the chosen one
                // in the text colour, the others secondary.
                Column {
                    id: choices
                    x: 16.7; y: picker.y + picker.height + 4
                    Repeater {
                        model: [{ v: -1, t: qsTr("Don't include chat history") }, { v: 1, t: qsTr("Include history from the past number of days:") }, { v: 0, t: qsTr("Include all chat history") }]
                        Item {
                            required property var modelData
                            width: 368.7; height: 20
                            readonly property bool on: root.history === modelData.v
                            Rectangle {
                                x: 0; anchors.verticalCenter: parent.verticalCenter
                                width: 16; height: 16; radius: 8
                                color: "transparent"
                                border.color: parent.on ? theme.brand : theme.pick("#616161", "#ADADAD", "#FFFFFF"); border.width: 1
                                Rectangle { visible: parent.parent.on; anchors.centerIn: parent; width: 10; height: 10; radius: 5; color: theme.brand }
                            }
                            Text {
                                id: label
                                x: 28; anchors.verticalCenter: parent.verticalCenter
                                textFormat: Text.PlainText
                                text: parent.modelData.t
                                font.family: theme.font; font.pixelSize: 12
                                color: parent.on ? theme.text : theme.textSecondary
                            }
                            // The number of days (1 to 999), a small grey box.
                            Rectangle {
                                visible: parent.modelData.v === 1
                                x: label.x + label.implicitWidth + 4; anchors.verticalCenter: parent.verticalCenter
                                width: Math.max(20, daysField.implicitWidth + 8); height: 18.7; radius: 2
                                color: theme.pick("#F0F0F0", "#2E2E2E", "#000000")
                                TextInput {
                                    id: daysField
                                    anchors.centerIn: parent
                                    text: String(root.days)
                                    validator: IntValidator { bottom: 1; top: 999 }
                                    font.family: theme.font; font.pixelSize: 12; color: theme.text
                                    onTextEdited: { const n = parseInt(text); if (n >= 1 && n <= 999) { root.days = n; root.history = 1 } }
                                    Accessible.name: qsTr("Include history from the past %n days.", "messaging:k1st1c5ls_mf", root.days)
                                }
                            }
                            TapHandler { onTapped: root.history = parent.modelData.v }
                            Accessible.role: Accessible.RadioButton
                            Accessible.name: modelData.t
                            Accessible.checked: on
                        }
                    }
                }
                Row {
                    id: buttons
                    x: 185.3; y: choices.y + choices.height + 16
                    spacing: 8
                    Rectangle {
                        id: hcFill1
                        width: 96; height: 31.3; radius: 4
                        color: cancelHover.hovered ? theme.menuHover : theme.surface; border.color: theme.stroke
                        Text { anchors.centerIn: parent; text: qsTr("Cancel"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill1, theme.text) }
                        HoverHandler { id: cancelHover; cursorShape: Qt.PointingHandCursor }
                        TapHandler { onTapped: root.close() }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Cancel")
                    }
                    Rectangle {
                        id: hcFill2
                        readonly property bool can: picker.picked.length > 0
                        width: 96; height: 31.3; radius: 4
                        color: !can ? theme.pick("#F0F0F0", "#141414", "#000000") : addHover.hovered ? theme.brandHover : theme.brandFill
                        Text { anchors.centerIn: parent; text: qsTr("Add"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill2, parent.can ? "white" : theme.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                        HoverHandler { id: addHover; cursorShape: parent.can ? Qt.PointingHandCursor : Qt.ArrowCursor }
                        TapHandler { enabled: parent.can; onTapped: root.finish() }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("Add")
                    }
                }
                PeopleTagPicker {
                    id: picker
                    x: 16.7; y: 43.3 - 0.6
                    placeholder: qsTr("Enter a name, email, or tag")
                    exclude: root.members
                }
            }
        }
    }
    function finish() {
        const p = pickerRef.picked
        close()
        accepted(p, history === 1 ? days : history)
    }
    // Test hooks.
    function typeForTest(t) { pickerRef.typeForTest(t) }
    function pickFirstForTest() { pickerRef.pickFirstForTest() }
}
