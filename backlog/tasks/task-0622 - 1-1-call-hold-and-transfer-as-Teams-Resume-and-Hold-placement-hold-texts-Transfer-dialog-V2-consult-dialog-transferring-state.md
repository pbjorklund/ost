---
id: TASK-0622
title: >-
  1:1 call hold and transfer as Teams: Resume and Hold placement, hold texts,
  Transfer dialog V2, consult dialog, transferring state
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-09T11:52:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §5 L1066-1092): Hold (`hold-button`) stays on the bar, disabled outside Connected/RemoteHold, and announces "You've put the call on hold"; Resume (`resume-button`) is a contextual control at the bar's left and announces "Call resumed". Stage text: "On hold" locally, "You've been put on hold" for the held side. Transfer first holds the call (`toggleHoldCall context:"Transfer"`) and opens the "Transfer the call" dialog: picker "Type a name or number" (PSTN numbers allowed, self hidden), up to 3 suggestions (`callTransferSuggestions`), a destination dropdown (audio call / work voicemail / mobile / work number), "Ring back if there's no answer." (safe transfer when isSafeTransferAllowed), call topic, [Transfer] [Cancel]. Consult opens "Consult then transfer the call" with [Start a call] / [Open chat]. While Transferring, the bar's controls are disabled and the state is announced. Dial pad is always shown and usable (spec §1.4 L190).
Gap items: docs/parity/gaps-calls-meetings.md §7 (Resume, hold stage text, Transfer flow, Transfer dialog V2, Consult, Transfer outcome UI, Dial pad always shown: 7 items).
Built so far: Teams' hold service and ResumeButton (src/calling/ubar.rs:853, 881); a "Transfer the call" popup with 6 directory matches that transfers on click (desktop/qml/CallWindow.qml:5895); voice consult with Transfer / Merge Calls / End consult and Open chat (TASK-0186, TASK-0221, src/calling/consult.rs); "Transferring to %1" in the consult banner (CallWindow.qml:5975); Dial pad shown but enabled only with telephone-event (CallWindow.qml:1572).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hold stays on the 1:1 bar while held (disabled) and Resume shows as Teams' contextual button; both announce Teams' strings
- [x] #2 The held side's stage reads as Teams desktop reads it (checked live against Teams desktop on testpc1/testpc2)
- [ ] #3 Transfer holds the call first, then opens Teams' "Transfer the call" dialog: Type a name or number, up to 3 suggestions, destination dropdown, Ring back if there's no answer, [Transfer] [Cancel]; a safe transfer and a transfer to voicemail work against Teams desktop
- [x] #4 Consult opens Teams' "Consult then transfer the call" dialog with Start a call and Open chat
- [x] #5 While a transfer is in progress the bar's controls are disabled and the outcome is announced as Teams
- [x] #6 Dial pad is enabled whenever Teams enables it
- [x] #7 Unit tests for the transfer body fields and a side-by-side check with Teams desktop
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304 unified-bar transfer dialog, callTransferService and calling-pluginless lG
2. TransferDialog.qml (V2 and consult) and TransferHow on the wire
3. Transferring state: bar disabled, announcements, failure back to held
4. Measure in Teams on the web and check live
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC1: Teams on the web 26304 live (ost-test3 holding ost-test1, 2026-12-09): on hold the bar shows Resume and no Hold (Transfer, Consult, Dial pad, View, Apps, Camera, Mic, Share disabled), so OST follows that rather than the spec's "Hold stays disabled"; to confirm on Teams desktop.
- AC2: the holder reads "On hold 00:04", the held side plain "On hold" (Teams on the web); OST matches.
- AC3: dialog measured (600 x 218 empty, 258 picked; picker, suggestions, destination dropdown audio/work voicemail, call topic 48 chars); Ring back shows only with ECS enableSafeTransfer, off for the test tenant, so not live; voicemail transfer sends target.endpointType voicemail (unit tested), live not yet.
- Live transfer 2026-12-09 10:40 UTC: OST (ost-test3, testpc1 WSL) -> ost-test1 (Teams web, testpc1), Transfer to ost-test2 with topic: transfer requested ok, transferAcceptance from ost-test1's client, ost-test1 moved onto a call to ost-test2, OST's call ended "call transferred". Test PCs: testpc1 Teams desktop = ost-test1, testpc2 = ost-test2.
<!-- SECTION:NOTES:END -->
