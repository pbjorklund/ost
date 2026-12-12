// A group chat's audio drop-in as Teams builds it (TASK-0652).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { isPerson, visibleAvatars, ringable, canRing, toRing } from "../qml/audio_dropin.mjs";

const m = (id, name) => ({ id, name });
const ids = list => list.map(x => x.id);

test("the header shows up to 3 avatars, else 1 and a count", () => {
    assert.deepEqual([0, 1, 2, 3, 4, 9].map(visibleAvatars), [0, 1, 2, 3, 1, 1]);
});

test("only people are on the live roster", () => {
    assert.ok(isPerson("8:orgid:a"));
    assert.ok(!isPerson("28:bot"));
    assert.ok(!isPerson(""));
});

test("Ring others to join lists the chat's members not in the call, never you", () => {
    const members = [m("8:orgid:me", "Me"), m("8:orgid:a", "Al"), m("8:orgid:B", "Bea"), m("8:orgid:c", "Cy")];
    const inCall = [{ id: "8:orgid:ME" }, { id: "8:orgid:b" }];
    assert.deepEqual(ids(ringable(members, inCall, "8:orgid:me")), ["8:orgid:a", "8:orgid:c"]);
    // Everyone joined: nobody to ring.
    assert.deepEqual(ringable(members.slice(0, 2), [{ id: "8:orgid:a" }, { id: "8:orgid:me" }], "8:orgid:me"), []);
    assert.deepEqual(ringable(null, null, "x"), []);
});

test("Ring others to join is offered only while you're in the call", () => {
    assert.ok(canRing([{ id: "8:orgid:A" }, { id: "8:orgid:me" }], "8:orgid:ME"));
    assert.ok(!canRing([{ id: "8:orgid:a" }], "8:orgid:me"));
    assert.ok(!canRing([{ id: "8:orgid:a" }], ""));
});

test("Ring rings the ticked members, Ring all everyone listed", () => {
    const listed = [m("8:orgid:a", "Al"), m("8:orgid:c", "Cy")];
    assert.deepEqual(ids(toRing(listed, ["8:orgid:C"], false)), ["8:orgid:c"]);
    assert.deepEqual(ids(toRing(listed, [], false)), []);
    // A ticked member who joined meanwhile is no longer listed.
    assert.deepEqual(ids(toRing(listed, ["8:orgid:z"], false)), []);
    assert.deepEqual(ids(toRing(listed, [], true)), ["8:orgid:a", "8:orgid:c"]);
});
