---
id: TASK-0712
title: >-
  High contrast call window as Teams: black stage, outlined tiles, plain name
  tags
status: To Do
assignee: []
created_date: '2026-12-12T01:05:00Z'
labels:
  - calls
  - high-contrast
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In Teams' High contrast theme the meeting stage and every tile are pure black (#000000) with a 1 px white outline around each tile (the active speaker's outline is the HC highlight, cyan), and the name tag is plain text on black. OST draws the stage and remote tiles with its dark grey gradient (~#0F0E0B..#101615), no outline on the remote tile, and name tags in a grey pill. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In High contrast the stage and tile backgrounds are #000000 (no gradient)
- [ ] #2 Each tile has a 1 px outline in the HC text colour; the active speaker's in the HC highlight colour, as Teams
- [ ] #3 Name tags are plain text on black (no pill), as Teams
- [ ] #4 Screenshots of OST and Teams (26334) in High contrast, side by side, in the task notes
<!-- AC:END -->
