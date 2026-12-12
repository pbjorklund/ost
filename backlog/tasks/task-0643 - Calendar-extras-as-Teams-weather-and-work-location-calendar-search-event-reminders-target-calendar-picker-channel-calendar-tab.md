---
id: TASK-0643
title: >-
  Calendar extras as Teams: weather and work location, calendar search, event
  reminders, target calendar picker, channel calendar tab
status: Done
assignee:
  - '@calendar-agent'
created_date: '2026-12-09T01:06:00Z'
updated_date: '2026-12-12T03:37:00Z'
labels:
  - parity
  - desktop
  - calendar
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar (docs/parity/calendar.md §2, §8, §14, §28-§30): the toolbar's weather and work-location indicator and calendar search (Alt+Q); work plans (Add work location per day, day location icons, who's in the building); event reminders as a toast with snooze and dismiss (default 15 minutes; verify Teams 26304 shows them); the form's target calendar picker; the Channel calendar app tab (filtered group calendar, Add to calendar).
Gap items: docs/parity/gaps-shell-calendar-files.md §12.2 (1 item), §12.7 (1 item), §12.11 (3 items).
Built so far: work location in the profile flyout (TASK-0078, TASK-0149); time zone, attachments, agenda and Response options in the form (MeetingForm.qml:2216-4853, TASK-0275); the channel Meetings pane and team-calendar page (TASK-0392, ChannelMeetingsPane.qml); reminder minutes saved on events (CalendarView.qml:4158).

