---
id: TASK-0701
title: >-
  Message list spacing as Teams 26304: the list ends 31.8 over the compose box
  (gutter), whole-pixel 36 px bubbles 38 apart
status: To Do
assignee: []
created_date: '2026-12-12T00:06:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) at the same 1384 x 851 content size; chat "OST Test 3" (a run of short messages of yours), Light, Dark and High contrast. Teams measured through its WebView2 (CDP), OST through its item tree.

Teams:
- The message list (data-tid message-pane-list-viewport) ends at y 749.19, 31.81 over the compose box (781): the 25.81 px chat-pane gutter box (data-tid chat-pane-gutter-box, where "… is typing" shows) and 6 px sit between them. The newest message's bottom is 34 px over the box.
- A one-line message: the bubble (data-tid chat-pane-message) is 36 tall (padding 6 / 15 / 8, a 20 px line in a 24 px block), its row (chat-pane-item) 38, so a run of messages is 38 apart, on whole pixels.

OST today:
- The list is anchored 12 over the compose box (Conversation.qml list anchors.bottomMargin: 12, from the first commit), so the newest message sits about 22 px lower than Teams' and the gutter's typing indicator overlaps it.
- One-line bubbles are 35.3 tall, 37.3 apart (0.7 px short per message: 7 px over ten), and land on fractional y positions, which blurs their edges (visible in the zoomed captures).

Built so far: TASK-0615 (grouped corners, max widths, margins; grouped corners match Teams here).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The list ends 31.8 over the compose box as Teams' (the gutter box free for the typing indicator), checked with a typing indicator showing
- [ ] #2 A one-line message's bubble is 36 tall and a run of them 38 apart, on whole pixels, as Teams'
- [ ] #3 Multi-line messages, replies with quotes, reactions and timestamps keep Teams' heights (spot-checked against Teams desktop)
- [ ] #4 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
