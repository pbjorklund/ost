---
id: TASK-0636
title: >-
  Calendar as Teams: live sync, work week and first day of week from your
  settings, category colours and tile marks, peek Recap and Remove from calendar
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
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' calendar is Outlook's hosted calendar (docs/spec/calendar.md): changes made elsewhere appear without a reload (Outlook's own sync; Graph /calendarView/delta, CAL §32); Work week shows your mailbox working days and Week starts on your first day of week (mailboxSettings.workingHours, CAL §3, §26); categorized events take their category colour; tiles carry the private lock and webinar / town hall / channel-meeting marks (CAL §6); a past meeting's peek offers Recap beside Chat (CAL §7); an invitee's cancelled meeting offers Remove from calendar (CAL §23).
Gap items: docs/parity/gaps-shell-calendar-files.md §12.1 (1 item), §12.3 (2 items), §12.4 (2 items), §12.6 (1 item), §12.8 (1 item).
Built so far: range-driven loads only (CalendarView.qml:720-727); working hours read (src/api/calendar.rs:2561) and used for shading, but CalLayout.workWeekStart gets no work days (CalendarView.qml:691) and Week starts on Sunday (sundayOf, :680); category presets in Categorize and Filter (CalendarView.qml:240-258, 2913) but fillOf ignores categories (:1003); series and exception icons (:1933); Chat in the peek (:2437) and the Recap tab on the event page (MeetingForm.qml:144); Remove from calendar for personal accounts only (CalendarView.qml:3842-3969).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An event created, moved or deleted in Outlook appears in OST's open calendar as quickly as in Teams desktop, without changing the range
- [x] #2 Work week and Week follow the mailbox's working days and first day of week, checked with a non-default setting side by side with Teams
- [x] #3 Categorized events draw in their category colour, and tiles show the private, webinar, town hall and channel-meeting marks as Teams draws them (light, dark, high contrast)
- [x] #4 A past meeting's peek card and a work account's cancelled invitation show the buttons Teams shows (Recap; Remove from calendar), and they work
- [x] #5 Measured against Teams desktop on winpc; node/cargo tests cover the week-start and work-day layout
- [x] #6 The new meeting form has Teams' working Category, Remind me and Private, and sends them with the new event
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams on the web (CDP) and Teams desktop on testpc2
2. Live sync from Trouter, week options from Outlook, category colours, the new peek card
3. Node and cargo tests, harness runs on testpc1 WSL
4. PR #349
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-09, research (Teams on the web as OST Test 2 in headless Chrome over CDP; Teams desktop 26304 on testpc2, Win 11):
  - Live sync: Teams' Trouter gets `/tpsUpdate/calendar` (`CalendarScenario`, ActionType Create/Update/Delete) ~1.5 s after a change; OST's socket gets it too (it was an "unhandled data frame"). Teams on the web showed a Graph-created event 2.4 s after the 201.
  - Week: Outlook's `UserOptions` (`WeekStartDay`, `WorkingHours.WorkDays` bitmask, start/end minutes, `ShowWeekNumbers`, `FirstWeekOfYear`); Graph has no first day. Work week = the week's work days only, in week order (Mon/Wed/Fri/Sun case checked). The hosted calendar boots from a cached copy, so a fresh Teams shows the old week once (both web and desktop).
  - Categories: tiles take the first category's colour (category enum calendarColor, same shade generator); extra categories as 6x16 marks; private lock. No webinar/town hall/channel-meeting marks exist on tiles (checked on Product demo webinar, Quarterly all-hands).
  - The peek card is now Outlook's compact card (389 wide) on web and desktop; past Teams meetings show Recap; a canceled invitation shows "Remove event" (not "Remove from calendar"), under "…" once ended.
- Built: trouter `EventKind::Calendar` + debounced reload; week options from GetOwaUserConfiguration (cached on the device); dayList model (non-contiguous work week), week start in Week/Month/mini month, working-hours shading, week numbers; category colours and tile marks, tile names; the new card with all its button sets, RSVP section, Cancel/Cancel with a message, Delete event dialog, Recap → meeting chat Recap tab.
- Live check (OST on testpc1 WSL, profile calagent as OST Test 2): --cal-week shows Tue–Sat "December 8–12, 2026 (Week 50)", Week Mon–Sun, Month from Monday; live sync: three Graph-created events appeared 2.07 s, 1.82 s, 1.90 s after the 201 (Teams 2.44 s).
- The new event form: Reminder ▾, Categories ▾ and Private ▾ after Busy ▾, as Teams' New event has them. The event is created with them (checked: "OST cal form F3" arrived Red category, private, with a 60-minute reminder). The form's submit used to drop every field it didn't list; it now passes them.
- Open (#3): Teams draws no webinar, town hall or channel-meeting marks on tiles (checked on a webinar and a town hall). Category colours in Dark and High contrast aren't checked against Teams, because a theme change roams to the shared test PCs.
- PR #349.

- 2026-12-11, category colours by theme (Teams on the web, OST Test 3, events on Mon 12/14, busy; pixels sampled; the fills are drawn at 90 % opacity):
  - Default (light): Red bar #C91F2E, fill #F0B4BA. Orange #AE4E19 / #E8C2AD. Yellow #EBA911 / #FAE5B6. Green #22A71E / #B0E6AE. Blue #12C1F2 / #B8ECFB. Purple #7B6BE9 / #D6D1F9. Private (no category) #666ACA / #CCCEF0 with a lock. Titles 600, near-black (#282828–#414141).
  - Dark: Red #BC0E1D / #6E0C15. Orange #A03E08 / #5E2709. Yellow #DF9B00 / #825C04. Green #12990D / #0E5B0B. Blue #00B4E7 / #046A87. Purple #6C5CDD / #413881. Private #7A7FEA / #494C89. Titles white to #D2D2D2.
  - High contrast: Teams on the web has no high-contrast theme of its own; it follows the system's forced colours. Under emulated forced colours (theme-contrast) every category tile is the same: black fill, white outline, a cyan bar, white title, the lock for private. Teams desktop's own High contrast theme without forced colours can't be chosen on the web, so it is unmeasured here.
  - test3's theme was restored to "Follow operating system theme" and read back. The test events were deleted (none left).
- Next: OST in dark and contrast (`--cal-theme`) against these numbers.

- 2026-12-12 00:20–00:28 UTC, OST against these numbers (testpc2, OST Test 3, the same seven events, --cal-theme; pixels sampled; events deleted afterwards, none left):
  - light: Red bar #C71E2E / fill #EFB4B9. Orange #AD4E19 / #E7C1AD. Yellow #EBA912 / #F9E4B6. Green #22A71E / #AFE5AE. Blue #12C0F3 / #B7ECFB. Purple #7B6AE9 / #D6D1F8. All within 2 of Teams.
  - dark: Red #BD1020 / #6E0C15. Orange #9F3F09 / #5E2709. Yellow #E09C00 / #825C04. Green #129A0E / #0E5B0B. Blue #00B3E7 / #046A87. Purple #6C5BDE / #413881. All within 1 of Teams.
  - contrast: OST tints the category fills (Red #BE111E / #6A0811 …), following Teams desktop's own High contrast theme. Teams on the web under the system's forced colours draws every category black with a white outline and a cyan bar. Categories in Teams desktop's own High contrast theme are unmeasured, which needs a theme change on a Teams desktop account; asked the coordinator.

- 2026-12-12 01:05 UTC, Teams desktop's own High contrast theme (testpc2, OST Test 2, under acct-ost-test2 and teams-testpc2; WebView2 CDP). The theme was switched from "Follow operating system theme" to High contrast and back, and read back. The test events were deleted (none left).
  - Category tiles keep their category tints: fills (computed, alpha 0.9 over black) Red rgba(118,9,19) → #6A0811, Orange #5A2305, Yellow #7E5800, Green #0A5707, Blue #006683, Purple #3D347D. Bars Red #BC0F1E, Orange #A03E08, Yellow #DF9C00, Green #129A0E, Blue #00B4E7, Purple #6C5CDD. Private (no category) uses the calendar's #FFF200 shades: bar #F4E700, fill #8A8300, black text and lock.
  - OST's contrast fills match exactly, and its bars are within 1–2 per channel. No change needed. OST's private tile in contrast is still to be checked on screen.

- Correction (2026-12-12): the 01:08 restore of testpc2's Teams desktop theme didn't hold. Turning the debugging port off restarted Teams, and it came back in High contrast. The page class lagged and had misled the read-back. It was fixed at 03:09–03:14 UTC under the same locks: set to "Follow operating system theme", 60 s for it to sync, then a restart, then confirmed light on the screen after the restart.

- 2026-12-12 03:30–03:36 UTC, the private mark (testpc2, OST Test 3, under acct-ost-test3; the event was deleted afterwards, none left): OST's private tile in dark has bar #7A80EC, fill #484C88, white title and lock (Teams #7A7FEA / #494C89, white). In contrast it has bar #F6E900, fill #8A8300, black title and lock (Teams desktop High contrast: #F4E700 / #8A8300, black). Teams draws no webinar, town hall or channel-meeting marks on tiles (checked earlier on a webinar and a town hall), and OST draws none. So AC #3 holds in light, dark and high contrast: the category colours and the private mark.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In PR #349 (with TASK-0637 and TASK-0643).

- Live sync from Teams' Trouter calendar push.
- Your week from Outlook's options: first day, work days, working hours, week numbers.
- Category colours and tile marks.
- The new peek card, with Recap and Remove event.
- The new event's Reminder, Categories and Private.

Checked against Teams on the web and Teams desktop on testpc2. Node and cargo tests cover the week layout. calendar_week is level with main (747 ms vs 751 ms median, cold).

Still open:
- #3: category colours in Dark and High contrast; Teams has no webinar, town hall or channel-meeting tile marks.

Follow-up in #442: category colours and the private mark checked against Teams in light and dark (Teams on the web) and High contrast (Teams desktop's own theme). OST matches within 1–2 per channel, so no change was needed. --cal-theme was added for the check.
<!-- SECTION:FINAL_SUMMARY:END -->
