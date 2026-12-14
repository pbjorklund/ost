---
id: TASK-0741
title: >-
  New event's Scheduler as Teams 26334: timeline, attendee and room rows, Time
  suggestions and the legend
status: To Do
assignee: []
created_date: '2026-12-12T07:10:00Z'
labels:
  - calendar
  - event-form
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Scheduler (on the New event window's time line) turns the window into Teams' scheduler: Back, Options ▾ and Save on the toolbar; a row with the date (calendar button), start ▾ "to" end ▾, the time zone globe and the All day switch; a timeline 60 px per hour headed by the day ("Monday, December 14, 2026"), the proposed time as a blue outlined column with handles; rows Availability, Required attendees (picture, name and state: "OST Test 2 / Unavailable" in red), Add required attendee, Optional attendees, Add optional attendee, Rooms, Add a room; suggested times as dashed columns with a calendar glyph; a floating "Time suggestions ‹ ›" chip; the legend Busy, Tentative, Out of office, Unknown, Working elsewhere, Outside of working hours. OST's Scheduling Assistant tab of its New meeting page differs throughout. Depends on the New event window task. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Scheduler opens Teams' scheduler from the New event window and Back returns to the form
- [ ] #2 Attendee and room rows, availability bars, suggestion columns and the legend as Teams
- [ ] #3 Picking a time in the scheduler changes the event as in Teams
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
