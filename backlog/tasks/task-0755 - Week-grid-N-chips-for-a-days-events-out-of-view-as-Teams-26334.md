---
id: TASK-0755
title: 'Week grid: +N chips for a day''s events out of view, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-12T08:17:00Z'
labels:
  - calendar
  - week-view
  - day-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 marks a day's events above or below the visible hours with a chip at the top or the foot of that day's column: "+1" / "+2" (aria "+1 more event", "+2 more events"), 55 x 24, radius 4, #F0F0F0, 12/400 #424242, flush with the column's right edge and the grid's edge (Dec 6-12 scrolled to 12-8 AM: chips at y 780 in Tue, Wed, Thu and Sat, the grid ending at 804; scrolled to the afternoon of Dec 13-19: one at the top, y 116-139). OST has none. Measured 2026-12-12 07:59-08:13 UTC (2026-12-12 23:59-00:13 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852 (the calendar frame 1532 x 804 at 68, 48; x and y below in the frame unless marked), with OST Test 3's invitations "OST audit invite ..." on Dec 15-18; OST fix build 8bf3472d in testpc2 WSL as ost-test2. Screenshots t2_* (Teams) kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A day with events above or below the visible hours shows Teams' +N chip at the top or the foot of its column
- [ ] #2 Clicking it does what Teams' does (check: scrolls to them or opens the day)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
