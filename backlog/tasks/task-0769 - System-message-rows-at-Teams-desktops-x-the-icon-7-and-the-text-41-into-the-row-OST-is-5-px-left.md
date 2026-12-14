---
id: TASK-0769
title: >-
  Message column at Teams desktop's x in wide windows: OST's rows (system
  messages, avatars, names) sit 5 px left at 1600 px
status: Done
assignee: []
created_date: '2026-12-13T16:12:00Z'
updated_date: '2026-12-13T23:09:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen while checking TASK-0706 (2026-12-12, testpc2, Teams desktop 26334 at a 1600 x 852 page, OST as test2 at the same size, chat "OST Test 3").

Teams draws a system message (ChatControlMessage, data-tid chat-pane-item) as a 30 px row:
- the row starts at x 522;
- its 20 px icon is 7 in (529), y +8.2;
- its text starts 41 in (563), y +10.2.

OST's event rows put the icon at 524 and the text at 558: 5 px left of Teams', for every event row (member added, renamed, call, recording, Show hidden chat history...). The text lands 5 px left of the message column that Teams lines it up with (the author line's x).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every system message row (calls, members, renames, recordings, hidden history...) puts its icon and text where Teams desktop does, within 1 px, checked live against Teams on testpc2
- [x] #2 Compared side by side in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Correction from the same captures (h706c, 1600 x 852): it isn't only system messages. Others' avatars start at 523 in Teams and 518 in OST, and the author lines at 563 and 558. So OST's whole message column is 5 px left at this width. At 1384 px (the earlier audit sessions) the column matched.
- Teams' chat-pane-item: x 420, 950 wide at a 1384 page (conversation 996 wide); x 522, 952 wide at a 1600 page (conversation 1212 wide).
- OST's centring (colShift: (width - 14 - 1042) / 2, runway 1042 from TASK-0615's web measurement) gives a different left edge. Teams desktop's runway and centring need measuring at several widths first.

- Resolved 2026-12-13 22:55-23:05 UTC (testpc2, Teams desktop 26334, under acct-ost-test2, acct-ost-test3 and teams-testpc2): not an OST bug. Teams' test2 profile had a dragged chat-list width saved in localStorage (tmp.teams-layout-slot-size-persistence, standard.mid-nav.width 23.121 vw), so its list was 370 px at 1600 against the default 360 (Teams' MID_NAV default, as OST's ChatList.defaultWidth: 280 under 1280, 320 from 1280, 360 from 1500).
- Teams' message column, swept with a CDP viewport override at 1000-2100 px: the runway (message-pane-list-runway) is at most 1042 wide with 32 px padding, centred in the pane less a 14 px scrollbar gutter. That is OST's colShift / gutL rule.
- With OST's list at the same 23.121 vw, OST's row start equals Teams' chat-pane-item x: 420 / 522.97 / 638 / 788 at 1384 / 1600 / 1800 / 2100. Event rows' icon and text at the row start +6 / +40 match too.
- After Teams' saved width was removed (and Teams restarted), Teams' item x is 380 / 420 / 420 / 468 / 518 / 618 at 1100 / 1300 / 1384 / 1500 / 1600 / 1800, OST's at its default. The brief now says to check this before any column measurement.
- No code change.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
No OST change: the 5 px column offset at 1600 px came from a dragged chat-list width saved in testpc2's Teams profile (23.121 vw instead of the stepped 280/320/360 default). With equal list widths OST's message column, avatars, author lines and event rows land exactly on Teams'. Teams' saved width was reset, and the parity brief now requires checking it before column measurements.
<!-- SECTION:FINAL_SUMMARY:END -->
