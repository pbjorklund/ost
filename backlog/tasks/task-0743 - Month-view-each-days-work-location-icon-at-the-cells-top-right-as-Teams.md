---
id: TASK-0743
title: 'Month view: each day''s work location icon at the cell''s top right as Teams'
status: To Do
assignee: []
created_date: '2026-12-12T07:10:00Z'
labels:
  - calendar
  - month-view
  - work-plan
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's month view shows each day's work location in the cell's top right, level with the date (Mon Nov 30's at x 645-657, y 148-161 in a cell 486-668): the same glyphs as the week's day headers (home, building, no location), #5B5FC7 from today on and grey (#9F9F9F-#ADADAD) on past days. OST's month cells have none. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Month cells show the day's work location glyph where Teams does, past days in grey
- [ ] #2 Hover and click behave as Teams' (check whether the month icon opens the work plan card as the week's does)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
