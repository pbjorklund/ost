---
id: TASK-0683
title: >-
  Files and links: Unknown file-open preference shows Browser as Teams;
  Downloads Change button
status: To Do
assignee: []
created_date: '2026-12-11T23:57:00Z'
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
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams (ost-test1, whose synced filesSettings.fileOpenPreference is 'Unknown', no Office installed) selects Browser under 'Always open Word, PowerPoint, and Excel files in:'; OST selects Teams. Teams' Downloads 'Change' is an outline button (96 x 32); OST's is a text button with a folder icon.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With an Unknown or missing synced preference the choice shown (and used) is the one Teams shows, from Teams' source
- [ ] #2 The Downloads Change control is Teams' button
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
