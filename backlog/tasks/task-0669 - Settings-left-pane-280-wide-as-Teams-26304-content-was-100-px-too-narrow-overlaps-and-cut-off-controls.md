---
id: TASK-0669
title: >-
  Settings left pane 280 wide as Teams 26304 (content was 100 px too narrow:
  overlaps and cut-off controls)
status: To Do
assignee: []
created_date: '2026-12-11T23:54:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: the Settings sub-nav is an AppLayout slot with inline --slot-width: 28rem (280 px), clamp(280 px, 28rem, min(400 px, 100vw - 68 - 320)); at 984 wide the nav is 68..348 and the page 348..984 (636 wide), cards 594 wide at 20. Page tabs 246 x 32 at 17 (85 in the window), one every 33, icon at 102, label at 135; About Teams at the bottom.
OST: a fixed 380-wide pane (SettingsView.qml:506, docs/spec/settings.md 'Left pane: 380 wide'), so the page is 536 wide at the same window size. Seen on testpc1: Notifications' Sound dropdowns cut off at the right edge, Privacy's 'Open Copilot activity history' button drawn over its title, Devices' 'Audio device button controls' text overlapping the next row, Recognition's text running past the card.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Settings left pane is 280 wide (Teams' 28rem slot) with the pages, Find in Settings and About laid out inside it as Teams at 984x780 and at a wide window
- [ ] #2 At 984x780 every Settings page's cards are 594 wide at x 368 (window) and no text or control overlaps or runs past its card (Notifications, Privacy, Devices, Recognition checked)
- [ ] #3 docs/spec/settings.md corrected; checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
