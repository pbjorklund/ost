---
id: TASK-0761
title: Chat list pane colour in Dark as Teams 26334 (#121212)
status: To Do
assignee: []
created_date: '2026-12-12T08:47:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams Dark: the chat list pane's pixels are #121212 (its translucent fill over the #0A0A0A Mica backdrop); the app bar and title bar #0A0A0A and the conversation #1F1F1F match OST.
OST Dark: the list pane is theme.pane #1A1A1A (Light #F5F5F5 and High contrast #000000 already match).

theme.pane is every list pane's colour; check whether Teams' other mid-nav panes (Activity, Calendar's, Calls) use the same #121212 before changing the token, else give the chat list its own.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The chat list pane is #121212 in Dark, as Teams 26334 (pixel-checked on both sides)
- [ ] #2 Other panes that share theme.pane are checked against Teams and only changed where Teams shows #121212 too
<!-- AC:END -->
