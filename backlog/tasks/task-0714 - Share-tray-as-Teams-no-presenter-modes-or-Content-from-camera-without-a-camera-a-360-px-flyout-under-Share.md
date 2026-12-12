---
id: TASK-0714
title: >-
  Share tray as Teams: no presenter modes or Content from camera without a
  camera; a 360 px flyout under Share
status: To Do
assignee: []
created_date: '2026-12-12T01:05:00Z'
labels:
  - calls
  - sharing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With no camera available Teams' share tray has no Presenter mode row and no Content from camera; OST shows both. Teams' tray is a 360 px wide flyout anchored under the Share button (left edge at the button's left), with rounded corners and a shadow, ending 18 px above the window's bottom (y 127..694 in a 712 px window); OST's is docked to the window's right edge (x 640..1008) and runs to the bottom. (Teams' Window (5) count and live screen thumbnail aren't available from the portal; not part of this.) Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Without a usable camera the tray has no Presenter mode section and no Content from camera, as Teams
- [ ] #2 The tray is a 360 px flyout under the Share button (clamped to the window), with Teams' radius, shadow and bottom margin
- [ ] #3 Measured against Teams (26334) with and without a camera
<!-- AC:END -->
