// The Events Register dialog's read-only First name, Last name and Email
// (desktop/qml/EventsView.qml, TASK-0790): `node --test desktop/tests/`.
// Teams' dialog (Teams web, OST Test 6 previewing a draft webinar's
// Register, 2026-12-13) names the three boxes "First name", "Last name"
// and "Email" for a screen reader: their labels, without the red "*".
// OST's box read its name from parent.parent.label, one level past the
// field (the form, which has no label), so the boxes had no name.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const EVENTS = readFileSync(new URL("../qml/EventsView.qml", import.meta.url), "utf8");

// The text of the QML object that opens at `from` (its "{") up to its
// matching "}" (strings skipped).
function block(text, from) {
    const open = text.indexOf("{", from);
    let depth = 0;
    let quote = "";
    for (let i = open; i < text.length; i++) {
        const c = text[i];
        if (quote) {
            if (c === "\\") i++;
            else if (c === quote) quote = "";
        } else if (c === '"' || c === "'") quote = c;
        else if (c === "{") depth++;
        else if (c === "}" && --depth === 0) return text.slice(open, i + 1);
    }
    throw new Error("unbalanced braces");
}

const at = EVENTS.indexOf("component Field: Column");
const FIELD = at >= 0 ? block(EVENTS, at) : "";
// The field's own id: its first line inside the braces.
const FIELD_ID = (FIELD.match(/^\{\s*id:\s*(\w+)/) || [])[1];

test("the registration field is a component with its own id and label", () => {
    assert.ok(FIELD, "component Field in EventsView.qml");
    assert.ok(FIELD_ID, "the Field's root has an id");
    assert.match(FIELD, /property string label\b/);
});

test("the read-only box is named by its field's label, as Teams names it", () => {
    const role = FIELD.indexOf("Accessible.role: Accessible.EditableText");
    assert.ok(role >= 0, "the box is editable text to a screen reader");
    const name = FIELD.slice(role).match(/Accessible\.name:\s*([^;\n}]+)/);
    assert.ok(name, "the box has an accessible name");
    assert.equal(name[1].trim(), `${FIELD_ID}.label`);
});

test("the dialog's three fields carry Teams' names", () => {
    const labels = [...EVENTS.matchAll(/\bField \{[^\n]*label: qsTr\("([^"]+)"\)/g)].map(m => m[1]);
    assert.deepEqual(labels, ["First name", "Last name", "Email"]);
});
