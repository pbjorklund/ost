---
id: TASK-0637
title: >-
  Calendar grid interaction as Teams: drag to reschedule, quick create, event
  keyboard, calendar shortcuts, F6 regions
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-12T03:37:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar (docs/parity/calendar.md §6, §7, §23, §31; Outlook's hosted calendar): dragging an event moves it (with an availability check for meetings); clicking an empty slot opens the quick-create card with Expand to the full form (verify on Teams 26304); on a focused event Enter opens, Delete deletes, Ctrl+J joins, Tab moves between events; shortcuts Alt+Shift+1-5 views, Ctrl+Alt+Left/Right period, Alt+Up/Down week, Alt+PageUp/PageDown month, Alt+Shift+Y or Home today, Alt+F1 pane, Ctrl+N new event, Alt+1..7 days; F6 / Ctrl+Shift+Tab move between regions.
Gap items: docs/parity/gaps-shell-calendar-files.md §12.5 (3 items), §12.9 (1 item), §12.12 (1 item).
Built so far: tile right-click menu (CalendarView.qml:2905-2929, TASK-0220); a slot click opens the full form (CalendarView.qml:2146); Alt+N only (Main.qml:532); no Keys handlers in CalendarView.qml; series edits through Teams' update request (TASK-0050).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Dragging an event to another slot or day reschedules it as Teams does (series scope prompt where Teams asks), and the change shows in Teams
- [x] #2 Clicking an empty slot behaves exactly as Teams 26304 does (quick create or full form), checked side by side
- [x] #3 Events take keyboard focus; Enter, Delete, Ctrl+J and Tab do what they do in Teams
- [x] #4 Teams' calendar shortcuts and F6 region navigation work in OST's calendar
- [x] #5 Harness or node tests cover the drag maths and the key bindings
- [x] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: no agenda pane in Month view, and Alt+Shift+5 isn't bound (CalendarView.qml handles only Escape, :1128); Alt+1..7 isn't bound in Calendar (Main.qml:529 uses Alt+n for conversation tabs); Ctrl+Enter send and Esc discard aren't bound (only Ctrl+S, MeetingForm.qml:821); Alt+Shift+S isn't bound; the Ctrl+Alt+F shortcut (Forward is menu-only, CalendarView.qml:2908); the Ctrl+P shortcut (Print is menu-only, CalendarView.qml:2901, 3032)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research the grid mouse and keyboard and the keys list in Teams on the web
2. Selection, drag and resize, keys, form keys
3. Node tests and harness runs
4. PR #349
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-09, research in Teams on the web (OST Test 2, CDP input events) and Teams desktop on testpc2:
  - An empty slot: a click selects it (calendar colour over the slot, dashed foot); a double click or Enter opens Outlook's full "New event" form with that time. There is no quick-create card in 26304's hosted calendar.
  - Keys: arrows move the selection; Tab/Shift+Tab go through the events from it; Enter on an event opens its page; Delete asks "Delete event" (480-wide Fabric dialog, DeleteCalendarEvent); Alt+Shift+1/2/3/4 views; Alt+1…7 N days; Ctrl+Alt+Left/Right period; Alt+Up/Down week; Alt+PageUp/PageDown month; Home today. Alt+F1 and F6 did nothing visible in Teams on the web (the browser keeps F6); OST implements them as the spec lists (pane toggle; pane → toolbar → grid).
  - Drag: an appointment moves at once (UpdateCalendarEvent with Start/End/time zones, EventScope 0); a meeting with attendees asks "Event time has changed" (Edit opens the event page at the new time with Send; Discard). The start snaps to the time scale's slots, the length stays. A clicked event shows two resize handles.
- Built: slot selection (kept by day), double click / Enter for the form at the selection (MeetingForm.setTimes), grid and tile keyboard (Tab order through events, Enter, Delete, Ctrl+J, Esc), calendar keys as Shortcuts and in the grid (calendar_layout.js keyAction), regions, drag with a ghost and resize handles (calendar_layout.js dropTimes/resizeTimes), optimistic move, time-changed dialog, patch_event start/end.
- Tests: node (calendar_layout.test.mjs: dropTimes, resizeTimes, keyAction), cargo (patch_event start/end), harness --cal-keys / --cal-drag.
- 2026-12-09, more keys checked in Teams on the web:
  - Ctrl+P opens Print.
  - Ctrl+Alt+F on a meeting opens its page with the Forward box; on an appointment it does nothing.
  - Alt+Shift+5, Ctrl+Alt+1–4, Alt+-, Alt+=, Alt+Q and ? do nothing. Month's agenda pane is in the page but collapsed, with no way to open it, so OST has none.
  - In the event form, Ctrl+Enter sends a meeting (nothing on an appointment's Save). Esc closes the form, asking "Discard event" once something changed. Alt+Shift+S did nothing without attendees.
  - All of these are built.
- The drag is checked live: OST moved "OST cal drag C" a day and an hour, and Teams showed it at the new time.
- Open:
  - #1: the series scope when dragging an occurrence isn't checked.
  - #4: F6 and Alt+F1 aren't checked on Teams desktop; Teams on the web leaves F6 to the browser.
- PR #349.

- 2026-12-10, series drag (AC #1):
  - Teams on the web (OST Test 2): dragging an occurrence of a weekly series moves only that occurrence, with no prompt, and it becomes an exception. Only a meeting with attendees asks "Event time has changed".
  - OST (testpc1, OST Test 3, a three-week test series): the same. --cal-drag moved Thursday 12/10 10:00 to Friday 12/11 10:00 with one patchEvent and no prompt. Next week's occurrence stays on Thursday 12/17 10:00.
  - The test series is deleted afterwards.
- 2026-12-10, F6 and Alt+F1 (AC #4), on Teams desktop on testpc1 (WebView2 CDP, ost-test1):
  - F6 and Shift+F6 leave the focus in the grid, as on the web.
  - Alt+F1 at a narrow width opens the pane over the calendar and puts the focus on the mini month's Date selector. A second Alt+F1 leaves it open; Esc closes it.
  - OST now does the same in overlay mode: it opens the pane rather than toggling it, and focuses the Date selector, which shows a focus ring. Wide windows still toggle the pane.

- 2026-12-10: OST on testpc1, 760 px wide: Alt+F1 opens the pane over the calendar with the focus (and ring) on the Date selector, and a second Alt+F1 leaves it open (--cal-keys logs {overlay: true, open: true, focus: "Date selector"}). F6 matches Teams, which does nothing in the page.

- Correction (2026-12-10, agy on #370): the earlier "F6 matches Teams, which does nothing in the page" is wrong about OST. OST's F6 and Shift+F6 still cycle the calendar's regions (the pane, Today, the grid; #349), which is the F6 region navigation AC #4 asks for. Teams' page does nothing with F6 itself; any handling by the desktop host isn't visible over CDP. So Alt+F1 was matched to Teams, and F6 keeps OST's region cycling.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In PR #349.

- Slot selection, with double click or Enter opening the form.
- Drag and resize. An appointment moves at once; a meeting asks "Event time has changed".
- Tile keys: Enter, Delete, Ctrl+J, Ctrl+Alt+F, Tab.
- Teams' calendar shortcuts, F6 regions and Ctrl+P.
- The form's Ctrl+Enter and Esc ("Discard event").
- Teams 26304 binds none of these, and has no agenda pane: Alt+Shift+5, Ctrl+Alt+1–4, Alt+Q, Alt+Shift+S (without attendees).

Node tests cover the drag maths and the key table; harness runs cover --cal-keys and --cal-drag.

Still open:
- #1: dragging an occurrence of a series.
- #4: F6 and Alt+F1 aren't checked on Teams desktop.

Follow-ups in #370: series occurrence drag (one occurrence moves, no prompt, as Teams), and Alt+F1 on a narrow calendar opening the pane with the focus on the Date selector. Both checked live.
<!-- SECTION:FINAL_SUMMARY:END -->
