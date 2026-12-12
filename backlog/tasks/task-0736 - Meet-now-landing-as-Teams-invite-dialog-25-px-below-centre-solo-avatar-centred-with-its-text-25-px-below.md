---
id: TASK-0736
title: >-
  Meet now landing as Teams: invite dialog 25 px below centre, solo avatar
  centred with its text 25 px below
status: To Do
assignee: []
created_date: '2026-12-12T05:21:00Z'
labels:
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop 26334 on testpc2, read over CDP 2026-12-12 05:13 UTC in a 1184x692 Meet now window (ost-test2 alone). The Invite people to join you dialog is a Fluent v0 ui-dialog (400 x 274) with margin-top 50 px inside its ui-dialog__overlay, a fixed full-window flex column centred both ways, so its top is (window height - dialog height)/2 + 25: y 234. OST (harness build, same window size, ost-test3) centres it at y 209. Dismissing Teams' No Microphone notice does not move it (still y 234): the notice is absolutely positioned. On the stage (y 95..689, centre 392) Teams centres the 154 px avatar (y 315) and places the 24 px semibold Invite people to join you text 25 px below it (y 494, an absolute row with margin-top 102 from the stage's middle). OST centres avatar + 24 px gap + text as one Column, so its avatar is at y 287 and its text at y 465, 28-29 px higher than Teams'.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The invite dialog's top is (window height - dialog height)/2 + 25 at every window size, as Teams'
- [ ] #2 Alone in a meeting, the avatar is centred in the stage and the status text's top is 25 px below the avatar, as Teams'
- [ ] #3 Teams and OST measurements at the same window size in the notes
<!-- AC:END -->
