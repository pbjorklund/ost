---
id: TASK-0716
title: >-
  Pre-join layout as Teams: header sizes and offsets, bordered cards, card
  heights, text colours
status: To Do
assignee: []
created_date: '2026-12-12T01:06:00Z'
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
- [ ] #1 Heading size, name field size and the cards' top match Teams at the same window size
- [ ] #2 Cards have Teams' border and shadow, column widths and gap
- [ ] #3 Audio option card heights and the camera-off and option label colours match Teams
- [ ] #4 Side-by-side screenshots in the notes
<!-- AC:END -->
