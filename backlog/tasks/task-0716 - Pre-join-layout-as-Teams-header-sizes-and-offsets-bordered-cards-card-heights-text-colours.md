---
id: TASK-0716
title: >-
  Pre-join layout as Teams: header sizes and offsets, bordered cards, card
  heights, text colours
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T01:06:00Z'
updated_date: '2026-12-12T08:19:00Z'
labels:
  - calls
  - pre-join
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
At the same 1008x712 window: Teams' heading (Microsoft Teams meeting) is 16 px semibold at y 160, OST's 20 px semibold at y 140; Teams' name field 274 x 32 at (367, 192), OST's 270 x 32 at (369, 177); Teams' cards start at y 241, OST's at 227. Teams' cards have a 1 px #E0E0E0 border with a 1 px #D5D5D5 shadow below; OST's are borderless. Teams' columns: preview 20..501, options 509..988 (10 px gap); OST's 25..524 and 541..983. Teams' Computer audio header is 66 px tall (label at y 265), OST's 52 (label at 245); Teams' other options are 44 px cards 4 px apart. Your camera is turned off: Teams 14 px bold #616161, OST semibold #424242; option labels: Teams #424242, OST #242424. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Heading size, name field size and the cards' top match Teams at the same window size
- [x] #2 Cards have Teams' border and shadow, column widths and gap
- [x] #3 Audio option card heights and the camera-off and option label colours match Teams
- [x] #4 Side-by-side screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2, Meet now pre-join, CDP; the window resized with SetWindowPos; 2026-12-12 05:13, 05:49-05:52 and 06:16-06:22 UTC). Some reads had an other-device banner (36 tall) under the title row; the rules include it.
- Breakpoint at 1024 wide (read at 1008, 1012, 1020, 1024, 1025, 1030, 1040, 1060, 1080, 1100, 1150, 1184). 1024 and up is the large layout: heading 20/600/28; preview 509 and audio 449, 16 apart, centred (x 25 at 1024, 105 at 1184). Below 1024 is the compact layout: heading 16/600/22; columns share min(974, W - 40) with 8 between, preview 2 wider (1008: 20..501 and 509..988).
- Vertical (read at 650, 692, 712, 800 tall): logo top = top0 + max(31, (H - top0 - 564)/2) in the large layout, max(25, (H - top0 - 542)/2) in the compact one; top0 = 32 + banner. Heading = logo + 65 (59), field box = heading + 37 (31), cards = field + 50, buttons = cards + columnH + 24. "Need help?" sits 24 above the bottom.
- Cards: preview height = ceil(W_preview * 9/16) + 44 (331 / 315); the audio column ends level with it. The computer audio header is 52 (68) with its label 16 (24) down. The device section is 139 (105) on #FAFAFA, with rows at 24/66/104 (10/48/82). Options are 41 (43) tall, 6 (4.5) apart. Edges are 1 px #E0E0E0; shadow 0 0.8 1.8 .13 + 0 0.15 0.45 .11 on every card, the same in Dark and HC. Dark: cards #292929, edges #525252, device section #1A1A1A, labels #D6D6D6, camera-off #ADADAD. HC: edges white, the selected option #1AEBFF with black text, links #FFFF00.
- Text: camera-off 14/700 #616161; labels and device names #424242.

OST (this branch's QML through OST_QML_DIR on a harness build in testpc2 WSL, ost-test3, 06:40 UTC, the same banner up):
- 1184x712: heading 173, field [441,210,302,34], preview [105,260,509,331], computer card [630,260,449,190], label 276, device rows 336 / 378 / 416, options 456 / 503 / 550, Join at 615, as Teams (Teams 173, 210, 260, 276, 336, 378, 416, 457/504/550, 615).
- 1008x712: heading 178 (16 px), field [353,209,302,34], preview [20,259,481,315], computer card [509,259,479,173], label 283, device rows 337 / 375 / 409, options 436 / 484 / 531, Join at 598, all as Teams.
- Colours: edges #E0E0E0; camera-off 14/700 #616161; labels and device names #424242.
Screenshots: Teams shots/s2-prejoin-26334.png (1184x692), s6-prejoin-1008.png, s6-prejoin-1184x712.png, s5-prejoin-dark.png, s5-prejoin-hc.png; OST shots/s7-ost-prejoin-1184x712.png, s7-ost-prejoin-1008x712.png (meetx scratch).
The scheduled-meeting header (no field) wasn't re-read: its cards stay 15.76 higher than Meet now's (26304, winpc).

- Scheduled meeting (re-read 07:04 UTC on 26334: "OST prejoin header check", which OST Test 3 scheduled; OST Test 2 opened it through msteams:/l/meetup-join, at 1184x712 and 1008x712). Glyph rows: the heading at 225 and the date line at 259 (+34; compact 223 to 253, +30); the preview at 291 (heading glyphs +66; compact +62). OST before: date line +31 (+28), cards +64 (+60). So the date line now has 3 px more above it (compact 2), and the cards sit 14 above Meet now's place, not 26304's 15.76. The other-device banner was up on both sides.
- Teams also shows its account card above the logo for an invitee. OST shows it only for meetings opened from a link. That is filed as its own task.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST's pre-join now lays out as Teams 26334's, measured live at widths 1008 to 1184 and heights 650 to 800.

Changes:
- Two wide layouts split at 1024 px. Large: a 20/28 heading and 509 | 16 | 449 columns, centred. Compact: a 16/22 heading and the columns sharing min(974, W - 40), 8 apart. Below 720 beside any side pane, the narrow layout stacks.
- The block (logo to buttons) is centred under the title row and banner: 564 tall (compact 542), at least 31 (25) under them. The heading, Meet now's 302 x 34 field, the cards and the buttons sit at Teams' offsets. A scheduled meeting's date line and cards follow Teams' too.
- Cards: the preview is 16:9 over its 44 px bar, and the audio column ends level with it. Every card has a 1 px NeutralStroke2 edge and shadow 2. Computer audio has per-layout header and device-row heights, and the options are 41 (43) tall.
- Text: the camera-off line is 14/700 NeutralForeground3; labels and device names are NeutralForeground2.
- Review: the wide layout scrolls when it overflows; the compact card keeps room for its rows; the device and room pickers stay inside their cards; the panels follow the header under the account card.

Tests: live in testpc2 WSL against Teams 26334 (within 1 px at 1184x712 and 1008x712); qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
