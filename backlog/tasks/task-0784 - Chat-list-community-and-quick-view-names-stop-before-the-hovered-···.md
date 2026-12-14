---
id: TASK-0784
title: 'Chat list: community and quick view names stop before the hovered ···'
status: To Do
assignee: []
created_date: '2026-12-13T20:35:00Z'
updated_date: '2026-12-14T00:17:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Found while checking for overlaps, 2026-12-13 (OST main). On hover a row's ··· (24 x 24 at the row's end, 24 from the list's edge) is drawn over the end of a long name:
- community rows: the name runs to 40 from the list's edge, 16 px under the ··· (Teams' name area for chats and communities ends 58 from the edge, measured 2026-11-29);
- quick view and Copilot link rows: the label is bounded by its badge or the row's end, never by the ···, and the 14-day New badge after it has no right bound;
- team and channel rows: the name runs to 24 from the edge whether or not the ··· shows.
Chat rows already stop the name 10 before the ··· on hover.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A long community name and a long quick view label elide before the hovered ··· (and its badge) in Light, Dark and High contrast, at the narrowest list width
- [ ] #2 A quick view's New badge never runs under the ··· or the count badge
- [x] #3 Team and channel names elide before the hovered ··· as well
- [x] #4 With message previews on, a long preview line ends before the hovered ··· (found in the same review, item 3)
- [ ] #5 Every gap before the ··· is Teams 26334's, measured exactly (CDP geometry), for chat, community, team, channel, Copilot and quick view rows and the New badge
- [x] #6 --chat-overlap-check passes on this branch and fails on main's ChatList.qml
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Also found: with time stamps on, a chat with a call going on drew its time stamp over the call's sound-wave (the stamp right-aligned 28 from the row's end, about 45 wide; the sound-wave at width - 60). Teams shows the time stamp only while the row's aside has no charm (bundles 26334: the simple-collab item's asideContent shows the timestamp when its charm list is empty), so the stamp now gives way to the sound-wave, and the name ends before the sound-wave.

- Live, 2026-12-13 23:44–23:50 UTC, testpc2 WSL as OST Test 2 (int6 build, this branch's QML), Light, list at its narrowest (280), message previews on:
  - --chat-overlap-check: 0 failures, covering a chat row (two-line: name and preview), a community, a team, a channel and the five quick view rows with their New badge. In the log: the two-line chat's ··· starts at 227 of the 279-wide row, and its name and preview end at 219. The community, team and channel names end at 221, the ··· starting at 231. The quick view labels with New end at 184.
  - The same check with main's text limits put back (tools: mkneg.py): 15 failures. The preview ran to 251, the community name to 239, and team, channel and quick view names to 255, all past the ··· at 227 or 231.
- Teams desktop 26334 (testpc2, OST Test 2, CDP geometry, exact; 2026-12-13 23:40–23:47 UTC):
  - On a one-line row the hovered ··· is 24 x 24, 8 from the row's end. The text area (TreeItemLayout main, 2 px end padding) ends 8 before the actions slot, so text ends 10 before the ···. The same holds for chat, community, team header, channel, Copilot and quick view rows (Copilot, Discover, Drafts, chats, OC and OST Test Team: main ends 56 from the list's edge, ··· 24 from it).
  - On a two-line row (previews on) the ··· is 12 from the row's end (the actions slot has no end padding), and the text area, with no end padding, ends 8 before it. OST had the two-line ··· 4 px too far right. It now sits 12 in, and the name and preview end 8 before it.
  - No row carries a New badge today, so the New badge's own gap to the ··· (#2, #5) couldn't be measured. In Teams' bundles the badge sits in the slot after the name, with 10 px (spacingHorizontalMNudge) either side.
- Still open: #1 in Dark and High contrast (the limits don't depend on the theme, but the check ran in Light only); the New badge's measured gap (#2, #5).

Built so far: every chat list row's text (chat name and two-line preview, community, team, channel, Copilot and quick view labels, and a quick view's New badge) ends before the hovered ··· at Teams 26334's measured place: 10 before it on one-line rows, 8 on two-line rows. The two-line ··· sits 12 from the row's end, and a call's sound-wave takes the time stamp's place. --chat-overlap-check checks it all: 0 failures on this branch, 15 with main's limits. Left: the check in Dark and High contrast, and Teams' New badge gap, unmeasured until a quick view shows a New badge (the badge ends with the text area meanwhile).
<!-- SECTION:NOTES:END -->
