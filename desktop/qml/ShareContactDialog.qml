pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// Teams' "Share someone's contact info" (chat-share-contact-popup,
// measured on winpc): pick people by name; OK puts each one's contact card
// in the message. They aren't @mentioned or notified.
Popup {
    id: root
    onAboutToShow: inside.active = true
    parent: Overlay.overlay
    modal: true; focus: true
    padding: 0
    width: 402
    height: buttonsTop + 31.3 + 24.7
    // Where the buttons are (the dialog's height follows them), and the
    // people picker, once the dialog's inside is made.
    property real buttonsTop: 0
    property var pickerRef: null
    anchors.centerIn: Overlay.overlay
    closePolicy: Popup.CloseOnEscape
    background: FluentSurface { depth: 64; radius: 4; color: theme.surface }
    Overlay.modal: Rectangle { color: "transparent" }

    signal accepted(var people)

    function start() {
        if (pickerRef) pickerRef.reset()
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
                    text: qsTr("Share someone's contact info in the message")
                    font.family: theme.font; font.pixelSize: 14; color: theme.text
                }
                Text {
                    x: 24.7; y: picker.y + picker.height + 8.7; height: 20; verticalAlignment: Text.AlignVCenter
                    text: qsTr("They won't be @mentioned or notified")
                    font.family: theme.font; font.pixelSize: 14; color: theme.text
                }
                Row {
                    id: buttons
                    x: 177.3; y: picker.y + picker.height + 54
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
                        color: !can ? theme.pick("#F0F0F0", "#141414", "#000000") : okHover.hovered ? theme.brandHover : theme.brandFill
                        Text { anchors.centerIn: parent; text: qsTr("OK"); font.family: theme.font; font.pixelSize: 14; font.weight: Font.DemiBold; color: theme.onFill(hcFill2, parent.can ? "white" : theme.pick("#BDBDBD", "#5C5C5C", "#3FF23F")) }
                        HoverHandler { id: okHover; cursorShape: parent.can ? Qt.PointingHandCursor : Qt.ArrowCursor }
                        TapHandler { enabled: parent.can; onTapped: root.finish() }
                        Accessible.role: Accessible.Button
                        Accessible.name: qsTr("OK")
                    }
                }
                // Last, so its matches drop over the hint and buttons.
                PeopleTagPicker {
                    id: picker
                    x: 16.7; y: 46.7
                    placeholder: qsTr("Enter name")
                }
            }
        }
    }
    function finish() { const p = pickerRef.picked; close(); accepted(p) }
    // Test hooks.
    function typeForTest(t) { pickerRef.typeForTest(t) }
    function pickFirstForTest() { pickerRef.pickFirstForTest() }
    function okForTest() { finish() }
}
