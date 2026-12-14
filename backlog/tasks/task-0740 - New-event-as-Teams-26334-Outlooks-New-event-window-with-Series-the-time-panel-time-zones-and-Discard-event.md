---
id: TASK-0740
title: >-
  New event as Teams 26334: Outlook's New event window with Series, the time
  panel, time zones and Discard event
status: To Do
assignee: []
created_date: '2026-12-12T07:09:00Z'
updated_date: '2026-12-12T08:18:00Z'
labels:
  - calendar
  - event-form
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams 26334's New (and New ▾ ▸ Event) opens "New event" in the same 1122 x 764 window as the event page, the calendar area dimmed behind: a toolbar with the Event | Series toggle, Busy ▾, reminder ▾, categories ▾, private ▾, Print and Save (primary, at 1290,128); a card with the charm button and "Add title" (16 px, 649 x 40), "Invite required attendees" with the attendee options ▾, the time line "Mon 12/14/2026 12:00 AM - 12:30 AM" with a room icon and Scheduler, "Add a room or location" and the Microsoft Teams meeting switch (off by default for ost-test2); a card with the body editor (its toolbar at the bottom: attach ▾, pictures, emoji, formatting, Editor, Loop, accessibility) and "Add an agenda"; on the right a day calendar card (‹ calendar › "Mon, Dec 14, 2026" ▾, expand) with the new event drawn on it. Series turns the time line into "Occurs every Monday from 12:00 AM to 12:30 AM effective Mon 12/14/2026 until Mon 6/7/2027"; clicking the time line opens the time panel: Start date, Start time ▾, End time ▾ and the time zone globe; All day and Recurring; Repeat every [1 ▾][week ▾]; day circles S-S (the start day filled); Until Jun 7, 2027 ▾ with a delete button; Time suggestions ⓘ as rows "Occurs every Monday  8:00 AM - 8:30 AM (30 min)  100% available". The globe adds End date and Start/End Time Zone pickers ("(UTC-08:00) Pacific Time (US ..."). Close after a change asks "Discard event" / "Are you sure you want to discard this event?" OK / Cancel. OST opens Teams' older "New meeting" page instead (Details / Scheduling Assistant tabs, Facilitator, date and time pickers, Does not repeat, Add channel, location with Online meeting, the formatting bar on top, the Options pane). OST's page for an existing event is already Outlook's (MeetingForm.outlookPage); a new event should use it too. Measured side by side 2026-12-12 06:40-07:02 UTC (2026-12-11 22:40-23:02 PT): Teams desktop 26334 on testpc2 (WebView2 over CDP; its calendar is Outlook's hosted calendar) as ost-test2, main window 1600 x 852; OST e4121aa4b1 (main + #442, harness build) in testpc2 WSL as ost-test2 at 1600 x 852; test events "OST audit ..." on Dec 14-18 (deleted afterwards). OST's screenshots carry the 36 px "You're in a call with OST Test 3 on another device" banner and Teams' don't; y values here are without it. Screenshots t_* (Teams) and o_* (OST) are kept by the calendar agent.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 New and New ▸ Event open Teams' New event window with its toolbar, fields and day calendar
- [ ] #2 Series, the time panel (repeat, days, until, Time suggestions) and the time zone pickers work as in Teams and save the same event
- [ ] #3 Close asks Discard event as Teams when something changed
- [ ] #4 Compared side by side with Teams desktop 26334 in Light, Dark and High contrast (Teams' theme only through teams_theme.sh), screenshots in the notes
- [ ] #5 A slot's double click opens the New event window at that slot's time, as Teams 26334's (Mon 12/14/2026 10:00 AM - 10:30 AM from a 10 AM slot)
- [ ] #6 Close with nothing changed closes at once, as Teams
<!-- AC:END -->
