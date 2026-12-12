---
id: TASK-0703
title: >-
  Compose formatting bar icons as Teams 26304: 16 px glyphs (highlight 18, code
  block 20) in 32 px buttons
status: To Do
assignee: []
created_date: '2026-12-12T00:07:00Z'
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
- [ ] #1 The formatting bar's glyphs are Teams' sizes (16; highlight 18; code block 20) and sit where Teams' do within 1 px
- [ ] #2 The bar's buttons line up with Teams' within 1 px
- [ ] #3 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
