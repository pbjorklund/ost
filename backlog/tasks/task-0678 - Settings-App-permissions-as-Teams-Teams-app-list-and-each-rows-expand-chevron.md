---
id: TASK-0678
title: >-
  Settings > App permissions as Teams: Teams' app list and each row's expand
  chevron
status: To Do
assignee: []
created_date: '2026-12-11T23:56:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (ost-test1): App permissions lists Avatars, Bookable desks, Copilot, Engage, Excel, Loop, Meet, Multimodal AI, OneNote, Power Apps, PowerPoint, SharePoint, Teams Immersive, Visio, Word, Workflows, each row with a chevron that expands its permissions.
OST lists Avatars, Bookable desks, Bulletins, Copilot, Employee ideas, Engage, Excel, Inspection, ... with no chevrons.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list holds the apps Teams lists, in Teams' order, chosen as Teams chooses them
- [ ] #2 Each row expands and collapses its permissions with the chevron as Teams (keyboard and screen-reader names too)
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
