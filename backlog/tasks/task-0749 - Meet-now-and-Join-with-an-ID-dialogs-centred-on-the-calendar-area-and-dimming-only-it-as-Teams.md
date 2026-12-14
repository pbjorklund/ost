---
id: TASK-0749
title: >-
  Meet now and Join with an ID dialogs centred on the calendar area and dimming
  only it, as Teams
status: To Do
assignee: []
created_date: '2026-12-12T07:12:00Z'
labels:
  - calendar
  - meet-now
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's "Start a meeting now" is 600 x 218 (radius 8, padding 24) centred on the calendar area, at (534, 293) of the window: title 20/600, Meeting name label at +73, the field 548 x 30 at +100, Start meeting 139 x 32 and Get a link to share 167 x 32 at +151. Only the calendar area is dimmed; Teams' title bar and app bar stay as they are. OST's is 600 x 207, centred on the whole window (500, 286), and dims the whole window. OST's Join with an ID dialog does the same; Teams' is still to be measured (next live session). Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Meet now's dialog has Teams' size and place and dims only the calendar area
- [ ] #2 Join with an ID's dialog matches Teams' (measure it first)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
