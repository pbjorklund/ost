---
id: TASK-0739
title: >-
  Event page as Teams 26334: a 1122 x 764 window over the calendar, not the
  whole pane
status: To Do
assignee: []
created_date: '2026-12-12T07:09:00Z'
labels:
  - calendar
  - event-page
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334 opens an event (the card's expand button, a double click) as a window over the calendar: 1122 x 764 at (273, 68) of the 1600 x 852 window, centred on the calendar area (x 68-1600 under the 48 px title bar). It has a 48 px title strip ("OST audit meeting - Meeting", 14/400 at 16 in; Open in new window and Close, 48 x 48 each, at its right) and the page under it: the toolbar card at y 124 (Event, Series, Cancel, Share, Duplicate, Busy, Reminder, Categories, Private, Apps, Print, ...; Join 78 x 32 and Chat 81 x 32 on the right), the details card 289-1012 and the Tracking pane 1028-1379. Behind it only the calendar area is dimmed; Teams' title bar and app bar are not. OST draws the same page across the whole calendar pane (x 68-1600 from y 48): title strip full width, details card 84-1217, Tracking 1233-1584. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An opened event shows in a window of Teams' size and place over the calendar, with its title strip, Open in new window and Close
- [ ] #2 Only the calendar area is dimmed behind it; Esc and Close shut it as in Teams
- [ ] #3 The page's cards keep Teams' widths inside the window (details 723, Tracking 351)
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
<!-- AC:END -->
