---
id: TASK-0748
title: >-
  Calendar toolbar as Teams 26334: button widths, the view's icon and the line
  under it
status: To Do
assignee: []
created_date: '2026-12-12T07:12:00Z'
labels:
  - calendar
  - toolbar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 (x in the 1600 px window): the view button 103 x 32 from 1024 with the view's own glyph (week columns for Week, the day and month glyphs for Day and Month; its text 1064-1095), Filter applied 151 x 32 at 1127-1277 (1 px #BDBDBD border), ... 32 at 1278, a divider, Meet now 116 x 32 from 1326 (glyph 1341-1356, text 1366-1427) and its ▾ 24, New 1470-1564 (95, #5B5FC7) and its ▾ 1566-1589. OST: the view button with a plain calendar square (glyph 1077-1088, text 1099-1128), Filter applied 1165-1302 (138), ... at 1318-1329, Meet now text 1389-1448, New 1492-1561 (70) and ▾ 1565-1586 (22). The line under the toolbar is #D1D1D1 in Teams, #EBEBEB in OST. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The toolbar's buttons have Teams' widths and places at 1600 px and at narrower windows
- [ ] #2 The view button shows the current view's glyph as Teams
- [ ] #3 The line under the toolbar is Teams' colour
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
