---
id: TASK-0715
title: Live captions pane height as Teams
status: Done
assignee:
  - '@meetx'
created_date: '2026-12-12T01:06:00Z'
updated_date: '2026-12-12T06:02:00Z'
labels:
  - calls
  - captions
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With captions on and nothing said yet, Teams' captions pane (closed-caption-v2-window-wrapper) is 184 px tall in a 712 px window (y 522..706), its ··· and Close at y 528; the stage keeps the rest. OST's pane starts under a stage that ends at y 434, about 278 px tall, so the stage shrinks much more. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The captions pane is as tall as Teams' at the same window height (184 px at 712; check how it scales at other heights)
- [x] #2 Its ··· and Close sit where Teams' do (6 px under its top edge)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304's code (calling app, module 660223): a caption height's pixels are Small 180, Medium 300 (`M.vp`) and Large 420, unless an explicit positive height is set.
- Teams 26334 live (testpc2, 2026-12-12 03:57 UTC, CDP, test2, Medium, window 1184x691): `closed-caption-renderer-wrapper` is 298 px tall, with min-height 118 px and max-height `min(50%, 450px)`, in a 597 px area under the bar. So the height is the size's pixels, held between 118 and min(half the area, 450).
- OST before (same session, test3, Medium): 258 px (43 % of 599). Now max(118, min(300, 299.5, 450)) = 299.5, matching Teams' 298 to within its rounding.
- 26304 on testpc1 measured 184 px (test1): Small's 180 (+ the wrapper), consistent with the same rule.
- The ··· and Close keep their place (6 px under the top edge, as before).

- Checked live 2026-12-12 05:17 UTC on testpc2 (OST harness build of this branch, ost-test3, Medium height). At 1184x691 the pane is 299.5 tall (area 599, half). At 1184x692 it is 300 (area 600, Medium's 300). At 1184x520 it is 214 (area 428, half). This matches Teams 26334's min(Medium 300, 50% of the area, 450) rule, which drew 298 px in a 597 px area.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The live captions pane is as tall as Teams': the chosen height (Small 180, Medium 300, Large 420), capped at half the area under the call bar and at 450, and never under 118 (Teams' captions renderer). Its ··· and Close sit 6 px under its top edge, as in Teams.

Changes:
- CaptionsWindow.qml: implicitHeight = max(118, min(height for captionHeight, areaHeight * 0.5, 450)). Header comment updated.
- docs/spec/call-and-meeting-window.md: the rule.

Tests: live in testpc2 WSL: 299.5 at 1184x691, 300 at 692 and 214 at 520, matching Teams 26334 (298 in a 597 area); qmllint_pr_check PASS.
<!-- SECTION:FINAL_SUMMARY:END -->
