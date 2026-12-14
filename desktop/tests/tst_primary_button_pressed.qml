import QtQuick
import QtTest
import "../qml" as Ost

// A primary button held down (TASK-0791): Teams' Fluent primary buttons are
// BrandBackgroundPressed while held, measured in Teams web (Chrome 159, OST
// Test 6, 2026-12-13) on a channel's Post in channel and on the profile
// card's Check your own settings: #383966 in light and dark, #1AEBFF in
// High contrast; at rest BrandBackground (#5B5FC7, #4F52B2, #FFFFFF) and
// hovered BrandBackgroundHover (#4F52B2, #5B5FC7, #1AEBFF). OST's primary
// buttons take the held fill from Theme.brandPressed; this presses Settings'
// primary Button (SettingsParts.qml) with real mouse events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 200

    // What the button reads from Main.qml's context.
    Ost.Theme { id: theme }

    Ost.SettingsParts.Button {
        id: button
        x: 100
        y: 80
        primary: true
        label: "Save"
    }
    SignalSpy { id: clicked; target: button; signalName: "clicked" }

    TestCase {
        name: "PrimaryButtonPressed"
        when: windowShown

        function init() {
            theme.dark = false
            theme.highContrast = false
            clicked.clear()
            mouseMove(root, 1, 1)
        }

        function fills(rest, hovered, held) {
            mouseMove(root, 1, 1)
            tryVerify(() => Qt.colorEqual(button.color, rest), 1000, "rest " + rest + ", got " + button.color)
            mouseMove(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, hovered), 1000, "hovered " + hovered + ", got " + button.color)
            mousePress(button, button.width / 2, button.height / 2)
            tryVerify(() => Qt.colorEqual(button.color, held), 1000, "held " + held + ", got " + button.color)
            mouseRelease(button, button.width / 2, button.height / 2)
            compare(clicked.count, 1)
            tryVerify(() => !Qt.colorEqual(button.color, held) || Qt.colorEqual(held, hovered), 1000, "released")
        }

        function test_light() {
            compare(String(theme.brandPressed), String(Qt.color("#383966")))
            fills("#5B5FC7", "#4F52B2", "#383966")
        }

        function test_dark() {
            theme.dark = true
            compare(String(theme.brandPressed), String(Qt.color("#383966")))
            fills("#4F52B2", "#5B5FC7", "#383966")
        }

        function test_highContrast() {
            theme.highContrast = true
            compare(String(theme.brandPressed), String(Qt.color("#1AEBFF")))
            fills("#FFFFFF", "#1AEBFF", "#1AEBFF")
        }
    }
}
