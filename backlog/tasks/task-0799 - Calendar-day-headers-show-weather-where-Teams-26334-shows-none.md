---
id: TASK-0799
title: Calendar day headers show weather where Teams 26334 shows none
status: To Do
assignee: []
created_date: '2026-12-14T03:25:00Z'
labels:
  - calendar
  - weather
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST shows each day's weather in the Calendar's day headers when Calendar settings ▸ Weather is on (WeatherEnabled, the forecast from Outlook's WeatherService). Teams desktop 26334 shows none for OST Test 2, whose WeatherEnabled is on (OST draws it). The same goes for Teams on the web. The hosted calendar's gate, from its own code (owa.94462 module 862632, read over CDP on testpc2 on 2026-12-14 03:20-03:25 UTC / 2026-12-13 19:20-19:25 PT): weather isEnabled when UserOptions.WeatherEnabled != 1 (1 Disabled, 2 Enabled, 0 FirstRun), and isSupported only when the flight "cal-mf-calendarWeatherDetails" is on and neither host check holds. The two checks are module 392665's o() (privacy: "experiences that download online content" turned off: !downloadContentEnabled, or ExperiencesDownloadingContent off) and module 62254's T() (optional connected experiences off: !optionalExperiencesEnabled). isWeatherAvailableForDate then needs the day inside the multi-day forecast. One of these is false for test2 in Teams, so OST draws weather where Teams draws none.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST follows Teams' exact weather gate: WeatherEnabled not Disabled, the flight cal-mf-calendarWeatherDetails on, and neither privacy switch off (experiences that download online content; optional connected experiences), each read for the account as the hosted calendar reads it
- [ ] #2 Checked against Teams desktop 26334 for an account with weather on
<!-- AC:END -->
