import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { runInNewContext } from "node:vm";

// Evaluate the same parts binding used by the Activity and channel post views.
const source = readFileSync(new URL("../qml/PostBody.qml", import.meta.url), "utf8");
const binding = source.split("readonly property var parts: {")[1].split("\n    }")[0];
const parts = (message) => JSON.parse(JSON.stringify(runInNewContext(`(() => {${binding}})()`, {
    message,
    flow: message.flow || [],
    inFlow: !!message.flow?.length,
    imgs: [],
})));

const adaptive = {
    content_type: "application/vnd.microsoft.card.adaptive",
    content: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Build completed" }] },
};
const connector = {
    content_type: "application/vnd.microsoft.teams.card.o365connector",
    content: { title: "Workflow requested" },
};

test("card-only posts show their adaptive or connector attachment instead of the preview", () => {
    for (const card of [adaptive, connector]) {
        assert.deepEqual(parts({ text: "Sent a card", cards: [card] }), [{ card }]);
    }
});

test("post cards follow the message body in attachment order", () => {
    assert.deepEqual(parts({ html: "<p>Build update</p>", cards: [connector, adaptive] }), [
        { html: "<p>Build update</p>", plain: "" }, { card: connector }, { card: adaptive },
    ]);
});

test("unsupported cards keep their preview, and deleted posts keep their tombstone", () => {
    assert.deepEqual(parts({ text: "Sent a card", cards: [{ content_type: "unknown" }] }), [
        { html: "", plain: "Sent a card" },
    ]);
    assert.deepEqual(parts({ deleted: true, cards: [adaptive] }), [{ deleted: true }]);
});
