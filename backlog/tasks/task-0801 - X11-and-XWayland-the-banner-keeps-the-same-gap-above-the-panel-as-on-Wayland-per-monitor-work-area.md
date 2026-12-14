---
id: TASK-0801
title: >-
  X11 and XWayland: the banner keeps the same gap above the panel as on Wayland
  (per-monitor work area)
status: To Do
assignee: []
created_date: '2026-12-14T03:39:00Z'
labels:
  - desktop
  - notifications
  - x11
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live on linuxlt 2026-12-14 (KDE Plasma 6, KWin 6.6, #456 c9aa3f38): under XWayland the banner sits 46 px lower than the Wayland one on the same output, since Qt's X11 availableGeometry is the screen intersected with _NET_WORKAREA, one rectangle for the whole X desktop (0,0,2592,1399 there), so a panel on a monitor that isn't at the desktop's edge isn't subtracted. Teams keeps its toast 90 px above the work area of the primary monitor.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Under XWayland, OST places the banner from the primary output's usable area (the compositor's, e.g. through a never-mapped layer-shell surface on a private Wayland connection), identical to the Wayland banner on the same output, checked live on KDE with the panel on the primary
- [ ] #2 On an X11 session with several monitors, the per-monitor work area comes from the docks' _NET_WM_STRUT_PARTIAL (or _GTK_WORKAREAS_D0 where the window manager sets it), checked live
- [ ] #3 --banner-screen-test reports the banner's gap above the work area and fails when X11 and Wayland differ
<!-- AC:END -->
