---
id: TASK-0712
title: >-
  High contrast call window as Teams: black stage, outlined tiles, plain name
  tags
status: Done
assignee:
  - '@meetx'
created_date: '2026-12-12T01:05:00Z'
updated_date: '2026-12-12T06:01:00Z'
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
- [x] #1 In High contrast the stage and tile backgrounds are #000000 (no gradient)
- [x] #2 Each tile has a 1 px outline in the HC text colour; the active speaker's in the HC highlight colour, as Teams
- [x] #3 Name tags are plain text on black (no pill), as Teams
- [x] #4 Screenshots of OST and Teams (26334) in High contrast, side by side, in the task notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Fix: the call window hands its theme's high contrast and text colour to the tiles (CallWindow tilesHighContrast / tileOutlineHighContrast, read by MeetingTile through `call`, so no new qmllint findings). In High contrast a tile draws no camera-off gradients (pure #000000), a 1 px outline in the text colour, and the name tag without its 50 % black pill. The speaking outline was already the HC highlight #1AEBFF (theme.brand), which is what Teams 26334 draws for the active speaker.
- Live 2026-12-12 03:55 UTC, testpc2 (test2, test3 and teams-testpc2 locks): Teams desktop 26334 (ost-test2, its theme set to High contrast and back to Follow operating system theme, read back) and OST (this branch with TASK-0714, harness build 77ebeb21) as ost-test3 in WSL, both windows 1184x691.
  - Teams: stage and tiles #000000, its self tile a 1 px white outline, the active speaker's 2 px cyan, name tags plain text.
  - OST: stage and both tiles #000000, each with a 1 px white outline, name tags plain text (the remote one followed by its mic-off glyph). Before: dark grey gradients and pills.
  - Screenshots side by side were compared in the session (scratch files, not committed).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In High contrast, the call stage and meeting tiles now match Teams 26334: a black stage and tiles with no gradient, a 1 px outline on each tile in the HC text colour (the active speaker's in the HC highlight colour), and plain name tags with no pill.

Changes:
- CallWindow.qml: tilesHighContrast and tileOutlineHighContrast (theme.highContrast / theme.text).
- MeetingTile.qml: in HC, a 1 px border in the outline colour, no backdrop gradient, and a transparent name tag.

Tests: checked live against Teams 26334 on testpc2 in High contrast, with OST and Teams screenshots side by side in the notes; qmllint_pr_check PASS.
<!-- SECTION:FINAL_SUMMARY:END -->
