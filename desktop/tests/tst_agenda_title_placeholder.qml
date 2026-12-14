import QtQuick
import QtTest
import "../qml" as Ost

// AgendaTimerRow.qml's topic editor (TASK-0789): the title box's "Enter a
// title" placeholder shows while the box is empty and hides once there is
// text, typed or still being composed with an input method (preedit), as
// Teams' Fluent inputs do: in Teams web (Chrome 159, OST Test 6,
// 2026-12-13) a Fluent input's placeholder hides while an input method
// composes "にほん" and shows again when the composition is cancelled.
// Real key events, offscreen (tools/ci/qml-tests.sh). Qt Quick Test can't
// send input method events, so desktop/tests/text_placeholder.test.mjs
// covers the composed case in the binding.
Item {
    id: root
    width: 900
    height: 400

    // What AgendaTimerRow reads from the meeting's context.
    Ost.Theme { id: theme }
    QtObject {
        id: callBackend
        function agendaEdit(action, json) { return "" }
    }

    Ost.AgendaTimerRow {
        id: row
        x: 20
        y: 300
        width: 860
        viewOnly: false
        lastEdit: Date.now()
        agenda: ({ state: "InProgress", remainingDuration: 600000,
                   sections: [{ title: "", originalDuration: 300000 }, { title: "Budget review", originalDuration: 300000 }] })
    }

    TestCase {
        name: "AgendaTitlePlaceholder"
        when: windowShown

        function find(item, test) {
            if (test(item))
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], test)
                if (found)
                    return found
            }
            return null
        }

        function test_placeholder() {
            const editor = row.editorForTest()
            editor.openFor(0)
            tryVerify(() => editor.opened, 1000, "the topic editor")
            const input = find(editor.contentItem, it => it.preeditText !== undefined && it.Accessible.name === qsTr("Topic title"))
            verify(input, "the title box")
            const placeholder = find(input, it => it.text === qsTr("Enter a title"))
            verify(placeholder, "the placeholder")
            tryVerify(() => input.activeFocus, 1000, "the title box has focus")

            compare(input.text, "")
            verify(placeholder.visible, "empty: the placeholder shows")

            keyClick(Qt.Key_B)
            keyClick(Qt.Key_U)
            compare(input.text, "bu")
            verify(!placeholder.visible, "typed: the placeholder hides")

            keyClick(Qt.Key_Backspace)
            keyClick(Qt.Key_Backspace)
            compare(input.text, "")
            verify(placeholder.visible, "emptied: it shows again")

            // Typing over the open topic's own title.
            editor.close()
            editor.openFor(1)
            tryVerify(() => editor.opened && input.activeFocus, 1000, "the second topic's editor")
            compare(input.text, "Budget review")
            verify(!placeholder.visible, "a title: no placeholder")
            editor.close()
        }
    }
}
