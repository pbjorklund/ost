---
id: TASK-0681
title: >-
  Settings pages list keyboard and hover as Teams: arrow keys between pages,
  wrap, Enter opens
status: To Do
assignee: []
created_date: '2026-12-11T23:57:00Z'
labels:
  - parity
  - desktop
  - settings
  - accessibility
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (Fluent TabList, data-tid settings-list): the page tabs take focus; Up/Down move focus between them and wrap (General Up goes to About Teams), End/Home jump, Enter or Space opens the focused page (focus alone doesn't), Tab moves into the page (first control, e.g. the Theme dropdown). Hover paints the tab white (#FFFFFF) with radius 4, like the selected one.
OST's page items take no keyboard focus at all; hover is the row hover colour.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Settings pages list is reachable with Tab and works with Up, Down, Home, End, Enter and Space as Teams, wrapping at the ends
- [ ] #2 Hover and focus visuals match Teams in Light, Dark and High contrast; screen readers announce tab, name and selected state
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
