---
id: TASK-0752
title: 'Date picker: the selected week framed as Teams, and My calendars ticked'
status: To Do
assignee: []
created_date: '2026-12-12T07:13:00Z'
labels:
  - calendar
  - date-picker
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 draws the selected week (or day) in the left date picker as #DCE0FA with a 1 px #5B5FC7 frame (x 92-287, y 231-258); OST fills it #DCE0FA without the frame. My calendars: Teams shows a ticked box (all shown; the button reads Deselect all calendars); OST shows a filled square (mixed) for the same account. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The selected week and day have Teams' frame
- [ ] #2 My calendars' box is ticked when Teams' is
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
