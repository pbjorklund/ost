---
id: TASK-0785
title: >-
  Chat view overlaps from Randys 2026-12-13 screenshot: the empty-chat
  placeholder over an open chat, event text past the pane, the compose box gone
  after a cancelled call
status: In Progress
assignee:
  - '@compose-agent'
created_date: '2026-12-13T20:41:00Z'
updated_date: '2026-12-13T23:57:00Z'
labels:
  - parity
  - desktop
  - chat
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Randy saw OST draw parts of the chat view over each other (linuxlt, 2026-12-13 12:38 PT, the TASK-0492 agent build of main ac981c10). From his screenshot, in a chat whose messages were on show:
1. "Select a chat to start messaging", the empty view text, is drawn over the message list (over "OST Test 1 started recording.").
2. A recording-saved event row ("Recording has been saved to OST Test 1s OneDrive and will expire in 119 days. Remove expiration") runs past the panes right edge instead of wrapping.
3. The compose box is missing and the header with it; at the bottom a red status bar says "Call cancelled".
4. The hover reaction bar over the last bubble: its place is to be checked against Teams.

Causes found in the code: (1) and (3) the conversation treats an open chat whose name is empty as no chat (the header, the compose box and the placeholder go by chatName, the message list doesnt); a chat opened without its name (a toast, a call, a link) shows its messages under the placeholder, with no header or compose box. (2) the event rows text is as wide as the row less its margins, not less the time in front of it. (3) also: hanging up an outgoing call while it rings shows the cancellation as an error in the status bar (Teams shows none).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The empty view text shows only when no chat is open, never over a chat; a chat opened without its name takes its name from the chat list, with its header and compose box
- [x] #2 Event rows (calls, recordings, members...) wrap within the pane at every width, their text beside the time as Teams
- [x] #3 Hanging up a ringing outgoing call shows no error; the chat keeps its compose box
- [x] #4 The hover reaction bar over a bubble is where Teams desktop puts it (checked live)
- [x] #5 An automated overlap check (text over text, text past its pane, text covered) runs over the chat view and fails on the old code for (1) and (2)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built (2026-12-13): Conversation chatOpen gates the empty view and the lists; select_chat fills a missing name from the chat list (listed_chat_name, unit test); event rows wrap beside their time; a call withdrawn while it rang shows no error (call_was_cancelled, unit test).
- Overlap check: desktop/qml/overlap_check.mjs with desktop/tests/overlap_check.test.mjs (Randy's two cases, failing on the old layout); --chat-overlap-test (ChatOverlapTest.qml) runs it live.
- Live, testpc2 as OST Test Room, 20:49-21:01 UTC (main's code from 16:45 UTC with this QML applied): before, a chat opened without its name showed the empty view's text and no header or compose box, and a recording row at an 820 px window ran to x 853 in the 820 window; after, no empty view text and the row wraps beside its time. Sweep of a group chat and a meeting chat at 1008/1184/1384/1600 x 650/712/900 in Light, Dark and High contrast: 72 combinations, 0 findings.
- Still open: AC #4 (the hover reaction bar against Teams) and the header/compose box after a nameless open (Rust half) live on a build of this branch; a 1:1 and a channel, which the room account doesn't have (22:50 window on test2).

- Built so far (2026-12-13 22:30 UTC, PR #534 at 5e4eb321, CI and Codex clean): ACs #1-#3 and #5 are built and tested (unit tests, the overlap check's node tests, the live sweep above). Still open, for the 22:50 UTC window on test2:
  - AC #4: the hover reaction bar's place against Teams desktop.
  - AC #1 live on a build of this branch: a one-on-one chat and a channel opened without their names show their header and compose box (the Rust half; checked so far by unit tests).
  - The one-on-one and channel sweep, which the room account couldn't do.

- AC #4, the hover reaction bar, checked live 2026-12-13 22:55 UTC on testpc2 (Teams desktop 26334, DPR 1, the newest message in the one-on-one with OST Test 3 at a 1600 x 852 window; OST hovered with the real pointer through wslpoint.sh, Teams through its page). Teams' bar sits with its right edge on the bubble's right edge and its bottom on the bubble's top; OST's does too, within 0.5 px. The buttons sit at the same offsets (7, 39, 71, 103, More reactions 135, divider 167, action 175, More 207).
- Two 1 px differences, fixed in #544: Teams' bar is 246 wide with 7 px after the last button and every button 32 x 32; OST's was 245 wide, 6 px after, its reaction and action buttons 32 x 31 (the November measurement at DPR 1.5). OST's new 246 x 32 gets re-measured live in the next locked session.
<!-- SECTION:NOTES:END -->
