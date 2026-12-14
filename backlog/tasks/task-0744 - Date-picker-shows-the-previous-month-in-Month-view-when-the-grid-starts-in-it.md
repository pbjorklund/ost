---
id: TASK-0744
title: Date picker shows the previous month in Month view when the grid starts in it
status: To Do
assignee: []
created_date: '2026-12-12T07:11:00Z'
labels:
  - calendar
  - month-view
  - date-picker
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Switching to Month for December 2026 (grid from Sun Nov 29) leaves the left date picker on "November 2026" with no selection, while the grid is December's; Teams shows "December 2026" with today's circle and the selected day framed. In CalendarView's onViewChanged, startFor() sets focusMonth and start while monthView (a binding on view) still reads false, so viewMonth() takes start's month (Nov 29, November) and nothing recomputes it afterwards. Seen through the harness's view switches (--cal-week and --cal-test); the view menu sets view the same way. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Month view's date picker shows the viewed month when the grid starts in the previous month
- [ ] #2 A harness or unit check covers December 2026 (grid from Nov 29)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
