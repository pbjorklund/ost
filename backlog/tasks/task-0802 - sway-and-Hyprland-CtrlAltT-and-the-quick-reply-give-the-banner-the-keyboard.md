---
id: TASK-0802
title: 'sway and Hyprland: Ctrl+Alt+T and the quick reply give the banner the keyboard'
status: To Do
assignee: []
created_date: '2026-12-14T03:39:00Z'
labels:
  - desktop
  - notifications
  - wayland
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live in the headless sway and Hyprland sandboxes on linuxlt 2026-12-14 (#456 c9aa3f38, --banner-keys-test): Ctrl+Alt+T's path (focusNewest) and the quick reply's takeKeys leave the keyboard with the main window: wlroots compositors give an on-demand layer surface the keyboard only on a pointer click. KWin (real and sandbox) gives it, as Teams does (Ctrl+Alt+T moves focus to the toast).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On sway and Hyprland, Ctrl+Alt+T moves the keyboard to the newest banner and Escape gives it back to the main window, checked in the compositor sandboxes
- [ ] #2 A real click in Send a quick reply takes the keyboard there, checked with injected pointer input inside the sandboxes
- [ ] #3 KWin keeps working as it does now (real session and sandbox), re-checked
<!-- AC:END -->
