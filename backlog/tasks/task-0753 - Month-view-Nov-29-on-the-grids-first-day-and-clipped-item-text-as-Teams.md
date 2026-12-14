---
id: TASK-0753
title: 'Month view: Nov 29 on the grid''s first day and clipped item text, as Teams'
status: To Do
assignee: []
created_date: '2026-12-12T07:14:00Z'
labels:
  - calendar
  - month-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 labels the month grid's first cell with its month ("Nov 29") as well as each 1st; OST shows "29". Teams' month items clip their text at the item's edge (text-overflow clip: "10:30 AM OST audit overlap E"); OST ends them with an ellipsis. Items: 24 px tall, 26 apart, 175 wide, radius 4, 12 px, the time 400 and the title 600 (#191919). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The grid's first cell shows its month as Teams
- [ ] #2 Month items clip their text as Teams
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
