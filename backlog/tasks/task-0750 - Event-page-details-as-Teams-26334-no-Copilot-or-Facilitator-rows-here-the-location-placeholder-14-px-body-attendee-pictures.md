---
id: TASK-0750
title: >-
  Event page details as Teams 26334: no Copilot or Facilitator rows here, the
  location placeholder, 14 px body, attendee pictures
status: To Do
assignee: []
created_date: '2026-12-12T07:13:00Z'
labels:
  - calendar
  - event-page
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For the same meeting Teams 26334's page has no "If conflicts arise, let Copilot reschedule this event. Acceptable times ▾" row and no "Facilitator is off for this meeting. Turn on" line; OST shows both (find what decides them in Teams before removing). Teams' location row reads "Add a room or location" (14 px #616161) where OST's is blank. Teams draws the body at 14 px on 20 px lines; OST at about 11 px on 15 px lines. Teams shows OST Test 3's and OST Test 2's photos in the attendee chip and the Tracking pane; OST shows initials (O3, O2). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The page shows the Copilot and Facilitator rows only when Teams does
- [ ] #2 The location placeholder, the body's size and line height, and the attendees' pictures as Teams
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
