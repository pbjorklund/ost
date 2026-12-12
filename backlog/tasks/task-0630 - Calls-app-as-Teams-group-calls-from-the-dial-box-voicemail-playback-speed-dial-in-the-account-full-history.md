---
id: TASK-0630
title: >-
  Calls app as Teams: group calls from the dial box, voicemail playback, speed
  dial in the account, full history
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T13:53:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Calls app (docs/parity/calls.md §1-2, §5, §9-11; docs/spec/calls-history.md): the dial picker can take several people or numbers to start a group call (verify on Teams 26304); the History Voicemail filter lists voicemails, and a voicemail's details pane has the transcript, playback (play/pause, scrub, speed) and Call back; speed dial is kept in the account (verify where); history keeps 3,000 records or 6 months.
Gap items: docs/parity/gaps-calls-meetings.md §19 (4 items: group call from the dial box, voicemail, speed dial storage, history limits).
Built so far: dial pane picks one person (desktop/qml/CallsDialPane.qml:52; TASK-0354), Voicemail filter that always shows nothing (desktop/qml/CallsView.qml:77, 89; TASK-0355), greeting recording (TASK-0152), speed dial in a local setting (CallsView.qml:113), history read 1000 log messages (desktop/src/backend.rs:5247, src/api/chat.rs:3784).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking several people (or numbers) in the dial box starts a group call when Teams does, checked side by side
- [x] #2 Voicemails show in History (All and Voicemail filter) with Teams' row text; the details pane plays the voicemail (play/pause, scrub, speed) and shows its transcript as Teams
- [x] #3 Speed dial is read and saved where Teams keeps it, so Teams desktop and OST show the same list
- [x] #4 Calls history shows as many records as Teams (3,000 / 6 months)
- [ ] #5 Tests cover the voicemail parsing and the speed dial service; live comparison with Teams desktop on testpc
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Recap / View summary and the line picker (CallsView.qml:261-273)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Call history service with voicemails and ECS item limits
2. Voicemail card (play/pause, position, speed, transcript) as Teams
3. Speed dial on the contacts' Favorites tag
4. Dial box chips and a group call as Teams sends it (captured on the wire)
5. AC6: row menu Recap / View summary and the line picker after reading Teams
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Dial box (Teams on the web, ost-test3, 2026-12-09): OST Test 1 + OST Test 2 as chips; Call sent one POST epconv groupCall on the existing chat of exactly those three, participants.to both. OST: CallsDialPane chips, callBackend.callPeople -> picked_conversation -> GroupCallKind::Ring.
- Voicemail: History loads 100 (ECS callHistoryItemLimits.personal for ost-test3), Voicemail filter lists the 2 in range, Details plays the 45 s mp3; card geometry matches Teams on the web.

- AC6 (Teams 26304 287061 history row, read 2026-12-09): "View summary" (data-is-pa-summary-button, small subtle) shows on a hovered row when the call was handled by the Personal Attendant (ECS enablePersonalAttendant and the row's attendant data) or, with Copilot (isCopilotEnabled / isCopilotRecapModeEnabled), when it has a transcript. Details' recap area (187223) has View recap / Recording / Transcript buttons only for calls with recordings. The line picker is the row's split Call button (si): only with a delegator you may call for (makeCalls), on-behalf-of users, or more than one multi-line number. None of these exist for the test accounts (no Copilot licence, no PA, no delegations, no phone numbers: TASK-0354), so Teams shows neither for them and neither does OST; building them needs those features in the tenant.
<!-- SECTION:NOTES:END -->
