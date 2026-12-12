---
id: TASK-0686
title: >-
  OneDrive and Store small parity: new Loop file icon, Manage your apps update
  badge, High contrast dialog overlay
status: To Do
assignee: []
created_date: '2026-12-11T23:58:00Z'
labels:
  - parity
  - desktop
  - files
  - store
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: Loop files in OneDrive's For you cards and Recent rows use the current Loop logo; Store's 'Manage your apps' button carries a red update badge ('1 app updates available'); in High contrast a dialog's overlay leaves the window visible behind it.
OST: the older Loop page icon, no update badge, and an opaque black overlay behind the app details dialog in High contrast.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Loop files show Teams' Loop icon in OneDrive (cards and rows)
- [ ] #2 Manage your apps shows Teams' update badge when apps have updates
- [ ] #3 High contrast dialog overlays match Teams
- [ ] #4 Checked side by side with Teams desktop
<!-- AC:END -->
