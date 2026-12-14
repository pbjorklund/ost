---
id: TASK-0800
title: >-
  Week view: an all-day bar that runs past the view ends in its end date, as
  Teams 26334 (Dec 21 ›)
status: To Do
assignee: []
created_date: '2026-12-14T03:26:00Z'
labels:
  - calendar
  - all-day
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An all-day or multi-day bar in the Week view's all-day strip that runs past the last day shown ends in its end date and a chevron in Teams 26334: "OST audit dense across weeks" (Fri Dec 18 16:00 to Mon Dec 21 10:00) reads "Dec 21 ›" at its right end. That's a DIV 37 x 15 at the bar's end, 11 px/400, #323232 in Light. Its accessible name is "OST audit dense across weeks, 4:00 PM Friday, December 18, 2026 to 10:00 AM Monday…". OST's bar just runs to the strip's end. Measured on Teams desktop 26334 on testpc2 as OST Test 2, 1600 x 852, Week view of Dec 13-19, Light (and in the Dark capture), 2026-12-14 03:10-03:25 UTC (2026-12-13 19:10-19:25 PT); OST's matching capture is from current main at 1008x650 and 1600x900 (2026-12-13 20:47-20:55 UTC). The test events are the "OST audit dense …" set on test2's calendar, deleted afterwards. Check also whether a bar that started before the first day shown begins with its start date and a chevron.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A bar that runs past the last day shown ends in its end date and a chevron, with Teams' size, font and colour
- [ ] #2 One that starts before the first day shown is checked against Teams too
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
