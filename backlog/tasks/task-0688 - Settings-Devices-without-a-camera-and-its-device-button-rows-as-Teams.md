---
id: TASK-0688
title: Settings Devices without a camera, and its device-button rows, as Teams
status: To Do
assignee: []
created_date: '2026-12-12T00:00:00Z'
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
Teams with no camera: Video settings shows Camera 'None' (disabled) and its rows disabled, with no preview box. Audio settings has 'Sync device buttons' (This lets you use all the buttons on your device. The Teams button will always work.) as one switch row.
OST shows a large black preview box with 'Preview' when no camera exists, and its 'Audio device button controls' row (with 'Transfer controls to this app') draws over the 'Sync audio device buttons when in use on this app' text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With no camera, Devices shows Teams' camera row and disabled settings and no preview box
- [ ] #2 The device-button rows match Teams' wording and layout without overlap
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
