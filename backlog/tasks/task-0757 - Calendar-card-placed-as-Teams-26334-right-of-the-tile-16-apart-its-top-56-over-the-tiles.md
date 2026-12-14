---
id: TASK-0757
title: >-
  Calendar card placed as Teams 26334: right of the tile, 16 apart, its top 56
  over the tile's
status: To Do
assignee: []
created_date: '2026-12-12T08:17:00Z'
labels:
  - calendar
  - card
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 opens an event's card to the right of its tile, 16 px from the tile's right edge, and to its left (16 px) only when it doesn't fit; the card's top is 56 above the tile's, kept 28 clear of the calendar's foot (tiles at frame x 637, 813, 989, 1165: cards at 882, 990 right of them, at 652 and 760 left of the Thursday and Friday tiles; a 292 tall card for a tile at y 612 moved up to 484). OST puts it on the left first, 8 px from the tile, its top 8 above the tile's. Measured 2026-12-12 07:59-08:13 UTC (2026-12-12 23:59-00:13 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852 (the calendar frame 1532 x 804 at 68, 48; x and y below in the frame unless marked), with OST Test 3's invitations "OST audit invite ..." on Dec 15-18; OST fix build 8bf3472d in testpc2 WSL as ost-test2. Screenshots t2_* (Teams) kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card opens right of its tile, 16 apart, or left when it doesn't fit, as Teams
- [ ] #2 Its top is 56 over the tile's, kept 28 clear of the calendar's foot (check the top too)
- [ ] #3 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
