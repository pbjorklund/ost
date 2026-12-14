---
id: TASK-0745
title: >-
  All-day row as Teams 26334: none without all-day events, 21 px per row with
  one
status: To Do
assignee: []
created_date: '2026-12-12T07:11:00Z'
labels:
  - calendar
  - week-view
  - day-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334: under the day headers (their line at y 162) the all-day row is 21 px (163-183, line at 184) when the range has an all-day event: the tile 18 px tall (165-182), 2 px in from the column's left and 12 from its right. With no all-day events there is no row. Then a 13 px band (#FAFAFA) ends in a #949494 line over the grid. OST's all-day row is always 40 px (164-203, line at 204), then a 14 px band ending in #D1D1D1 (219), so OST's grid starts 20 px lower in Week and 42 px lower in a Day without all-day events (Teams' grid from 178, OST's from 220). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The all-day row is 21 px per row when there are all-day events and absent when there are none, as Teams
- [ ] #2 The band under it and its line as Teams (#949494 in Light)
- [ ] #3 The grid starts where Teams' does in Day, Work week and Week
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
