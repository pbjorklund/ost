---
id: TASK-0735
title: >-
  In-call No Microphone notice as Teams: the diagnostic card under the call bar
  when no microphone is found
status: To Do
assignee: []
created_date: '2026-12-12T05:21:00Z'
labels:
  - calls
  - audio
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 on testpc2 (ost-test2, no microphone), read over CDP 2026-12-12 05:13 UTC in a 1184x692 Meet now window: right after joining, Teams shows a user-facing-diagnostics card (data-tid ufd_NoAvailableMicrophone) at the top of the stage. It is 320 px wide and about 90 px tall, centred horizontally (left 50%, translateX -160), 8 px below the stage's top (y 103 under the 92 px bar), absolute with z-index 256, so it moves nothing else (the invite dialog stays at y 234 with or without it). Card: background #FAFAFA, 1 px #F0F0F0 border, radius 8. Title "No Microphone" 12 px regular, 20 px line, #242424, padding 12 12 0. Body "No microphone was found, plug one in or enjoy just listening in." 14 px regular, 20 px line, #616161, padding 8 12. Close button (data-tid callingAlertDismissButton_NoAvailableMicrophone, title Close) with a 20 px dismiss glyph #616161 at the top right (x 721..741 in a card at 432..752). The Mic button is disabled at the same time. OST shows no in-call notice: the string exists only in AudioSettingsPane.qml. Screenshots: meetx scratch shots/s2-invite-a.png (with the notice, behind the invite dialog's backdrop).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Joining a call or meeting with no microphone available shows OST's No Microphone notice where Teams shows it, with Teams' size, colours, text and fonts, in Light, Dark and High contrast
- [ ] #2 The notice's Close button dismisses it as Teams' does, and the notice moves nothing else on the stage
- [ ] #3 The notice appears and goes away under the same conditions as Teams' (joining without a microphone; check a microphone arriving or leaving mid-call)
- [ ] #4 Side-by-side screenshots (Teams 26334 and OST, same window size) in the notes
<!-- AC:END -->
