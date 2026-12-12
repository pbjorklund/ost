---
id: TASK-0682
title: Settings card icons and skin tone swatches as Teams
status: To Do
assignee: []
created_date: '2026-12-11T23:57:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams uses different card icons on Chats and channels (Compose: pencil; Read receipts; In post channels, show recent activity; Suggested replies), Privacy (Do not disturb) and Appearance (Skin tone preference: hand), and its six skin tone swatches are the emoji tone colours (yellow, then the five Fluent emoji skin tones).
OST shows a keyboard, an eye, sort arrows, a sparkle chat, a filled DND circle and an emoji face, and lighter flat swatches.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each Settings card shows Teams' icon (regular, 20 px) in every theme
- [ ] #2 The skin tone swatches use Teams' colours
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
