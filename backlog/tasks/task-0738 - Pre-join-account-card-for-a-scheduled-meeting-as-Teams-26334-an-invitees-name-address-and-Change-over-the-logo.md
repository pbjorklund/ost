---
id: TASK-0738
title: >-
  Pre-join account card for a scheduled meeting as Teams 26334 (an invitee's
  name, address and Change over the logo)
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T07:08:00Z'
updated_date: '2026-12-13T16:57:00Z'
labels:
  - calls
  - pre-join
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 on testpc2 (ost-test2, 2026-12-12 07:04 UTC, CDP) opened OST Test 3's scheduled meeting "OST prejoin header check" (from its msteams:/l/meetup-join link). Its pre-join showed the account card hanging under the title row and banner: white, 290 x 66 at y 68 (under a 36 px banner), shadow (0 0 2 rgba(0,0,0,.12), 0 2 4 rgba(0,0,0,.14)), with the 40 px picture, "OST Test 2" 14/600, "ost-test2@scnetsolutions.com" 12/400 on a 17.1 px line and "Change" (12, brand, underlined). The logo sat 19 px under the card in the large layout and 25 in the compact one. OST shows its account card only for a meeting opened from a Teams (free) link (PreJoin.fromLink); for this scheduled meeting OST showed none (OST Test 3, the organizer, opened from its calendar). The spec (call-and-meeting-window.md, Pre-join structure) has Teams' rule: Auth.enableAccountSelectionOnPreMeetingJoin, meetings only, not ad hoc. Screenshot: meetx scratch shots/s8-teams-sched-1184x712.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 When Teams shows the card is settled live on 26334: a scheduled meeting opened from Teams' calendar, from a link, as organizer and as invitee; Meet now
- [x] #2 OST shows the account card in the same cases, with Teams' size, shadow, text and Change
- [x] #3 The header under it (logo, heading, date line, cards) sits where Teams puts it, in the large and compact layouts
- [x] #4 Side-by-side screenshots in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2 invited to OST Test 3's "OST account card check", CDP, 2026-12-12 07:47-07:50 UTC, no banner):
- Opened from Teams' own calendar (Month view: the day's +2, then Join Teams meeting in the peek card): the card shows. It also showed at 07:04 for a meeting opened from its msteams:/l/meetup-join link. Meet now's pre-join has none (05:13, 06:16 and 07:48 reads). So the rule is the code's "meetings only, not ad hoc", not "opened from a link".
- Not observable here: Teams as the meeting's organizer (Teams on testpc2 is ost-test2, the invitee). Teams' code puts no role in the rule.
- The card: 290 x 66 at y 32 (under the title row; under a banner at 68), white, shadow 0 0 2 .12 + 0 2 4 .14; picture 40, name 14/600, address 12/400 on a 17.1 line, Change 12 brand underlined.
- Under it, read at 1184 and 1008 wide and 650, 712 and 800 tall: logo top = card bottom + max(25, (H - card bottom - B)/2), B 550 large and 528 compact. Heading = logo + 59 in both layouts. Preview = heading + 73 (compact 67). Numbers: 1184x650 logo 123, heading 182, preview 255; 1184x712 130/189/262; 1184x800 174/233/306; 1008x650 123/182/249; 1008x712 141/200/267; 1008x800 185/244/311.

OST (this branch's QML through OST_QML_DIR on the integration harness build, ost-test3 as organizer opening the meeting from its calendar, 07:55 UTC): the card shows (66 tall). Logo, heading and preview are exactly as Teams at all six sizes (shots/s9-ost-acct-1184.png against Teams' s9-teams-cal-1184.png, meetx scratch).
- The card shows for a scheduled meeting (not Meet now: !meetNow && contextType) as well as for a Teams (free) link. It is 66 tall. The block uses per-kind heights (Meet now 564 / 542, scheduled 550 / 528) and is centred under the card when it shows. A scheduled meeting's heading is 59 under the logo, and its cards 132 (126) under the logo.

- AC #1, all four combinations live on Teams 26334 (testpc2, ost-test2):
  - invitee from the calendar (2026-12-12 07:49) and from a link (07:04): card shown;
  - organizer from the calendar (2026-12-12 10:40: "You're the organizer", "OST organizer card check") and from a link (2026-12-13 16:54, "OST organizer link check", the link copied from Teams' own Join menu and opened through msteams:): card shown, with logo 130, heading 189 and preview 262 at 1184x712, the same as for the invitee;
  - Meet now: no card.
  So the rule is a scheduled meeting, whatever your role and however it was opened. Both test meetings are cancelled.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The pre-join shows Teams' account card for a scheduled meeting, as Teams 26334 does (not only for a meeting link), and lays the block out under it as Teams does.

Changes:
- PreJoin.qml: the card shows for a scheduled meeting (!meetNow && contextType) as well as a Teams (free) link, and is 66 tall. The block height depends on the kind (Meet now 564 / 542, scheduled 550 / 528) and is centred under the card, at least 25 below it. A scheduled meeting's heading sits 59 under the logo and its cards 132 (126) under it. The narrow layout starts under the card.
- docs/spec/call-and-meeting-window.md: the card and the block under it.

Tests: Teams 26334 read live as invitee and organizer, from its calendar and from links, with Meet now as the contrast. OST matched exactly at 1184 and 1008 wide and 650 / 712 / 800 tall; qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
