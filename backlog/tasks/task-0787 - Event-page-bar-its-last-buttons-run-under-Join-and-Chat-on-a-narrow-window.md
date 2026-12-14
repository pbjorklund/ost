---
id: TASK-0787
title: 'Event page bar: its last buttons run under Join and Chat on a narrow window'
status: Done
assignee: []
created_date: '2026-12-13T21:39:00Z'
updated_date: '2026-12-13T22:45:00Z'
labels:
  - calendar
  - bug
  - layout
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On current main (68f091e1) the event page's command bar (MeetingForm, Outlook's page) drew its last buttons under the Join and Chat group once the window was narrow: at 1008x712 the … (More options) sat at x 697-717, 3 px under Join's icon at 714-734, in Light, Dark and High contrast (--cal-overlaps on testpc2 as ost-test2, 2026-12-13 21:16-21:32 UTC / 13:16-13:32 PT). The left row never measured its room against the right group (since TASK-0271, 86b5aeb1, 2026-11-24). An unanswered invitation's bar is longer and collides sooner. Found in the overlap sweep after Randy saw overlapping UI on linuxlt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 At every window width OST allows (800 px up), nothing on the event page's bar overlaps (the --cal-overlaps check: 0 on the page), for your event, your Teams meeting and an unanswered invitation
- [x] #2 The items that don't fit go under the bar's …, from the end, as Outlook's command bar folds them (a menu as its submenu, picked through that menu's own handler)
- [x] #3 A unit test covers how many items fold for a given room
- [x] #4 Checked in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Fix (1a0570b0): MeetingForm's page bar measures its room (the bar less the Join/Chat group) and folds its last items under the bar's …, from the end as Outlook's command bar does: Print, Apps, Private, Categories, Reminder, Busy, Duplicate, Share. A folded menu becomes a submenu of … and picks as on the bar; the …'s own items follow. command_bar.mjs barFold decides how many fold (tests/command_bar.test.mjs). The bar's items say shown; folded ones hide.
Check: --cal-overlaps (HarnessTimers) uses main's single detector, overlap_check.mjs findOverlaps (#534), with the Calendar's rules added there (65fcd83f) and tested in the same tests/overlap_check.test.mjs. Given glyph boxes from TextMetrics (inkOf), texts count when they overlap by 2 x 2 px or more, except two single lines stacked one over the other whose boxes touch by 3 px or less with their glyphs apart. It also reports picture over picture and picture covered (a fill painted over an icon: the … under Join). It covers the four views, the card, the event page, Meet now, Join with an ID, New meeting and its Scheduling Assistant, an unanswered invitation's page and its meeting chat. (The sweeps below ran with the Calendar's first walker, before the merge.)
Live, testpc2 WSL as ost-test2, QML disk cache off, test2's audit events plus dense ones (6 overlapping, 3 all-day, all-week, across weeks, long title, back-to-back), 2026-12-13 (UTC; PT is 8 h earlier):
- Before, main 68f091e1, 21:16–21:32: the page's … under Join at 1008x712, and at 1008x650 in Light, Dark and High contrast.
- Before, base16 (ac981c10, what ran on linuxlt when Randy saw the overlap), 22:27–22:37: 6 overlaps at 1000x700, 10 at 820x600 and 8 at 800x600. An unanswered invitation's Categories, Private and Apps sat under Join and Chat, and Print and … spilled past the bar.
- After (this branch), 22:05–22:45: 0 overlaps and 0 cut on all 13 surfaces in Light at 1008x712, 800x600 (OST's minimum), 820x600, 1000x700, 1184x712, 1384x712 and 1600x712; in Dark at 800x600 and 1000x700; and in High contrast at 800x600. At 1008x712 the invitation's bar reads Accept, Decline, Follow, RSVP, Propose, ▾ | Delete, Share, Duplicate | Tentative ▾ …, then Join and Chat.
- The fold test, --cal-bar-fold-test (ccc68101; 78fac0a2 keeps a folded button's width), as OST Test 6 at 800x600, 2026-12-13 23:18 UTC (15:18 PT), on test6's own Teams meeting "OST TEST 787 fold" (made, then deleted):
  - PASS: fold 6, with Busy, Reminder, Categories, Not private, Apps and Print under the "…";
  - Print gives ["owa:Print"] both ways, Categories' first category ["cat:Red category"] and the same categories, and Private ["private"] and sensitivity private.
  - The commands were held (barCommand) and the form put back, so nothing reached the server.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The event page's command bar no longer draws its last buttons under Join and Chat on a narrow window. As Outlook's does, it folds them under its … from the end, menus as submenus. --cal-overlaps checks every Calendar surface for overlapping or cut-off text and icons; it finds 0 at every size from OST's 800x600 minimum to 1600 wide, in Light, Dark and High contrast. base16, what Randy saw, had up to 10.
<!-- SECTION:FINAL_SUMMARY:END -->
