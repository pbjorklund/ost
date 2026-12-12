---
id: TASK-0713
title: 'High contrast: disabled call bar controls in the HC disabled colour, as Teams'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T01:05:00Z'
updated_date: '2026-12-12T05:19:00Z'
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
- [x] #1 Disabled call bar buttons, their chevrons and labels use the HC disabled colour (#3FF23F) in High contrast
- [x] #2 Checked against Teams (26334) in High contrast with no camera and no microphone
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Teams 26334 reference in High contrast with no microphone (testpc2), and Teams' code for Camera.
2. BarButton: in High contrast a disabled button, its chevron and label at full strength in theme.disabled (#3FF23F) instead of 45 % opacity.
3. OST live in High contrast (--theme=highContrast) with no mic and no camera, compared with the reference.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26334 (testpc2, ost-test2, Teams already in High contrast; 2026-12-12 04:19-04:22 UTC, Meet now): Mic with no microphone (microphone-button enabled=False) draws its glyph and label in #3FF23F; Mic ▾ stays white (enabled: audio settings). testpc2 has a camera, so Camera was enabled there.
- Camera: Teams renders Mic and Camera through the same ubar control (unified-bar-container-manager bundle: microphone-button and video-button are both the te control, split via C5), so a disabled Camera takes the same Fluent disabled foreground (colorNeutralForegroundDisabled, #3FF23F in Teams' HC theme), as the 26304 measurement on testpc1 in the description shows.
- OST: BarButton faded a disabled button to 45 % (white on black became grey); now in High contrast it stays at full strength and draws glyph, label and a disabled chevron in theme.disabled (#3FF23F). Other themes keep the 45 % fade.

- OST live (testpc1 WSL, ost-test1, harness build of main + this change + TASK-0719, 2026-12-12 05:00-05:10 UTC): --theme=highContrast, no audio devices reachable (PULSE_SERVER pointed nowhere: micReason NoDeviceSelected) and no camera (cameraReason NoCamera), in ost-test1's Meet now with the new controls: Mic and Camera glyphs and labels in #3FF23F (green, clearly visible), Mic ▾ and Camera ▾ white (both usable), as Teams 26334. Before: the same buttons were grey on black (45 % of white).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In High contrast a disabled call bar button (Mic with no microphone, Camera with no camera), its chevron and its label are drawn at full strength in the HC disabled colour #3FF23F, as Teams draws them; OST faded them to 45 %, nearly invisible on black.

- CallWindow.qml BarButton: hcOff / hcChevronOff; in High contrast a disabled button keeps full opacity and its glyph, label and disabled chevron take theme.disabled (#3FF23F). Light, dark and classic keep the fade.
- Checked against Teams 26334 (testpc2, High contrast, no microphone: Mic glyph and label #3FF23F, Mic ▾ white) and Teams' code for Camera (the same ubar control as Mic); OST live in High contrast with no mic and no camera shows both in green.
<!-- SECTION:FINAL_SUMMARY:END -->
