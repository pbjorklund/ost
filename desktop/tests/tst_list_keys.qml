pragma ComponentBehavior: Bound
import QtQuick
import QtTest
import "../qml" as Ost

// ListKeys.qml, Teams' keyboard for its lists (Activity, @mentions, Drafts,
// the quick views), wired up the way those views do it: the view takes the
// keys and forwards them to handle() with the row that is open, its rows
// draw the focus ring where ringOn() says, and a row's tap calls clicked().
// Real key and mouse events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 320
    height: 240

    readonly property int rowHeight: 40
    property var rows: []
    /// The row the view has open (ActivityView's selectedId), passed to handle().
    property string selectedKey: ""
    /// Keys the view left alone, as they reached its parent (not the
    /// modifier keys' own presses).
    property var unhandled: []
    readonly property var modifierKeys: [Qt.Key_Control, Qt.Key_Alt, Qt.Key_Meta, Qt.Key_Shift]

    Keys.onPressed: e => {
        if (!root.modifierKeys.includes(e.key)) root.unhandled = root.unhandled.concat([e.key])
    }

    Item {
        id: view
        width: root.width
        height: 200
        focus: true
        Keys.onPressed: e => keys.handle(e, root.selectedKey)

        Ost.ListKeys {
            id: keys
            owner: view
            view: list
            items: root.rows
            // Not the default (it.id): the views with their own key use this.
            keyOf: it => it.key
        }

        ListView {
            id: list
            anchors.fill: parent
            clip: true
            model: root.rows
            delegate: Rectangle {
                id: row
                required property var modelData
                width: ListView.view.width
                height: root.rowHeight
                // The focus ring, bound as ActivityView's rows bind theirs.
                border.width: keys.ringOn(row.modelData) ? 2 : 0
                TapHandler { onTapped: keys.clicked(row.modelData) }
            }
        }
    }

    // Somewhere else to put the keyboard focus.
    Item {
        id: elsewhere
        y: 200
        width: root.width
        height: 40
        activeFocusOnTab: true
    }

    SignalSpy {
        id: opened
        target: keys
        signalName: "open"
    }

    TestCase {
        name: "ListKeys"
        when: windowShown

        function makeRows(n) {
            const out = []
            for (let i = 0; i < n; i++) out.push({ key: "r" + i, label: "Row " + i })
            return out
        }
        /// The keys of the rows whose delegate draws the ring.
        function ringed() {
            const out = []
            for (let i = 0; i < root.rows.length; i++) {
                const it = list.itemAtIndex(i) as Rectangle
                if (it && it.border.width === 2) out.push(root.rows[i].key)
            }
            return out
        }
        function openedKeys() {
            return opened.signalArguments.map(args => args[0].key)
        }
        /// The row is drawn wholly inside the list's viewport.
        function inView(i) {
            const it = list.itemAtIndex(i)
            return !!it && it.y >= list.contentY && it.y + it.height <= list.contentY + list.height
        }

        function init() {
            // A warning (a binding's TypeError, an undefined property) fails the test.
            failOnWarning(/.?/)
            root.rows = makeRows(12)
            root.selectedKey = ""
            root.unhandled = []
            keys.enterToOpen = false
            keys.focusKey = ""
            keys.keyboardNav = false
            list.positionViewAtBeginning()
            view.forceActiveFocus()
            opened.clear()
            verify(view.activeFocus)
        }

        function test_down_from_nothing_opens_the_first_row() {
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r0")
            verify(keys.keyboardNav)
            compare(openedKeys(), ["r0"])
            compare(ringed(), ["r0"])
            compare(root.unhandled, [])
        }

        function test_up_from_nothing_opens_the_last_row_in_view() {
            keyClick(Qt.Key_Up)
            compare(keys.focusKey, "r11")
            compare(openedKeys(), ["r11"])
            verify(inView(11), "the last row is scrolled into view")
            compare(ringed(), ["r11"])
        }

        function test_arrows_move_one_row_and_stop_at_the_ends() {
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r2")
            compare(openedKeys(), ["r0", "r1", "r2"])
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Up)
            compare(keys.focusKey, "r0")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r11")
            compare(ringed(), ["r11"])
            compare(root.unhandled, [])
        }

        function test_home_and_end_jump_and_scroll() {
            keyClick(Qt.Key_End)
            compare(keys.focusKey, "r11")
            verify(inView(11))
            verify(list.contentY > 0, "the list scrolled down to the last row")
            keyClick(Qt.Key_Home)
            compare(keys.focusKey, "r0")
            verify(inView(0))
            compare(list.contentY, list.originY)
            compare(openedKeys(), ["r11", "r0"])
        }

        function test_arrows_start_from_the_open_row() {
            root.selectedKey = "r5"
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r6")
            keys.focusKey = ""
            keyClick(Qt.Key_Up)
            compare(keys.focusKey, "r4")
            compare(openedKeys(), ["r6", "r4"])
        }

        function test_enter_to_open_opens_only_on_enter_or_space() {
            keys.enterToOpen = true
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r1")
            compare(ringed(), ["r1"])
            compare(opened.count, 0, "arriving on a row doesn't open it")
            keyClick(Qt.Key_Return)
            compare(openedKeys(), ["r1"])
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Enter)
            compare(openedKeys(), ["r1", "r1", "r1"])
            compare(root.unhandled, [])
        }

        function test_enter_with_no_focused_row_is_left_to_the_parent() {
            keys.enterToOpen = true
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Space)
            compare(opened.count, 0)
            compare(root.unhandled, [Qt.Key_Return, Qt.Key_Space])
        }

        function test_modified_keys_are_left_alone() {
            keyClick(Qt.Key_Down, Qt.ControlModifier)
            keyClick(Qt.Key_Up, Qt.AltModifier)
            keyClick(Qt.Key_End, Qt.MetaModifier)
            compare(keys.focusKey, "")
            compare(opened.count, 0)
            compare(root.unhandled, [Qt.Key_Down, Qt.Key_Up, Qt.Key_End])
        }

        function test_ring_shows_only_while_the_view_has_focus() {
            keyClick(Qt.Key_Down)
            compare(ringed(), ["r0"])
            elsewhere.forceActiveFocus()
            verify(!view.activeFocus)
            compare(ringed(), [], "no ring once the keyboard is elsewhere")
            view.forceActiveFocus()
            compare(ringed(), ["r0"])
        }

        function test_click_takes_the_keys_without_a_ring() {
            elsewhere.forceActiveFocus()
            mouseClick(list.itemAtIndex(3))
            verify(view.activeFocus, "a click gives the view the keyboard")
            compare(keys.focusKey, "r3")
            verify(!keys.keyboardNav)
            compare(ringed(), [], "no ring after a click")
            keyClick(Qt.Key_Down)
            compare(keys.focusKey, "r4")
            compare(openedKeys(), ["r4"])
            compare(ringed(), ["r4"])
        }

        function test_an_empty_list_opens_nothing() {
            root.rows = []
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Return)
            compare(keys.focusKey, "")
            compare(opened.count, 0)
        }
    }
}
