---
id: TASK-0703
title: >-
  Compose formatting bar icons as Teams 26304: 16 px glyphs (highlight 18, code
  block 20) in 32 px buttons
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:07:00Z'
updated_date: '2026-12-12T02:04:00Z'
labels:
  - parity
  - desktop
  - compose
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) at the same 1384 x 851 content size, formatting bar open in chat "OST Test 3". Teams measured through its WebView2 (CDP), OST through its item tree.

Teams (data-tid newMessageCommands-*, buttons 32 x 32 at y 643):
- The glyphs are 16 x 16 (8.75 down in their button), except Text highlight color (18 x 18) and Code block (20 x 20, its button 2 px lower at 645); NeutralForeground2.
- Buttons at 467, 499, 531, 563 | 604, 636 | 677, 709, 741 | 782, 814, 846, 878; Discard at 1273.

OST today:
- Every glyph is 20 x 20 (fmt-bold … fmt-more, fmt-discard), so the bar reads heavier and larger than Teams'.
- The buttons are 1.3 px lower (644.3) and drift up to 2 px left (Quote 780.1, More 876.1).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The formatting bar's glyphs are Teams' sizes (16; highlight 18; code block 20) and sit where Teams' do within 1 px
- [x] #2 The bar's buttons line up with Teams' within 1 px
- [x] #3 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- FormatBar: each glyph is drawn at Teams desktop's scale. Fluent's 20 px icons cut to their 16 px middle (viewBox 2 2 16 16, the fmt- set) are drawn at 16. Text highlight color's whole 20 px icon is drawn at 18, and the other whole-grid icons (Code block, Announcement, the table ones) at 20. Before, every glyph was drawn at 20, which made the cut icons 1.25 times Teams' size. Groups are 9 apart. In a chat the bar sits inside the box's 1 px border at (1, 1), 850 wide, and the editor starts 44 under the box's top.
- Live check (testpc2, Teams desktop 26334, OST test2 under the locks, 2026-12-12 01:41): the buttons sit at Teams' x to the pixel (467 ... 878, Discard 1273). The glyphs' ink boxes are identical to Teams' (pixel bounding boxes), except Text highlight color: 1 px shorter, and 0.5 px lower relative to its button. The bar's y is 1 px low only because OST's box top is 1 px low, which TASK-0708 fixes. Glyph colours match Teams' in Dark (#D6D6D6) and High contrast (white).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The formatting bar's glyphs, gaps and position match Teams desktop's.

Changes:
- Glyphs at Teams' scale: the 16 px-cut fmt- icons at 16, highlight at 18, the other whole-grid icons at 20, all centred in their 32 px buttons. More and Discard are 16 too.
- Groups are 9 apart (8.7 before), and the chat's bar sits inside the box's 1 px border (at 1, 1; 850 wide) with the editor 44 under the box's top.

Tests: qmllint (0 above the baseline), live pixel comparison against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
