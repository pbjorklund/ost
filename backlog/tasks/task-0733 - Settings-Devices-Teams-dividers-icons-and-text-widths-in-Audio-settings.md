---
id: TASK-0733
title: 'Settings Devices: Teams'' dividers, icons and text widths in Audio settings'
status: To Do
assignee: []
created_date: '2026-12-12T04:40:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
Teams 26304 Audio settings has a 1 px divider before Spatial audio and before Secondary Ringer as well as before Noise suppression, an icon on Noise suppression (a person with a ring) and on Secondary Ringer (call-20), and its Noise suppression choices' descriptions 436 wide (two lines at 984). Spatial audio's title is at 800 and Secondary Ringer's at 938.4 (content y), Video settings 1120.4, Green Screen 41 under the camera box.
OST: one divider (before Noise suppression), no icons on those two rows, the descriptions run to the card's text edge (one line), Spatial audio at 787, Secondary Ringer 915, Video settings 1105, Green Screen 48 under the camera box.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Audio settings' dividers, icons and description widths match Teams'
- [ ] #2 Spatial audio, Secondary Ringer, Video settings and Green Screen within 2 px of Teams at 984x780
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
