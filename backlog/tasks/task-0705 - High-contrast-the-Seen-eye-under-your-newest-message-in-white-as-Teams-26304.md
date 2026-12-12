---
id: TASK-0705
title: 'High contrast: the Seen eye under your newest message in white, as Teams 26304'
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:08:00Z'
updated_date: '2026-12-12T02:04:00Z'
labels:
  - parity
  - desktop
  - chat
  - accessibility
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354), High contrast theme, chat "OST Test 3" (your newest message read by the other person).

Teams: the read receipt's eye under your newest message is white (#FFFFFF) on black.
OST today: it is cyan (#1AEBFF, the High contrast selected/link colour).

Built so far: TASK-0143 (High contrast theme), TASK-0616 (receipt icon size).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In High contrast the Seen (and Sent) receipt icons are drawn as Teams' (white), checked side by side with Teams desktop 26304 on testpc2
- [x] #2 Light and Dark are unchanged
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Conversation: the receipt icon is root.th.hc(brand, "#FFFFFF"), so it's white in High contrast and brand otherwise. Failed stays red.
- Live check (testpc2, Teams desktop 26334, 2026-12-12 01:45): in High contrast, Teams' Seen eye and OST's are both white on black. Teams' Sent tick in High contrast was white too (02:00 capture, round two).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Read receipts are white in High contrast, as Teams desktop draws them.

Changes: the Sent tick and the Seen eye under your newest message (and the sending and scheduled icons) use white in High contrast instead of the theme's #1AEBFF brand. Light and Dark keep brand; Failed stays red.

Tests: live side-by-side check against Teams desktop 26334 in High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
