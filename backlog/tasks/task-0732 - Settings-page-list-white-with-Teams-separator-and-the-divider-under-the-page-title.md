---
id: TASK-0732
title: >-
  Settings page list white with Teams' separator, and the divider under the page
  title
status: To Do
assignee: []
created_date: '2026-12-12T04:40:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
Teams 26304 Settings: the page list (68..347) is white in Light (#FFFFFF), with a 1 px separator at x 347 (#EAEAEA Light, #454545 Dark, white in High contrast), and a 1 px line under the page title at y 108 across the page (#E0E0E0 Light, #0A0A0A Dark, white in High contrast), at the top of every page as well as scrolled. The Store has the same 1 px line under its 60 px header.
OST: the page list is #F5F5F5 in Light with no separator, and there is no line under the page title or the Store header.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Settings' page list, separator and title line match Teams in Light, Dark and High contrast
- [ ] #2 The Store's header has Teams' line under it
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
