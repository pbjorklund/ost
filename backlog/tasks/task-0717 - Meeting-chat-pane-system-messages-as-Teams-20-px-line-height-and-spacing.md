---
id: TASK-0717
title: 'Meeting chat pane system messages as Teams: 20 px line height and spacing'
status: To Do
assignee: []
created_date: '2026-12-12T01:06:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane Teams' system messages (joined, named the meeting, chat turned on, meeting started) wrap with a 20 px line height and start at y 395 in a 712 px window; OST's wrap at 16 px and start at y 414, so a wrapped line sits 4 px tighter and the block 19 px lower. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 System messages in the meeting chat pane use Teams' 20 px line height and row spacing
- [ ] #2 The block's position matches Teams' at the same pane size
<!-- AC:END -->
