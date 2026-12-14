---
id: TASK-0723
title: >-
  Sign-in: handle WebAuthn (passkey and security key) requests in the embedded
  sign-in (#402)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T01:57:00Z'
updated_date: '2026-12-13T18:07:00Z'
labels: []
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #402: embedded Entra passkey sign-in stalls at the passkey prompt. SignIn.qml does not handle Qt WebEngine's WebAuthn requests (webAuthUxRequested) and Qt has no default dialog, so the request waits with nothing on screen. Handle the request in OST's own dialog (no script injected into Microsoft's page), so a security key works and Cancel lets the page fall back to its other sign-in options.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A WebAuthn request on the sign-in page opens an OST-styled dialog for each state Qt exposes (QWebEngineWebAuthUxRequest): choose an account, enter a PIN (set, change or challenge, with the error and remaining attempts), touch the key, and failure (with Retry where it applies)
- [x] #2 Cancel cancels the request so Microsoft's page can offer its other sign-in options; the dialog closes when the request completes or the page cancels it
- [x] #3 No script is injected into Microsoft's page for this
- [x] #4 Tested against Qt's request API in harness form (each state and the calls it makes), live against a local WebAuthn page, and the test accounts' normal password sign-in still works
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. web_auth.mjs: the request's view per WebAuthUxState (key, account, PIN set/change/challenge with errors and attempts, failure with Retry) and the calls each action makes; node tests.
2. WebAuthDialog.qml in OST's Fluent dialog style (ConfirmDialog): title, text, account radios, PIN fields, error, Cancel plus the primary action; follows request.stateChanged and closes on Completed/Cancelled; Esc and Cancel call request.cancel().
3. SignIn.qml: onWebAuthUxRequested opens it. No script injected.
4. Harness --webauthn-dialog-test: a stand-in with Qt's request API steps through every state, logging what shows and the calls made, with screenshots.
5. Harness --webauthn-live-test: a real Qt request from a local page (http://localhost, navigator.credentials.get) shows the dialog; Cancel rejects the page's promise (NotAllowedError), so the page can fall back.
6. Live: the test accounts' password sign-in still works (under the account locks).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built WebAuthDialog.qml (OST Fluent dialog) on SignIn's onWebAuthUxRequested; web_auth.mjs has the per-state view and calls (node tests).
- --webauthn-dialog-test on testpc2: every state renders over Microsoft's sign-in page; the calls are right (setSelectedAccount, setPin, retry, cancel); a request the page completes closes the dialog without a cancel.
- Password sign-in regression (ost-test2, throwaway profile, OST_NO_KEYRING): email, password, Stay signed in, then "browser sign-in complete" and the Chat view.
- Qt limit: Qt's dialog controller hands the request to the embedder only at its first state after starting (SelectAccount, CollectPin, FinishTokenCollection or RequestFailed; qtwebengine 6.10 setCurrentState -> showWebAuthDialog). With no security key none comes: a local page's navigator.credentials.get got no webAuthUxRequested in 60 s on testpc2 and stayed pending. So this covers hardware security keys; a passkey with no key (the reporter's 1Password case) still waits until the page's own timeout.
- Next (only once confirmed, never guessed): a native OST bar on the sign-in view for Microsoft's passkey step, keyed on its address, whose Cancel navigates back (aborting the request). The "sign-in page" log lines (address without query or fragment) are there to confirm that address with the reporter.

- 2026-12-13 rebase onto main: main now loads Microsoft's page lazily (SignInWeb.qml, TASK-0492), so the dialog and onWebAuthUxRequested moved there. WebAuthDialog imports QtWebEngine, so creating it in SignIn.qml would load Qt WebEngine at start-up.
- Codex (keyboard): every control works without a mouse. Close, Cancel and Continue take Tab focus with Return/Space and a press action; the accounts are a radio group (Tab, Space/Return, Up/Down); initial focus goes to the account, else the primary, else Cancel. --webauthn-dialog-test drives the account step and Try again by keyboard.
- Qt 6.12 fixes the root cause upstream: QTBUG-145876 (qtwebengine 9cbb184662, "Add Discovery state to QWEWebAuthUxRequest flow") hands the request over as it starts, in a new Discovery state (7), so Cancel is there at once. It is not picked to 6.11. The dialog maps 7 to the insert-the-key view. The AppImage gets it with #432's Qt 6.12.1; the Flatpak (KDE 6.11 BaseApp) and older system Qt still hand it over only when a key answers or the request fails. ESTS's WebAuthn timeout is 600000 ms (10 min), after which Qt hands over RequestFailed(Timeout) and this dialog's Cancel returns Microsoft's flow to its other options.
- ESTS research (its own JS): with PrefCredential Fido the Fido view auto-POSTs to login.microsoft.com (urlFidoLogin; the reporter's is /organizations/bridge/fido) before it shows "Other ways to sign in". The ways back are the WebAuthn call failing (NotAllowedError, then ESTS shows Try again and Other ways) or ESTS's own link to /common/resume?ctx=..., whose ctx only the page has. Going back, or a new authorize request, lands on the passkey again, and no authorize parameter skips it. Qt's delegate configures no hybrid (caBLE) discovery, so there are no phone passkeys in Qt WebEngine.
- Randy (2026-12-13): "make it work the same as Teams". The follow-ups are separate PRs: the passkey dialog's "Use a passkey from your browser or password manager" option, and the end-to-end Cancel check.

- Flatpak (2026-12-13): it gets the immediate dialog when its runtime moves to Qt 6.12. Not possible yet: Flathub publishes org.kde.Platform//6.11 and io.qt.qtwebengine.BaseApp//6.11 but no 6.12 of either (dl.flathub.org refs 404). KDE's packaging/flatpak-kde-runtime already has a qt6.12 branch; the BaseApp's newest is branch/6.11. Until then, the Flatpak shows the dialog at Microsoft's 10-minute timeout. A backport of qtwebengine 9cbb184662 to the BaseApp's branch/6.11 would be an outside contribution to Flathub, for Randy to decide.

- Live, 2026-12-13 (testpc2 WSL, an integration build of this head with #425):
  - --webauthn-dialog-test: all 17 steps pass. Discovery (7) shows the insert-key view with the keyboard on Cancel. The keyboard path goes first account, second account, Cancel, Continue, sending setSelectedAccount bo@…. Then a wrong PIN, PIN too short, setPin 4 and 6, mismatched new PIN, Try again focused then retry, a PIN locked for good, cancel, and a request the page completes closing the dialog.
  - Password sign-in through SignInWeb.qml: ost-test3 (under its lock) in a throwaway profile went from Microsoft's page to "browser sign-in complete"; the profile was removed afterwards.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's embedded sign-in now handles Qt WebEngine's WebAuthn requests in its own dialog (no script injected into Microsoft's page).

Changes:
- WebAuthDialog.qml (in the lazily loaded SignInWeb.qml) follows QWebEngineWebAuthUxRequest through every state: Qt 6.12's Discovery and NotStarted (insert the key), touch, choose an account, the key's PIN (challenge, set, change, with Qt's error and the tries left), and failures with Try again. Cancel, Close and Escape cancel the request, so Microsoft's page offers its other ways to sign in.
- Keyboard and screen-reader use: Tab focus, Return and Space, press actions; the accounts are a radio group with Up and Down.
- web_auth.mjs holds the views and calls (node tests). "sign-in page" log lines give each sign-in address without query or fragment.

User impact: a security key works at sign-in. With Qt 6.12 (the AppImage, from #432) a passkey Qt can't reach gets the dialog at once, and its Cancel leads to Microsoft's other options. On Qt 6.10 and 6.11 (the Flatpak, older system Qt) the dialog shows at Microsoft's 10-minute timeout; before this change the page waited forever.

Tests: node tests; --webauthn-dialog-test on testpc2 (all states and calls, the keyboard path); the password sign-in regression as ost-test3.

Follow-ups: TASK-0774 (a passkey from the browser or a password manager) and TASK-0773 (SSO through Microsoft's identity broker).
<!-- SECTION:FINAL_SUMMARY:END -->
