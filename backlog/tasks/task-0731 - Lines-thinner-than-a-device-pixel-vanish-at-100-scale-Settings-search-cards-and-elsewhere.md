---
id: TASK-0731
title: >-
  Lines thinner than a device pixel vanish at 100 % scale (Settings, search
  cards and elsewhere)
status: To Do
assignee: []
created_date: '2026-12-12T04:40:00Z'
labels:
  - parity
  - desktop
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
OST draws most hairlines as filled Rectangles 0.67 tall (194 in desktop/qml on main), measured on winpc at 150 % where 0.67 is one device pixel. At 1x a 0.67 rectangle at a y whose fraction lies between .5 and .83 covers no pixel centre and is not drawn: on Settings ▸ App permissions only one of the fifteen row dividers showed, and the divider under each search message card's header was missing. Teams at 100 % draws these as 1 px lines (#F0F0F0 between app rows, #E0E0E0 at 0.67 coverage, 235, under a message card's header).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every 0.67 line (filled Rectangle, not a border) is at least one device pixel tall or wide at any scale (one shared hairline value, e.g. Theme's tableBorder), and none is skipped at 1x
- [ ] #2 Checked at 100 % and 150 % on Settings, search results and the chat list
<!-- AC:END -->
