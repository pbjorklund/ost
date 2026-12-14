---
id: TASK-0765
title: Chat list row ··· buttons 24 x 24 at 4, as Teams 26334
status: Done
assignee: []
created_date: '2026-12-12T08:49:00Z'
updated_date: '2026-12-13T17:43:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams' More chat options / More team options button on a hovered row: 24 x 24 at y 4, 8 from the row's right edge (fui-Button, 1 px transparent border, radius 4).
OST: 24 x 23.3 at y 4.3 (ChatList.qml moreButton, teamMore).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Row ··· buttons are 24 x 24 at y 4, 8 from the row's end, as Teams 26334
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 16:56–17:20 UTC, testpc2: an OST build of main plus #481–#485 (int3), run as OST Test 2 with QML_DISABLE_DISK_CACHE=1, read through its item tree in Light, Dark and High contrast (--theme): the hovered/focused row's More chat options button is 24 x 24 at y 4 with its right edge 8 from the row's end (row fill ends at 343, button 311–335), as Teams 26334's More chat options.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat list rows' ··· buttons (chat, community, team, link rows) are 24 x 24 at y 4 (14 on two-line rows), 8 from the row's end, as Teams 26334; they were 24 x 23.3 at 4.3. Checked live in OST against Teams desktop on testpc2.
<!-- SECTION:FINAL_SUMMARY:END -->
