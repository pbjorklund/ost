---
id: TASK-0725
title: >-
  Activity banners worded and badged as Teams 26304 toasts: account header,
  avatar badges, toast headlines
status: To Do
assignee:
  - '@shell-agent'
created_date: '2026-12-12T02:18:00Z'
labels:
  - parity
  - desktop
  - notifications
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Side by side on 2026-12-12 (Teams 26304 on testpc2 as OST Test 2, Light; OST on testpc1 WSL as OST Test 2, X11 banners; same activity from OST Test 3), the banners match in size, colour and timing, but differ in content:
- Header: Teams shows the account line (ost-test2@... - Secure Coa..., truncated) and, for some, a red badge; OST shows its app name.
- Avatar: Teams badges the sender picture with the reaction glyph (thumbs up) or a red @ mark for mentions; OST shows none, and once drew the initials over the photo (OST Test 3 @General).
- Headlines and place lines: a channel reply reads OST Test 3 replied in a thread (OST: replied to message); a channel mention reads OST Test 3 @mentioned OST Test Team in General (OST: mentioned General); a chat reaction is in Chat with OST Test 3 (OST: In chat with you).
Teams words its toasts in its shared worker toast resolvers (X1t/JUt/vTe/GJ/r1t), separately from the feed rows.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A banner's header shows Teams' account line in place of OST's name, checked side by side with Teams desktop
- [ ] #2 Reaction and mention banners carry Teams' avatar badge (the reaction glyph, the mention mark), and the photo is never drawn over by initials
- [ ] #3 Each activity type's banner headline and place line read as Teams' toast for it (replies in a thread, team and channel @mentions, chat reactions), checked side by side
- [ ] #4 Unit tests cover the toast wording per activity type
<!-- AC:END -->
