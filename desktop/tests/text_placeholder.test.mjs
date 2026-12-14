// Text boxes' placeholders while an input method composes (TASK-0789):
// `node --test desktop/tests/`. Teams' Fluent inputs hide the placeholder
// as soon as there is composed (preedit) text, before it is committed
// (Teams web, Chrome 159, OST Test 6, 2026-12-13: "にほん" composing in a
// Fluent input, placeholder hidden; composition cancelled, shown again).
// OST's placeholders hide on `!box.text && !box.preeditText`; the agenda
// timer's topic title read `preedit`, which TextInput doesn't have
// (undefined), so its "Enter a title" stayed over composed text. Qt Quick
// Test can't send input method events, so this checks the bindings
// (tst_agenda_title_placeholder.qml presses real keys for typed text).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const DIR = new URL("../qml/", import.meta.url);
const QML = readdirSync(DIR)
    .filter(f => f.endsWith(".qml"))
    .map(f => [f, readFileSync(new URL(f, DIR), "utf8")]);

test("no QML reads a preedit property other than preeditText", () => {
    const wrong = [];
    for (const [f, text] of QML)
        for (const m of text.matchAll(/\b\w+\.(preedit\w*)/g))
            if (m[1] !== "preeditText") wrong.push(`${f}: ${m[0]}`);
    assert.deepEqual(wrong, []);
});

test("the agenda topic title's placeholder hides on typed and on composed text", () => {
    const agenda = QML.find(([f]) => f === "AgendaTimerRow.qml")[1];
    const at = agenda.indexOf('text: qsTr("Enter a title")');
    assert.ok(at > 0, "the placeholder");
    const visible = agenda.slice(agenda.lastIndexOf("visible:", at), at);
    assert.match(visible, /visible: !titleInput\.text && !titleInput\.preeditText\s*$/);
});
