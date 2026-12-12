---
id: TASK-0689
title: 'Search result rows as Teams: People rows, message card headers, relative dates'
status: To Do
assignee: []
created_date: '2026-12-12T00:00:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams People tab rows: 'alias | email' with the query highlighted, presence badge on the photo, the guest (external) icon after guests' names and a third line for the office/department ('OST lab'). Messages cards: the chat's picture and name ('OST TEST 0611 picture | You and OST'; 'Meeting chat' for meeting chats). Files: 'Modified by OST Test 1 29 days ago' and '14 days ago'.
OST: People rows show only the email (no highlight, presence, guest icon or office line); message headers show the person's name with an initials circle; Files show '11/11/2026' where Teams says '29 days ago' and '15 days ago' where Teams says '14 days ago'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 People, Messages and Files result rows show Teams' lines, icons, presence and highlights
- [ ] #2 Relative dates use Teams' rules and rounding
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
