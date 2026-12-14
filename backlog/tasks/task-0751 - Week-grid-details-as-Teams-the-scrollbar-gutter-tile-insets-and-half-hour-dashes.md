---
id: TASK-0751
title: >-
  Week grid details as Teams: the scrollbar gutter, tile insets and half-hour
  dashes
status: To Do
assignee: []
created_date: '2026-12-12T07:13:00Z'
labels:
  - calendar
  - week-view
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's grid stops at x 1581, leaving the scrollbar's 19 px gutter, so its columns are 175.7 wide (Mon 528-702); OST's run to the window's edge (178.1; Mon 530-708). Teams' timed tile starts 2 px under its hour line (282 under 279) and ends 2 above the next (357, line 359); OST's starts 1 under (337 under 335) and ends 3 above. Teams' half-hour line is dashed 3 on 2 off (#EBEBEB); OST's 3 on 3 off. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The grid keeps Teams' scrollbar gutter and column widths
- [ ] #2 Tiles sit 2 px under the hour line and the half-hour dashes are Teams'
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
