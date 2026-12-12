---
id: TASK-0713
title: 'High contrast: disabled call bar controls in the HC disabled colour, as Teams'
status: To Do
assignee: []
created_date: '2026-12-12T01:05:00Z'
labels:
  - calls
  - high-contrast
  - call-bar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' High contrast theme draws a disabled call bar control (Camera with no camera, Mic with no microphone) and its label in the HC disabled colour #3FF23F (green), clearly visible. OST draws them in dark grey on black, nearly invisible (the label pixels sample as black). (The call bar's states belong to the call bar agent; this is the HC colour only.) Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Disabled call bar buttons, their chevrons and labels use the HC disabled colour (#3FF23F) in High contrast
- [ ] #2 Checked against Teams (26334) in High contrast with no camera and no microphone
<!-- AC:END -->
