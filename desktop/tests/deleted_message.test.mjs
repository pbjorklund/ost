import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const conversation = readFileSync(new URL("../qml/Conversation.qml", import.meta.url), "utf8");

test("deleting and undoing use the same text format in the chat editor", () => {
    const body = conversation.split(/\bTextEdit\s*\{\s*id: body\s*\n/)[1];
    const format = body.match(/^\s*textFormat:\s*(.+)$/m)?.[1];
    // Qt serializes the previous document as HTML when switching to PlainText.
    assert.equal(format, "TextEdit.RichText");
    assert.match(body, /text: msg\.modelData\.deleted \? theme\.esc\(qsTr\(/);
});
