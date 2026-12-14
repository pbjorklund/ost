// WebAuthDialog.qml's view of a WebAuthn request (Qt WebEngine's
// QWebEngineWebAuthUxRequest, which Qt shows no dialog for; issue #402,
// TASK-0723). Tested by desktop/tests/web_auth.test.mjs.
//
// Qt's request moves through its states (WebAuthUxState). Qt 6.12 and
// later hand it over as it starts, in Discovery, before any key answers
// (QTBUG-145876); earlier ones only once a key does, or it fails (a
// timeout). It waits on the dialog in three of them: SelectAccount (setSelectedAccount), CollectPin
// (setPin) and RequestFailed (retry). Cancel (cancel()) works in every
// state but the last two, and lets the page go on without the key (as
// Microsoft's sign-in does, with its other ways to sign in).

/// What the dialog shows for a request in `state` (a WebAuthUxState name):
/// `kind` (the layout: "key", "account", "pin" or "failed"), `touch` (the
/// key is in and only needs touching again), `pin` ("challenge" for the
/// key's PIN, "new" for a PIN to set or change, with a confirmation),
/// `reason` (the PinEntryReason name), `error` (a PinEntryError name, or
/// "" for none),
/// `attempts`, `minLength`, `failure` (a RequestFailureReason name), `retry`
/// (Try again offered) and `primary` (the action besides Cancel: "",
/// "account", "pin" or "retry"). `null` when there's nothing to show
/// (Cancelled, Completed).
export function view(state, pinRequest, failureReason) {
    switch (state) {
        case "Discovery":
        case "NotStarted":
        case "FinishTokenCollection": {
            const v = base("key", "");
            v.touch = state === "FinishTokenCollection";
            return v;
        }
        case "SelectAccount":
            return base("account", "account");
        case "CollectPin": {
            const p = pinRequest || {};
            const v = base("pin", "pin");
            v.reason = p.reason || "Challenge";
            v.pin = v.reason === "Challenge" ? "challenge" : "new";
            v.error = p.error && p.error !== "NoError" ? p.error : "";
            v.attempts = typeof p.remainingAttempts === "number" ? p.remainingAttempts : -1;
            v.minLength = typeof p.minPinLength === "number" && p.minPinLength > 0 ? p.minPinLength : 4;
            return v;
        }
        case "RequestFailed": {
            const v = base("failed", "");
            v.failure = failureReason || "";
            // A key whose PIN is locked for good has to be reset first;
            // anything else can be tried again (another key, the key put
            // back, more time).
            v.retry = v.failure !== "HardPinBlock";
            v.primary = v.retry ? "retry" : "";
            return v;
        }
        default:
            return null;
    }
}

function base(kind, primary) {
    return { kind, primary, touch: false, pin: "", reason: "", error: "", attempts: -1, minLength: 4, failure: "", retry: false };
}

/// Whether `pin` (and `confirm`, for a new PIN) can be sent for `v`:
/// "" when it can, else what's wrong ("short" or "mismatch"). Qt's request
/// checks the PIN itself too and answers with its error.
export function pinProblem(v, pin, confirm) {
    if ([...pin].length < v.minLength) {
        return "short";
    }
    if (v.pin === "new" && pin !== confirm) {
        return "mismatch";
    }
    return "";
}

/// The calls the dialog's primary action makes on the request, as
/// [method, argument]: setSelectedAccount(name), setPin(pin) or retry().
export function primaryCall(v, account, pin) {
    switch (v && v.primary) {
        case "account":
            return account ? ["setSelectedAccount", account] : null;
        case "pin":
            return ["setPin", pin];
        case "retry":
            return ["retry", undefined];
        default:
            return null;
    }
}
