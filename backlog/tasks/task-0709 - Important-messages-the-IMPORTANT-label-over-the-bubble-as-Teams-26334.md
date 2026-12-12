---
id: TASK-0709
title: 'Important messages: the IMPORTANT label over the bubble, as Teams 26334'
status: To Do
assignee: []
created_date: '2026-12-12T00:57:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, round two, 2026-12-12. Teams desktop 26334 on testpc2 as OST Test 2, beside OST at the same 1384 x 851 content size. Chat "OST Test 3", where test2 sent "OST audit r2: important" with Teams' high-importance delivery option.

Teams:
- Over the important message, where its name/time header goes, a label "IMPORTANT" (data-tid important-message): 12 px semibold #D13438, its right edge on the bubble's right edge (1244.5 to 1312), 16 tall at y 538.
- The red "!" (16 x 16, #D13438) sits 8 left of the bubble.
- In Dark and High contrast the label keeps its place; it is white in High contrast.

OST today:
- The "!" (important-20-filled, 16 px, #D13438) is there, but there is no "IMPORTANT" label.
- Urgent messages ("URGENT") and others' important messages still need checking against Teams.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An important message shows Teams' IMPORTANT label (12 px semibold #D13438, right-aligned with the bubble) in its header, and an urgent one Teams' URGENT label, for your messages and others'
- [ ] #2 Light, Dark and High contrast colours match Teams'
- [ ] #3 Compared side by side with Teams desktop on testpc2
<!-- AC:END -->
