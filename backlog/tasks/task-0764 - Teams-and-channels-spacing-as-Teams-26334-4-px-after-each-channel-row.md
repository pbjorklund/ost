---
id: TASK-0764
title: 'Teams and channels spacing as Teams 26334: 4 px after each channel row'
status: To Do
assignee: []
created_date: '2026-12-12T08:48:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams (Light, Chats pill off): OST Test Team's row 32 tall at 623, General (28) at 655, See all channels (28) at 687, See all your teams at 719: 4 px after each level-3 row (Secure Coast Network Solutions: 32 + General 28 + 4 = 64). Team rows 32, channel rows 28, names at 64 from the list's edge, as OST.
OST: TeamRows puts its header (32), channel rows (28 each) and See all channels (28) back to back with no gaps, so a team with n rows is 4n shorter than Teams'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under an open team, each channel row and See all channels is followed by Teams' 4 px (checked on a team with at least two channels)
- [ ] #2 Compared side by side with Teams desktop 26334 on testpc2
<!-- AC:END -->
