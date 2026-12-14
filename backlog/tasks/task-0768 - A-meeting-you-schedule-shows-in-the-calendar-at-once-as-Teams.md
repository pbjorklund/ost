---
id: TASK-0768
title: A meeting you schedule shows in the calendar at once, as Teams
status: To Do
assignee: []
created_date: '2026-12-12T10:45:00Z'
labels:
  - calendar
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After a successful schedule, backend_calendar's calendar_action refreshes once, at once (refresh_calendar), only the stored calendar_range, with no retry; CalendarView reloads only the other calendars (loadExtraEvents). So a new meeting shows only when the server's calendar view already has it: in the meeting-extras agent's session (2026-12-12) one scheduled as ost-test2 (profile meetx2) never appeared in about 2 minutes, one as ost-test3 (meetx3) after about 10 s. Teams shows a new meeting at once. Put the event the create call returns (the middle tier's value, or Graph's event for another calendar) into the view at once, keep it until a read has it (then the read's copy wins), refresh the range on view again shortly after until it does, and refresh the visible range even when none is stored.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A meeting or event you schedule shows in the calendar as soon as the create call answers
- [ ] #2 It stays through a refresh that doesn't have it yet and gives way to the server's copy once a read has it
- [ ] #3 The refresh covers the range on view even when none was stored, and runs again until the new event is in it (or a minute passes)
- [ ] #4 Unit tests: the created event read from the middle tier's and Graph's answers; the merge keeps a pending event and drops it once read
- [ ] #5 Live: scheduling as ost-test2 shows the meeting at once, and it stays
<!-- AC:END -->
