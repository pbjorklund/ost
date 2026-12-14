---
id: TASK-0742
title: >-
  Calendar card shows no buttons since TASK-0636: Join, Chat, Accepted, Recap,
  Edit and More
status: To Do
assignee: []
created_date: '2026-12-12T07:10:00Z'
updated_date: '2026-12-12T07:18:00Z'
labels:
  - calendar
  - card
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
No calendar card in OST has shown its button row since TASK-0636 (6a33fc370, 2026-12-08; main only, after v0.5.0): no Join ▾, Chat, Accepted ▾, Recap, Edit/Delete or More on any card. The row (CalendarView's peekButtons Flow) was visible while children.some(c => c.visible), but an item's visible reads false while its parent is hidden, so the row, hidden for the card's first (empty) event when the popup was built, never came back. Confirmed with a 10-line QML file under offscreen qml6; join_url itself was set (the event page's eventOptions call got it). Found in the calendar audit: Teams 26334's card for "OST audit meeting" (a Teams meeting made through Graph) is 389 x 148 with its button row 12 under the organizer line: Join (80 x 32, left corners round) and its ▾ (24), Chat 81 x 32 and More options 32 x 32 (outlined #D1D1D1, 14/600, 8 apart); OST's was about 389 x 105 with no buttons. Measured 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP) as ost-test2, 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The card shows its button row and buttons whenever their conditions hold, whatever card was shown before
- [ ] #2 A harness regression test shows a card with a join link, then one without buttons, then the first again, and checks the row and Join are visible (fails on the old binding)
- [ ] #3 Join on a Teams meeting's card opens that meeting's pre-join, and Chat opens its chat, live
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
