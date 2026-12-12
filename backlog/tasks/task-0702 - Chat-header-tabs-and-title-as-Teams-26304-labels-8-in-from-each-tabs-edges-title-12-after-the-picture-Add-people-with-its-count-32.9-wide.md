---
id: TASK-0702
title: >-
  Chat header tabs and title as Teams 26304: labels 8 in from each tab's edges,
  title 12 after the picture, Add people with its count 32.9 wide
status: To Do
assignee: []
created_date: '2026-12-12T00:07:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) at the same 1384 x 851 content size; chats "OST Test 3" (1:1) and "OST group test" (group). Teams measured through its WebView2 (CDP), OST through its item tree.

Teams:
- Each tab (role tab, data-tid tab-item-com.microsoft.chattabs.*) is its label (14 px; 600 when selected) plus 8 each side (6 padding and a 2 px inner margin), 56 tall at y 50: in the 1:1 chat Chat 45.22 at 544.17, Shared 60.02, Notes 53.56, Recap 54.13, Storyline 72.34, then Add a tab (32) at 829.44.
- The title (18/700) starts 12 after the 32 px picture: 452 for a picture at 408.
- In a group chat, Add people and agents with its count ("3") is 32.91 wide at 1228.09, Meet now 101.84 at 1098.25.

OST today:
- Each tab is its label plus 6 each side, so 3.7 to 6.3 narrower: Chat 41.55, Shared 54.88, Notes 48.66, Recap 49.45, Storyline 66.02; Add a tab ends up at 801.25, 28 px left of Teams'.
- The title starts at 449 (3 px left).
- In a group chat, Add people with its count is 36.89 wide, so it, More call options and Meet now sit 4 px left.
- Font metrics (Selawik vs Segoe UI) are within 2 to 4 % for these labels; the gap is the inset.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every chat and channel tab is its label plus 8 each side, as Teams' (positions match Teams desktop within 1 px in a 1:1, a group chat and a channel)
- [ ] #2 The title starts 12 after the conversation's picture
- [ ] #3 Add people and agents with its count is as wide as Teams' (32.9 for a one-digit count), and the buttons before it line up
- [ ] #4 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
