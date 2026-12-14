import { test } from "node:test";
import assert from "node:assert/strict";
import { barFold } from "../qml/command_bar.mjs";

// The event page's bar for your Teams meeting at OST's window widths
// (main, 2026-12-13): its items need 705 px; Print, Apps with its divider,
// Private, Categories, Reminder, Busy with a divider, Duplicate, Share with
// a divider fold in that order.
const steps = [36, 40.67, 51, 51, 51, 93.67, 36, 55.67];

test("nothing folds when the bar fits", () => {
    assert.equal(barFold(705, 860, steps), 0);
    assert.equal(barFold(705, 705, steps), 0);
});

test("the last items fold first, as many as it takes", () => {
    // 1008 px wide: 666 px of room (the "…" kept at the end).
    assert.equal(barFold(705, 666, steps), 1 + 1);   // 705 - 36 = 669 > 666, - 40.67 fits
    // 800 px (OST's narrowest): 458.
    assert.equal(barFold(705, 458, steps), 6);       // 705 - 36 - 40.67 - 51 - 51 - 51 = 475.33 > 458: Busy too
});

test("a step of 0 (an item not shown) frees nothing; it stops at the last", () => {
    assert.equal(barFold(705, 700, [0, 10]), 2);
    assert.equal(barFold(2000, 10, steps), steps.length);
});
