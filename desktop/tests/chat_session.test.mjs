// The chats this run of OST has loaded (desktop/qml/chat_session.mjs,
// TASK-0706). `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import * as S from "../qml/chat_session.mjs";

test("a chat not loaded yet counts as never loaded", () => {
    assert.equal(S.loadedAtOf("19:never@thread.v2"), Infinity);
});

test("only the first load is kept", () => {
    S.noteLoaded("19:a@thread.v2", 1000);
    S.noteLoaded("19:a@thread.v2", 5000);
    assert.equal(S.loadedAtOf("19:a@thread.v2"), 1000);
});

test("no chat id is no chat", () => {
    S.noteLoaded("", 1000);
    assert.equal(S.loadedAtOf(""), Infinity);
});

test("the row's rule: loaded before the hiding time", () => {
    S.noteLoaded("19:b@thread.v2", 2000);
    const hidden = 3000;
    assert.ok(S.loadedAtOf("19:b@thread.v2") < hidden);
    assert.ok(!(S.loadedAtOf("19:c@thread.v2") < hidden));
});
