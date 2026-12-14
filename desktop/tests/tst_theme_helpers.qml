import QtQuick
import QtTest
import "../qml" as Ost

// Theme.qml's colour helpers hc() and onFill(), typed `color` so that the
// views' compiled bindings call them directly: they give the same colours
// as before in light, dark and High contrast, whatever form the colours
// come in (#RRGGBB, #AARRGGBB, a name, Qt.rgba, another Theme colour).
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 200

    // What Theme reads from Main.qml's context.
    QtObject {
        id: backend
        function regionalFormatsJson() { return "{}" }
        function rtlFlipIconsJson() { return "[]" }
    }
    Ost.Theme { id: theme }

    Rectangle { id: lightFill; color: "#FFFFFF" }
    Rectangle { id: highlightFill; color: "#1AEBFF" }
    Rectangle { id: darkFill; color: "#000000" }
    Rectangle { id: clearFill; color: "transparent" }
    Rectangle { id: hiddenFill; color: "#FFFFFF"; visible: false }
    Item { id: noFill }

    TestCase {
        name: "ThemeHelpers"

        function init() {
            theme.dark = false
            theme.highContrast = false
        }

        function same(a, b, what) {
            verify(Qt.colorEqual(a, b), what + ": " + a + " vs " + b)
        }

        function test_hc() {
            same(theme.hc("#424242", "#FFFFFF"), "#424242", "light")
            same(theme.hc("white", "#000000"), "#FFFFFF", "a name")
            same(theme.hc("#66000000", "#000000"), "#66000000", "with alpha")
            same(theme.hc(Qt.rgba(0, 0, 0, 0.4), "#000000"), Qt.rgba(0, 0, 0, 0.4), "Qt.rgba")
            theme.dark = true
            same(theme.hc("#424242", "#FFFFFF"), "#424242", "dark")
            theme.highContrast = true
            same(theme.hc("#424242", "#FFFFFF"), "#FFFFFF", "High contrast")
            same(theme.hc("transparent", theme.hcHighlight), theme.hcHighlight, "a Theme colour")
            same(theme.hc(theme.surface, "transparent"), "transparent", "transparent")
        }

        function test_onFillOutsideHighContrast() {
            same(theme.onFill(lightFill, "#FFFFFF"), "#FFFFFF", "light: the usual colour")
            theme.dark = true
            same(theme.onFill([lightFill, highlightFill], theme.text), theme.text, "dark: the usual colour")
        }

        function test_onFillHighContrast() {
            theme.highContrast = true
            same(theme.onFill(lightFill, "#FFFFFF"), "#000000", "black on white")
            same(theme.onFill(highlightFill, "white"), "#000000", "black on the highlight")
            same(theme.onFill(darkFill, "#FFFFFF"), "#FFFFFF", "on black: the usual colour")
            same(theme.onFill(clearFill, "#FFFFFF"), "#FFFFFF", "a clear fill doesn't count")
            same(theme.onFill(hiddenFill, "#FFFFFF"), "#FFFFFF", "a hidden fill doesn't count")
            same(theme.onFill(noFill, "#FFFFFF"), "#FFFFFF", "an Item without a colour doesn't count")
            same(theme.onFill([noFill, darkFill, highlightFill], "#FFFFFF"), "#000000", "the first light fill of a list")
            same(theme.onFill(null, theme.text), theme.text, "no fill")
        }
    }
}
