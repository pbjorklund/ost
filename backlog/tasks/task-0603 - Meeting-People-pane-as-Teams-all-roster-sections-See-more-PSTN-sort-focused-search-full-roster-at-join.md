---
id: TASK-0603
title: >-
  Meeting People pane as Teams: all roster sections, See more, PSTN sort,
  focused search, full roster at join
status: Done
assignee:
  - '@claude-people-pane'
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-11T18:16:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (spec §6 L589-639): sections in order Waiting in lobby, Presenters ("In this meeting" / "Currently in this call"), Attendees, Interpreters, Following, Others invited (with RSVP status), People added to the chat, Suggestions, View-only attendees, Agents; titles "{{title}} ({{n}})", empty ones hidden, at most 20 rows per root section then "See more" (a drill-in with back "Return to main Participants panel"). Sort: raised hands by rank, you, PSTN, then name (localeCompare). The search box (`roster-participants-search-input`) takes focus when the pane opens. People already in the meeting show their roles, mute state and hands from the first list.
Gap items: docs/parity/gaps-calls-meetings.md §8 (Section structure, Sort order, Search box, Close/drill-in aria, Roster identity: 5 items).
Built so far: desktop/qml/PeoplePane.qml (lobby with Suspected threats, Presenters/Attendees/In this meeting, People added to the chat, search, Close participants pane, hand-rank sort TASK-0597); getAllParticipants keeps id/name/screening only (src/calling/outgoing.rs:628-658).

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The pane shows Teams' sections in Teams' order with counts, hiding empty ones; Others invited carries RSVP status
- [x] #2 A section over 20 rows shows See more, which drills in with Teams' back button and aria
- [x] #3 PSTN participants sort after you and before the rest
- [x] #4 The search box has focus when the pane opens
- [x] #5 Roles, mute and raised hands of people present before you joined show at once (checked live)
- [x] #6 Checked side by side with Teams desktop in the test meeting; unit tests for the sort and sections
- [x] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Stop all spotlights has no confirmation (CallWindow.qml:645), and Lock the meeting isn't hidden while breakout rooms are open (CallWindow.qml:572); "More info" for a single waiting person (LobbyToast.qml:103-106)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Sections, order, counts, RSVP, 20-row cap with See more and the drill-in, hands/you/signer/PSTN sort, search focus: desktop/qml/roster_sections.mjs (node tests) and PeoplePane.qml; traced from calling-roster 26304.
- Live (testpc1 WSL OST as OST Test 3, Teams desktop 26304 as OST Test 2 on testpc2, 2026-12-09): In this meeting / Others invited with RSVP lines and presence, drill-in and back, search focused, matched side by side; OST Test 2's role, mute and raised hand (rank 1) showed on OST's first roster frame; the raised-hand pill and ring match.
- AC7 (recheck gaps): Stop all spotlights now asks first ("Stop spotlighting all videos?", 634992 action "stop"); Lock the meeting is hidden in a breakout room or while the meeting has rooms (calling-roster Ta: breakoutRoomsCount 0); the lobby toast's one-person "More info" link opens the People pane (523598, ECS enableShowParticipantsListLinkInLobby on). Built from Teams' code; not yet seen live (needs two spotlights / breakout rooms / a guest in the lobby).

- Built so far: AC7's three items are built from Teams' code; checking them live needs a guest waiting in the lobby, breakout rooms and two spotlights (follow-up live session).

AC #7 live (2026-12-11, meeting 'OST TEST pp 603 lobby rooms' organized by ost-test2 with organizer-only lobby bypass; OST as the organizer on testpc2 WSL (--prejoin-review=organizer), Teams desktop 26304 on testpc2 as a second organizer endpoint, OST Test 3 waiting from testpc1 WSL):
- One person waiting: OST's lobby toast 'Waiting in the lobby' / 'OST Test 3 More info' / chat, Deny, Admit, with the mute and close glyphs; Teams desktop's toast for the same wait reads the same (UIA: 'Waiting in the lobby', 'OST Test 3', 'More info', 'Mute these notifications', Close). Teams' More info opens the Participants pane at 'Waiting in lobby (1)', as OST's (viewLobby).
- Breakout room open: OST's People pane ··· has Mute all and Download attendance list and no Lock the meeting (before the room: muteAll, attendance, lock); Teams desktop's People pane More actions has only Download attendance list then. Teams' Meeting controls show Lock meeting greyed while the room exists; OST's Controls menu now greys it too (this PR).
- Stop all spotlights: checked in a follow-up run (below).

AC #7 live, Stop all spotlights (2026-12-11, same meeting; OST organizer on testpc2 --prejoin-review=spotlights, Teams desktop 26304 as a second organizer endpoint, OST Test 3 from testpc1): OST spotlighted itself and OST Test 3 (no cameras needed); with two spotlights its People pane ··· offered Stop all spotlights, which asked 'Stop spotlighting all videos?' / 'The videos will no longer be highlighted for everyone in the meeting.' / Cancel, Stop spotlighting (confirmed: spotlights 2 -> 0). Teams desktop's More actions at the same moment: Download attendance list, Stop all spotlights, Lock the meeting; its dialog has the same title, text and buttons at the same 600 px width. Teams' More actions never list Mute all (it's the In this meeting header's button), so OST's ··· no longer does either (this PR).
<!-- SECTION:NOTES:END -->
