import QtQuick
import QtTest
import "../qml" as Ost

// ProfileCard.qml's LinkedIn notice (TASK-0788): its "Check your own
// settings" button, a Fluent primary button. Measured on that button in
// Teams web (Chrome 159, OST Test 6 viewing OST Test 4's card, 2026-12-13):
// at rest #5B5FC7 light, #4F52B2 dark, #FFFFFF in High contrast
// (BrandBackground); hovered #4F52B2, #5B5FC7, #1AEBFF
// (BrandBackgroundHover); held #383966 in light and dark, #1AEBFF in High
// contrast (BrandBackgroundPressed); its text white, black in High
// contrast. Releasing it opens LinkedIn's visibility settings. Real mouse
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 900
    height: 1000

    // What ProfileCard reads from Main.qml's context.
    Ost.Theme { id: theme }
    QtObject {
        id: backend
        property bool personalAccount: false
        property string profileCardJson: ""
        property var opened: []
        function loadProfileCard(id) {}
        function openExternal(url) { opened = opened.concat([url]) }
        function copyText(text) {}
    }
    QtObject {
        id: chatBackend
        function contactsOp() {}
    }

    Ost.ProfileCard { id: card }

    TestCase {
        name: "ProfileCardSettingsButton"
        when: windowShown

        // The button: the Rectangle around the "Check your own settings" text.
        function find(item, text) {
            if (item.text === text)
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], text)
                if (found)
                    return found
            }
            return null
        }
        function settingsButton() {
            card.show("8:orgid:00000000-0000-0000-0000-000000000000")
            card.tab = "linkedin"
            let label = null
            tryVerify(() => {
                label = find(card.contentItem, qsTr("Check your own settings"))
                return label !== null && label.parent.visible && label.parent.width > 0
            })
            // Scrolled into view in the card's body, as a user would.
            const button = label.parent
            let flick = button.parent
            while (flick && flick.contentY === undefined)
                flick = flick.parent
            verify(flick, "the card's body")
            const y = button.mapToItem(flick.contentItem, 0, 0).y
            flick.contentY = Math.max(0, Math.min(flick.contentHeight - flick.height, y - flick.height / 2))
            tryVerify(() => {
                const p = button.mapToItem(flick, 0, 0)
                return p.y >= 0 && p.y + button.height <= flick.height
            }, 1000, "the button in view")
            return button
        }

        function init() {
            theme.dark = false
            theme.highContrast = false
            backend.opened = []
        }
        function cleanup() {
            card.close()
        }

        function test_lightFills() {
            const button = settingsButton()
            mouseMove(root, 1, 1)
            tryVerify(() => Qt.colorEqual(button.color, "#5B5FC7"), 1000, "rest: BrandBackground")
            mouseMove(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#4F52B2"), 1000, "hovered: BrandBackgroundHover")
            mousePress(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#383966"), 1000, "held: BrandBackgroundPressed")
            mouseRelease(button, button.width / 2, button.height / 2)
            tryVerify(() => !Qt.colorEqual(button.color, "#383966"), 1000, "released")
            compare(backend.opened, ["https://aka.ms/LinkedInVisibility"])
        }

        function test_darkFills() {
            theme.dark = true
            const button = settingsButton()
            mouseMove(root, 1, 1)
            tryVerify(() => Qt.colorEqual(button.color, "#4F52B2"), 1000, "rest: BrandBackground")
            mouseMove(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#5B5FC7"), 1000, "hovered: BrandBackgroundHover")
            mousePress(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#383966"), 1000, "held: BrandBackgroundPressed")
            // Released off the button: no press, nothing opened.
            mouseMove(root, 1, 1)
            mouseRelease(root, 1, 1)
            tryVerify(() => Qt.colorEqual(button.color, "#4F52B2"), 1000, "back to rest")
            compare(backend.opened, [])
        }

        function test_highContrastFills() {
            theme.highContrast = true
            const button = settingsButton()
            const label = button.children[0]
            mouseMove(root, 1, 1)
            tryVerify(() => Qt.colorEqual(button.color, "#FFFFFF"), 1000, "rest: BrandBackground")
            verify(Qt.colorEqual(label.color, "#000000"), "black text at rest")
            mouseMove(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#1AEBFF"), 1000, "hovered: BrandBackgroundHover")
            mousePress(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, "#1AEBFF"), 1000, "held: BrandBackgroundPressed")
            verify(Qt.colorEqual(label.color, "#000000"), "black text held")
            mouseRelease(button, button.width / 2, button.height / 2)
            compare(backend.opened, ["https://aka.ms/LinkedInVisibility"])
        }
    }
}
