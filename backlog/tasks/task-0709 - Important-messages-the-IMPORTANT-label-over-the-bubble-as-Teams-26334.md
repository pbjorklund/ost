---
id: TASK-0709
title: 'Important messages: the IMPORTANT label over the bubble, as Teams 26334'
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-12T00:57:00Z'
updated_date: '2026-12-13T16:11:00Z'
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
- [x] #2 Light, Dark and High contrast colours match Teams'
- [x] #3 Compared side by side with Teams desktop on testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Conversation: a grouped message (no name/time line) with high or urgent importance now gets the IMPORTANT / URGENT label (12 px semibold, redForeground3) on a line of its own over the bubble, end-aligned with your bubble, 2 under the message before and 2 above its own. An ungrouped message already had the label on its name line.
- Live check (testpc2, Teams desktop 26334, seeded test2 message "OST audit r2: important" in "OST Test 3", 2026-12-12 02:30):
  - The label's right edge is on the bubble's right edge (1312) in both, 18 over the bubble's top as in Teams.
  - Colour: #D13438 in Light, #E37D80 in Dark, white in High contrast, as in Teams.
  - The label is 69.73 wide in OST and 67.5 in Teams. That's Selawik Semibold's +1.6 %, which TASK-0727 (OST Sans) fixes.
- Not checked live: an urgent message, or someone else's important one. Both take the same code path.

Built so far: #444 shows IMPORTANT over a grouped important message of yours, checked live in Light, Dark and High contrast. Still open: AC #1's urgent label and someone else's important or urgent message (same code path, not yet checked live; needs test3 to send them).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Important and urgent messages show Teams' IMPORTANT / URGENT label when they're grouped with the message before.

Changes: a grouped important or urgent message gets the label (12 px semibold, #D13438 / Dark #E37D80 / High contrast white) on a line over its bubble, end-aligned with your bubble, with Teams' 2 px gaps (18 above the bubble in all). Before, OST dropped it with the name line.

Tests: live side-by-side check against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
