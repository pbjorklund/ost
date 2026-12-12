---
id: TASK-0658
title: Notification sounds use the speaker chosen after start-up
status: To Do
assignee: []
created_date: '2026-12-10T03:01:00Z'
labels:
  - desktop
  - audio
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
NotificationBanners reads Settings ▸ Devices' speakerDevice once, when its audio devices are first read (on main at start-up; with TASK-0492 just after the first frame), and never again: settingsBackend.setting() doesn't notify. So a speaker chosen in Settings ▸ Devices only applies to banner sounds after a restart, while ringers (made at the ring) pick it up at once. Teams applies the choice at once.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A banner sound plays on the speaker chosen in Settings ▸ Devices without a restart
- [ ] #2 The ringers and banner sounds pick the same device for the same setting
<!-- AC:END -->
