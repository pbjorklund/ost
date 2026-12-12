---
id: TASK-0700
title: >-
  Fun picker (Emoji, GIFs and Stickers) as Teams 26304: anchored to its button,
  focused search underline, Dark colours, button pressed while open
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:06:00Z'
updated_date: '2026-12-12T04:55:00Z'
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
- [x] #2 The search field shows Teams' 2 px underline when focused (Light, Dark, High contrast with its 1 px border), and has the focus when the picker opens
- [x] #3 Dark uses Teams' colours (panel #242424, body #292929, field #1F1F1F, placeholder #999999); High contrast black with a 1 px white border
- [x] #4 The Emoji button shows Teams' pressed state (filled glyph in brand; High contrast fill) while its picker is open
- [x] #5 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #428. MessageHost.openEmojiFor() finds the box's Emoji, GIFs and Stickers button on show (funButtonOf) and places the picker with its 1 px ring's right edge on the button's right edge and its bottom on the button's top. The position is worked out in the box's coordinates and only rounded to whole pixels in the window's, so it holds at any zoom (Codex review). The box's funOpen keeps the button pressed while the picker is open.
- FunPicker: Teams' 1 px ring (body colour; white in High contrast) through negative insets; the focused search field's 2 px underline (#5B5FC7 / #7579EB / #1AEBFF, with a 1 px border in High contrast); NeutralForeground4 placeholder; Dark panel #242424, body #292929, field #1F1F1F.
- ComposeBox.ToolButton32: pressed in High contrast is black on a #1AEBFF fill.
- Live check (testpc2, Teams desktop 26334, OST test2 under the account and Teams locks, 2026-12-12 00:43-00:56): in the compose box OST's panel is at (852, 302) under its button at (1136.6, 788.4), and Teams' at (851, 302) under (1136, 788). The 0.6 px is the compose box's own fractional y, fixed by TASK-0708. Panel, body, field, underline, placeholder, tabs and pressed button match in Light, Dark and High contrast.
- Still to check live: the picker in a reply box (channel post) - AC #1 stays open until then.

Built so far: #428 places the picker on its button (whole pixels, any zoom), presses the button while it's open, gives the focused search field Teams' underline, uses Teams' Dark colours and adds the 1 px ring, all checked live in the compose box. Still open: AC #1's reply-box case (a channel post's reply box) against Teams.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The fun picker opens where Teams desktop opens it and looks like it in every theme.

Changes:
- Placement: anchored to its own Emoji, GIFs and Stickers button (right edge on the button's right edge, bottom on its top, whole pixels, any zoom), instead of the compose box's right end 8 px up (146 px right of and 14 px above Teams').
- The button shows Teams' pressed state while the picker is open (filled brand glyph; black on #1AEBFF in High contrast).
- The focused search field's 2 px underline (plus the High contrast border), Teams' placeholder colour, Dark's panel/body/field colours, and the 1 px ring.
- Conversation.openEmojiForTest() opens through openEmojiFor(), so the harness captures the real placement.

Tests: qmllint (CI's 6.10.2 on testpc2: PASS, 0 above the baseline), node --test desktop/tests (367 pass), live side-by-side check against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
