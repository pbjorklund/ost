---
id: TASK-0700
title: >-
  Fun picker (Emoji, GIFs and Stickers) as Teams 26304: anchored to its button,
  focused search underline, Dark colours, button pressed while open
status: To Do
assignee: []
created_date: '2026-12-12T00:06:00Z'
updated_date: '2026-12-12T00:18:00Z'
labels:
  - parity
  - desktop
  - compose
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11/12: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) side by side at the same 1384 x 851 content size, chat "OST Test 3". Measured through Teams' WebView2 (CDP: getBoundingClientRect / computed style, ::after) and pixels, and OST's own item tree.

Teams (compose box's Emoji, GIFs and Stickers button at (1136, 788), 32 x 32):
- The picker (data-tid sendMessageCommands-popup-UnifiedFunPicker-content, role dialog) is 318 x 487 at (850, 301), a 1 px transparent border around OST's 316 x 485 panel: its right edge on the button's right edge (1168) and its bottom on the button's top (788).
- Its panel and body are OST's: Light #FAFAFA with a white body from 53 (radius 6 6 0 0); search field 286 x 32 at (15, 68), #F5F5F5, radius 4 (pixels and computed style agree with OST in Light).
- The search field has the focus when the picker opens and then shows a 2 px underline (its ::after): Light #5B5FC7, Dark #7579EB, High contrast #1AEBFF with a 1 px #1AEBFF border round the field.
- Dark: panel #242424, body #292929, field #1F1F1F, placeholder #999999, unselected tabs #D6D6D6, selected white.
- High contrast: black, a 1 px white border round the picker.
- The button shows its pressed state while the picker is open: the filled glyph in brand (Light #5B5FC7, Dark #7F85F5; High contrast a #1AEBFF fill).
- Inside, OST already matches within about 1 px: the tabs (All, Emoji, GIFs, Stickers at 30 / 89 / 166 / 236 from the left, 50 tall), the section headings at 16, See all at 238, "GIFs powered by GIPHY".

OST today:
- The picker is at (996, 288.7): its right edge on the compose box's right edge (1312), its bottom 8 over the box (773.7), so 146 px right of and 14 px above Teams'.
- The search field shows no underline when focused (and no High contrast border).
- Dark: panel #1F1F1F, field #292929 (swapped from Teams').
- The Emoji button keeps its normal look while the picker is open.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The picker opens with its right edge on its button's right edge and its bottom on the button's top, measured against Teams desktop at the same window size (compose box and a reply box)
- [ ] #2 The search field shows Teams' 2 px underline when focused (Light, Dark, High contrast with its 1 px border), and has the focus when the picker opens
- [ ] #3 Dark uses Teams' colours (panel #242424, body #292929, field #1F1F1F, placeholder #999999); High contrast black with a 1 px white border
- [ ] #4 The Emoji button shows Teams' pressed state (filled glyph in brand; High contrast fill) while its picker is open
- [ ] #5 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