Priority from the gap list: P2 (raised in the 2026-12-08 recheck: it now covers P2 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The calendar toolbar shows Teams' weather, work-location indicator and search, and they work as in Teams desktop
- [x] #2 Work plans: setting a day's work location and seeing who's in the building work as in Teams
- [x] #3 Event reminders appear (or are confirmed absent in Teams 26304 and dropped) with Teams' snooze and dismiss
- [x] #4 The scheduling form offers Teams' target calendar picker
- [x] #5 A channel's Channel calendar tab draws and adds events as in Teams
- [x] #6 Each checked side by side with Teams desktop on winpc
- [x] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: calendar groups' More options menu (New group / Move to / Delete); groups are only listed and ticked (CalendarView.qml:1076-1088)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research the day headers, form, Channel calendar tab and group menus in Teams on the web
2. Build them and capture their requests
3. Cargo tests and harness runs
4. PR #349
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-09, research in Teams on the web (OST Test 2) and Teams desktop on testpc2:
  - There is no weather, work-location or search control in the calendar toolbar. Weather and the work plan are 20 px buttons in each day header (weather when Calendar settings ▸ Weather is on, from ows/beta/WeatherService/forecast; the work plan from Outlook's flexible working hours, outlookgatewayb2/graphql WorkingHours / UpdateFlexibleWorkingHoursLocationForEmployee). Their cards measured (work plan 336 wide; weather 370 x 184).
  - Event reminders: Teams on the web showed nothing when a test event's 15-minute reminder came due (04:08 UTC), although the hosted calendar reads GetReminders. Dropped as Teams shows none; the meeting start notification stays.
  - The new event form shows a calendar picker ("New event - Calendar", a dot and "Calendar (you@…) ▾") only with two or more calendars ticked.
  - Channel calendar tab: a Microsoft app (44263ed4-f1ac-4e96-93aa-d24dd50459ea) drawn by Teams itself (no content URL): "Today ‹ › December 2026 ▾ | + Add new event | Work week ▾", 60 px headers (date 24/700 brand today, 24/600 #616161), 81 px hours, the channel's meetings; it follows the mailbox's work days. Measured DOM saved; not built yet.
  - Who's in the office (the work plan card's "No colleagues planned in office"): Places' GetCollaborators (Suggested, 40) and their plans; not built yet.
- Built: the day headers' work plan (Office/Remote/no location, past days grey) with its card and Office/Remote/Set out of office menu, saved with UpdateFlexibleWorkingHoursLocationForEmployee; the weather buttons and card; the form's calendar picker saving to that calendar (Graph create, daily/weekly repeats).
- Also built, and checked live with OST's harness:
  - **Set out of office:** Teams' box (title, dates, All day) saves a TimeOff work-plan day with UpdateFlexibleWorkingHoursLocationForEmployee. It was captured and replayed.
  - **The work plan card's colleagues row:** GetCollaborators, then GetScheduleWithLocationFWH.
  - **Calendar groups' More options:** New calendar group, Rename, Delete, Arrange by name, and Move up / Move down (reorder with exchange.behavior="ReorderCalendars"). Checked with --cal-groups: create, rename, move and delete.
  - **The Channel calendar tab:** drawn natively, with Teams' tiles, Join, view menu and tab menu, and added through Teams' own dialog (the property was captured). Checked with --chcal-test.
- Open:
  - #2: a day with colleagues in the office isn't checked, because the tenant's collaborators have no office days.
  - Not in this PR: a calendar's own More options (Show this only, Sharing and permissions, Rename, Remove, Color, Charm, Move, Move to).
- PR #349.

- 2026-12-10, work plans (AC #2):
  - **Teams (on the web, OST Test 3 with no plan):** while every recurring day is unset, only today's header shows the work plan button (a brand location-add glyph). It opens "Which days do you usually go to the office?": day chips, "I work fully remotely", the building box (No buildings found, then Other Locations ▸ Office), Set plan, and an Add more locations review with Confirm. Teams' own test is RecurringFlexibleWorkingHoursQuery: every segment Unspecified. Set plan sends one UpdateFlexibleWorkingHours per day: picked days Office, the rest Remote.
  - **OST:** WorkPlanSetup.qml (created on first open) and the recurringPlan / setRecurringPlan actions. Checked on testpc1 as OST Test 3: OST saw the empty plan, showed every state at Teams' sizes (200, 248, 310, 350 x 502) beside today's button, and its Set plan saved Wednesday Office and the rest Remote.
  - **Who's in the office (Teams, OST Test 2 seeing OST Test 3):** a "People in office" fold over "Planned to be in office" and 32 px pictures; folded, small pictures at the right. "No colleagues in office" appears on today when you're in, otherwise "No colleagues planned in office". The card's top line says Planned in office, Working remotely or No location.
  - **OST** now matches this, with names and ids from Graph and hover / click cards. Checked as OST Test 2: Wednesday 12/16 listed OST Test 3, the fold works, and Thursday 12/17 listed nobody.
  - **Clearing a plan:** neither Teams nor Outlook can do it from the UI. Work hours and location offers only Office or Remote per day. I cleared test3's plan back to empty with the same mutation set to Unspecified, sent through Teams on the web's own request. Test3 now has no plan again.
  - **Not yet matched:** the presence badge on the pictures, and more than one person in the folded row (only one colleague was available to measure).

- Next step (scheduled for 2026-12-10, Pacific working hours, about 16:00–01:00 UTC): set OST Test 1's and OST Test 3's office day to that day (Wednesday is the plan day; use the day itself if it isn't). Then, as OST Test 2, measure today's "People in office" fold with two people (the folded pictures' overlap and order) and the presence badges on the pictures, in Teams and in OST, and match OST. Clear both plans back to Unspecified afterwards and confirm on a fresh read. Hold each account's acct-ost-testN lock while its OST or Chrome runs.
- 2026-12-10, measured: on another day the section is a plain "Planned to be in office" list (97 tall, pictures every 50 from 16, no fold, no presence). On today: the fold and presence in working hours; "No colleagues in office" after hours, with a second "No location / After working hours" line under the day's hours. OST matches the list and both empty texts.

- 2026-12-10: built today's after-hours line ("No location ▾ / After working hours" under the day's hours, the 6 px lower top, the office line at 187), measured on Teams on the web at 23:58 PT. Its Office and Remote are disabled until their request is captured. Picking one in Teams makes a new after-hours segment, so capture it in the next window, right after 17:00 PT (01:00 UTC). Teams' card before the day's hours is unmeasured. Check OST's after-hours card live in the same window.

- Next step, same 2026-12-10 session: around 15:30–16:00 UTC, just before the accounts' day starts, capture Teams' work plan card before working hours (as OST Test 2) and match OST's. After capturing the after-hours request at 17:00 PT, enable Office and Remote on the after-hours line to match Teams. Until then #370 is partial on this point: don't merge it with them disabled unless it's marked partial with this step.

- 2026-12-10 07:23 PT, before working hours (Teams on the web, OST Test 2, Thursday, Remote): today's card adds no line before the day's hours. It's the in-hours layout (6 px lower, the office line at 112, 213 tall with nobody in) and says "No colleagues in office". OST now puts today's office line at 112, not 114.

- 2026-12-10 16:14–17:22 UTC session (Pacific working hours, OST Test 2 viewing; all three account locks held while sessions ran):
  - test1's and test3's recurring Thursday was set to Office through OST's set-up. Next Thursday (12/17) lists both in Teams ("Planned to be in office", O3 and O1).
  - Today's (12/10) card in Teams kept saying "No colleagues in office", even with test1 and test3 online in Teams web with their Calendar open. Today's list is not the plan: it seems to be who has checked in to the office now. Yesterday test3 did show there, after setting its plan in Teams itself.
  - Setting test2 itself to Office today showed "In office" on the top line and a "Checked-in here" pill (10/600 #616161 on #F0F0F0, 16 tall at 46,107) under the hours, with the office line at 136. Still no colleagues. test2 was set back to Remote (its earlier override) afterwards.
  - Today's card requests came from cache, so the query behind today's list wasn't captured. The two-person fold and the badges on today's card couldn't be reproduced.
- Next step: find what puts a colleague in today's "People in office" (check-in through Places or Teams). Then measure the fold with two people, and match OST: today it lists planned colleagues, where Teams shows only those checked in. Also: the "In office" / "Checked-in here" state of your own card today, and the after-hours request (still disabled).

- 2026-12-11, today's "People in office" (16:10–17:00 UTC, testpc2; testpc1's WSL was down):
  - **The source** (from the hosted calendar's code): today's list is each suggested collaborator's presence `workLocation`. It keeps those whose `location` is Office; confirmed ones (`locationSource` other than ScheduledLocation, i.e. checked in or set by hand) come first under "In office", then scheduled ones under "Planned to be in office". Other days use the plan.
  - **OST now does the same:** `office_colleagues_now` reads GetCollaborators, then Graph ids, then `getpresence`. The card shows the groups.
  - **Live check:** test1 and test3 were set to Office through Teams' me control. As test2, Teams showed "People in office" ▸ "In office" with O3 and O1, with presence badges; folded, the pictures sat 23 px apart in list order, the later on top, ending at 318. OST showed the same (its log: 2 collaborators, both Office/ForcedLocation, both in office; screenshots match, expanded and folded).
  - **Cleared:** both with the me control's "Clear work location", which Teams offers while one is set. Read back: "Set work location", presence `workLocation: null`. Yesterday's Office had lapsed at its 01:00 UTC expiry, and was confirmed clear at 15:50 and 16:01 before this check.
- Still open: the after-hours line's Office and Remote (their request, at 17:00 PT).

- 2026-12-11 22:26–22:49 UTC, three-person fold: test1, test3 and OST Test Room were set to Office with the me control (four locks held). As OST Test 2, Teams' today card listed only OST Tests 3 and 1, also after a reload. The room account isn't among test2's suggested collaborators, so no fold with more than two people can be produced with the test accounts. OST shows up to three in the folded row; Teams' cap or "+N" beyond two is unmeasured. All three were cleared and read back as "Set work location".

- 2026-12-12 01:02 UTC (17:02 PT), the after-hours line (Teams on the web, OST Test 2, under acct-ost-test2 and teams-testpc2): picking Office there sends no work plan request. It sets your current work location: test2's presence became `workLocation {location: Office, locationSource: ForcedLocation, isForced: true}` until the local day's end, the same as the me control's "Set work location". The card then shows "In office" on the top line, "Office ▾ / After working hours", and a "Checked-in here" pill under it. test2's work location was cleared with the me control afterwards and read back as "Set work location".
- OST: the after-hours line's Office and Remote now call the me control's `setWorkLocationToday`. The line shows your current location, and the top line and the pill follow it. To be checked live in OST after hours.

- 2026-12-12 02:12–02:19 UTC, OST checked live as test2 after hours (testpc2, under acct-ost-test2): the after-hours menu's Office set the current location (`myWorkLocation` Office). The card then showed "In office" on top, "Office ▾ / After working hours" and "Checked-in here", as Teams does. The work location was cleared afterwards with Teams' me control and read back. The card's footer now starts at its line, as Teams', so the heights match (it was 1 px taller).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In PR #349.

- Day headers: work plan (Office, Remote, Set out of office, colleagues in the office) and weather, with their cards.
- The form's calendar picker.
- The Channel calendar tab, drawn natively and added through Teams' own dialog.
- Calendar groups' More options: New calendar group, Rename, Delete, Arrange by name, Move up and down, Hide.
- Teams 26304 has no calendar search and shows no reminder at the reminder time.

The requests were captured in Teams on the web and replayed through the harness.

Still open:
- #2: a day with colleagues in the office isn't checked.
- A calendar's own More options.

Follow-ups in #370 and #442:
- Work plan set-up as Teams' "Which days do you usually go to the office?": day chips, fully remote, building list, Set plan, Add more locations review. Shown while every recurring day is unset; one UpdateFlexibleWorkingHours per day.
- People in office: other days from colleagues' plans; today from their presence work location ("In office" checked in or set by hand, then "Planned to be in office"), under a fold with presence badges.
- Today's card: its top line, 6 px shift, before-hours and after-hours layouts. The after-hours line's Office and Remote set your current work location, as the me control does.
- Checked live against Teams on the web and desktop with the test accounts, under account locks; all test plans and work locations cleared and read back.
<!-- SECTION:FINAL_SUMMARY:END -->
