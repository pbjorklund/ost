---
id: TASK-0685
title: >-
  Settings read before sign-in are read again after signing in (Read receipts
  showed Off)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-11T23:58:00Z'
updated_date: '2026-12-12T01:37:00Z'
labels:
  - desktop
  - settings
  - bug
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
OST started with an expired test1 profile, then signed in through ost-signin: Settings > Chats and channels showed Read receipts Off while the account has them On (Teams shows On). The start-up load had failed ('read receipts setting: Token expired and no refresh token') and nothing loaded it again after the sign-in; calling settingsBackend.loadReadReceipts() afterwards gave true.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After signing in (first sign-in or a token refresh failure), the settings loaded at start (read receipts and the other server-backed settings) load again
- [x] #2 Read receipts shows the account's value after a sign-in from a signed-out start
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: Main.qml asked for the read receipts setting once at start. With an expired profile that request failed ("Token expired and no refresh token"), and nothing asked again after the sign-in, so Settings showed Off while the account has read receipts On.
- Fix: the setting loads with Backend's signed-in start (the overview). That runs at a signed-in start and after a sign-in, so there is still one request at start.
- Live on testpc1 with a fresh, signed-out profile: readReceipts was false; ost-signin signed it in as ost-test1; afterwards [hasCredentials, signedIn, readReceipts] = [true, true, true] with no error. The test profile was signed out and removed.
- The other server-backed Settings values load when Settings opens (Backend.loadSettings), so after a sign-in they are already current.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Read receipts are loaded again after signing in. The setting now loads with Backend's signed-in start (the overview), not once from Main.qml's start, which failed for a signed-out start and left Settings showing Off.

Changes: desktop/src/backend_qobject.rs, desktop/qml/Main.qml.

Checks: live on testpc1 with a fresh profile signed in through ost-signin (readReceipts true afterwards); qmllint_pr_check passes.
<!-- SECTION:FINAL_SUMMARY:END -->
