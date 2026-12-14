---
id: TASK-0746
title: >-
  Overlapping events laid out as Teams: the longer one first when they start
  together
status: To Do
assignee: []
created_date: '2026-12-12T07:11:00Z'
labels:
  - calendar
  - week-view
  - month-view
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Wed Dec 16 had overlap A 10:00-11:00, recurring 10:00-10:30 and overlap B 10:30-11:30. Teams 26334's week: A in the first column (78 x 75 at x 813), recurring in the second (78 x 35) with B under it in the second column (78 x 75 from y 354); its month lists all day, 10 AM overlap A, 10 AM recurring, 10:30 AM overlap B. OST puts recurring in the first column with B under it and A in the second, and lists recurring before A in the month. Teams orders events that start together longer first. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Events starting together are ordered longer first in Day, Work week, Week and Month as Teams
- [ ] #2 A layout unit test covers the Dec 16 case
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
