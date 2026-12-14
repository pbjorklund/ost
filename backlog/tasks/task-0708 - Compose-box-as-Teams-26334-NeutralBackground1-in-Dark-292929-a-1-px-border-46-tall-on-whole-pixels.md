---
id: TASK-0708
title: >-
  Compose box as Teams 26334: NeutralBackground1 in Dark (#292929), a 1 px
  border, 46 tall on whole pixels
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:57:00Z'
updated_date: '2026-12-13T16:11:00Z'
labels:
  - parity
  - desktop
  - compose
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, round two, 2026-12-12. Teams desktop 26334 (it updated from 26304 overnight) on testpc2 as OST Test 2, beside OST (main + TASK-0700's branch), both at a 1384 x 851 content size, chat "OST Test 3". Teams was measured through its WebView2 (CDP computed styles) and OST through its item tree.

Teams (the compose box: the element holding the toolbar, at (460, 781), 852 x 46):
- Light: #FFFFFF, a 1 px #E0E0E0 border, radius 6.
- Dark: #292929 (NeutralBackground1), a 1 px #525252 border.
- High contrast: #000000, a 1 px #FFFFFF border.

OST today (ComposeBox's `box`):
- Light: #FFFFFF with a 0.67 px #E0E0E0 border; 45.3 tall at y 781.7, so its edges land between pixels.
- Dark: #1F1F1F (theme.surface, the conversation's own colour), so the box doesn't stand out from the list as Teams' does; the border is #525252.
- High contrast: #000000 with a #FFFFFF border.
Theme already has the right token: `input` is #FFFFFF / #292929 / #000000.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The compose box is #FFFFFF / #292929 / #000000 in Light / Dark / High contrast, as Teams'
- [x] #2 Its border is 1 px (#E0E0E0 / #525252 / #FFFFFF) and the box is 46 tall on whole pixels, as Teams'
- [x] #3 Compared side by side with Teams desktop on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- ComposeBox: the chat's box is root.th.input (NeutralBackground1: #FFFFFF, Dark #292929, High contrast #000000) in a 1 px border; on one line it's max(46, contentHeight + 26) tall. The editor viewport sits 2.5 down and the editor x is 1.63, putting the text 13.63 in. The side tools are 7 down and 7 in, with a 9 px divider slot before Send. The post composer keeps its own frame.
- Live check (testpc2, Teams desktop 26334, 2026-12-12 01:47-01:51):
  - The box is at (460, 781), 852 x 46, in both apps; the text at (473.63, 793.5); the tools at Teams' x to the pixel (1104 ... 1232, Send 1273).
  - The border and fill pixel columns are identical in Light, Dark (#525252 border, #292929 fill) and High contrast. In High contrast Teams' page is 1 px shorter, which shifts its whole layout.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The chat compose box matches Teams desktop's, pixel for pixel, in Light, Dark and High contrast: NeutralBackground1 (it was #1F1F1F in Dark), a 1 px border, 46 tall on whole pixels, the text and side tools at Teams' positions.

Tests: qmllint (0 above the baseline), live side-by-side check against Teams desktop 26334 in all three themes.
<!-- SECTION:FINAL_SUMMARY:END -->
