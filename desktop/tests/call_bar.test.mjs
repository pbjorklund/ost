// The call bar's clock and click protection (TASK-0619).
import { test } from "node:test";
import assert from "node:assert/strict";
import { clock, clickSuppressed, SUPPRESS_MS } from "../qml/call_bar.mjs";

test("the timer pads every field, as Teams' CallDurationIndicator", () => {
    assert.equal(clock(0), "00:00");
    assert.equal(clock(5), "00:05");
    assert.equal(clock(65), "01:05");
    assert.equal(clock(3599), "59:59");
    assert.equal(clock(3600), "01:00:00");
    assert.equal(clock(3600 + 62), "01:01:02");
    assert.equal(clock(10 * 3600 + 5), "10:00:05");
    assert.equal(clock(-3), "00:00");
});

test("a click within 2000 ms of a shift under the pointer is swallowed", () => {
    assert.equal(SUPPRESS_MS, 2000);
    assert.equal(clickSuppressed(true, 1000, 1000 + 1999), true);
    assert.equal(clickSuppressed(true, 1000, 1000 + 2000), false);
    // Not over the bar, or never shifted: clicks go through.
    assert.equal(clickSuppressed(false, 1000, 1500), false);
    assert.equal(clickSuppressed(true, 0, 1500), false);
});
