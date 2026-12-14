// WebAuthDialog.qml's view of Qt WebEngine's WebAuthn request
// (desktop/qml/web_auth.mjs; issue #402, TASK-0723).
// `node --test desktop/tests/`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { view, pinProblem, primaryCall } from "../qml/web_auth.mjs";

test("waiting for the key, or for its touch, offers only Cancel", () => {
    // (Discovery: Qt 6.12's request as it starts, before any key answers.)
    for (const s of ["Discovery", "NotStarted", "FinishTokenCollection"]) {
        const v = view(s, null, "");
        assert.equal(v.kind, "key");
        assert.equal(v.primary, "");
        assert.equal(primaryCall(v, "", ""), null);
        assert.equal(v.touch, s === "FinishTokenCollection");
    }
});

test("choosing an account sends the one chosen", () => {
    const v = view("SelectAccount", null, "");
    assert.equal(v.kind, "account");
    assert.deepEqual(primaryCall(v, "ann@contoso.com", ""), ["setSelectedAccount", "ann@contoso.com"]);
    // Nothing chosen yet: nothing to send.
    assert.equal(primaryCall(v, "", ""), null);
});

test("the key's PIN: one field, with Qt's error and the attempts left", () => {
    const v = view("CollectPin", { reason: "Challenge", error: "WrongPin", minPinLength: 4, remainingAttempts: 3 }, "");
    assert.equal(v.kind, "pin");
    assert.equal(v.pin, "challenge");
    assert.equal(v.error, "WrongPin");
    assert.equal(v.attempts, 3);
    assert.equal(pinProblem(v, "123", ""), "short");
    assert.equal(pinProblem(v, "1234", "anything"), "");
    assert.deepEqual(primaryCall(v, "", "1234"), ["setPin", "1234"]);
    // No error yet.
    assert.equal(view("CollectPin", { reason: "Challenge", error: "NoError", minPinLength: 4, remainingAttempts: 8 }, "").error, "");
});

test("a new PIN (set or change) is confirmed and at least the key's minimum", () => {
    for (const reason of ["Set", "Change"]) {
        const v = view("CollectPin", { reason, error: "NoError", minPinLength: 6, remainingAttempts: -1 }, "");
        assert.equal(v.pin, "new");
        assert.equal(v.reason, reason);
        assert.equal(v.minLength, 6);
        assert.equal(pinProblem(v, "12345", "12345"), "short");
        assert.equal(pinProblem(v, "123456", "123457"), "mismatch");
        assert.equal(pinProblem(v, "123456", "123456"), "");
    }
    // Lengths count characters, not UTF-16 units.
    const v = view("CollectPin", { reason: "Set", error: "NoError", minPinLength: 4, remainingAttempts: -1 }, "");
    assert.equal(pinProblem(v, "😀😀😀", "😀😀😀"), "short");
    // Without a minimum from the key: FIDO's 4.
    assert.equal(view("CollectPin", { reason: "Set", error: "NoError", minPinLength: 0 }, "").minLength, 4);
});

test("a failure offers Try again, except a PIN locked for good", () => {
    const t = view("RequestFailed", null, "Timeout");
    assert.equal(t.kind, "failed");
    assert.equal(t.failure, "Timeout");
    assert.equal(t.retry, true);
    assert.deepEqual(primaryCall(t, "", ""), ["retry", undefined]);
    const h = view("RequestFailed", null, "HardPinBlock");
    assert.equal(h.retry, false);
    assert.equal(primaryCall(h, "", ""), null);
});

test("a request that's over shows nothing", () => {
    assert.equal(view("Cancelled", null, ""), null);
    assert.equal(view("Completed", null, ""), null);
});
