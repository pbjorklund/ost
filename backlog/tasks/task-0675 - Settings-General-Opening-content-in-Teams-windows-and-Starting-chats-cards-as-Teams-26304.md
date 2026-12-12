---
id: TASK-0675
title: >-
  Settings > General: Opening content in Teams windows and Starting chats cards
  as Teams 26304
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
Teams 26304: two cards. 'Opening content in Teams windows' (Open incoming notifications and links in the main window or a new window. This will only apply to this account.) and 'Starting chats' (Create new chats in the main window or a new window. This will only apply to this account.), each with two 169 x 133 image radio tiles (Main window, New window) 14 apart.
OST: one card 'Opening content in OST windows' with two pictures and a Content / Main window / New window radio table (Notifications and links to chats, channels, and messages; New chats).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 General shows the two cards with Teams' texts and image radio tiles, each tile choosing that content's window as before
- [ ] #2 Keyboard and screen-reader names match Teams
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
