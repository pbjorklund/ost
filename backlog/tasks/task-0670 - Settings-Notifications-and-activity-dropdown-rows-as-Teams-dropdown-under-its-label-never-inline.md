---
id: TASK-0670
title: >-
  Settings > Notifications and activity: dropdown rows as Teams (dropdown under
  its label, never inline)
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
Teams (data-tid notifications-dropdown-widget): a flex row with wrap, padding 15 56 15 20, column-gap 20; the header (icon + label) first, then the Dropdown at width 100% with margin-left 40 and margin-top 6, so it always sits under its label (e.g. 'Chat message notifications' label at 21, dropdown at 61, 524 x 32 in a 594 card). The Fluent Dropdown: 1 px #D1D1D1 border, #616161 bottom, radius 4; brand 2 px underline only while focused.
OST puts the dropdown to the right of a truncated label ('Channel and team @...', 'Personal @mentions'), and on testpc1 the 'Meeting chat notifications for meetings I've accepted / marked as tentative' labels overlap the next row and the Presence row's 'Manage notifications' button covers its text.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every dropdown setting on Notifications and activity shows its full label with the dropdown below it as Teams (padding, 40 indent, 6 gap, widths) in Light, Dark and High contrast
- [ ] #2 No label is truncated or overlaps another row at 984x780 or at a wide window
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
