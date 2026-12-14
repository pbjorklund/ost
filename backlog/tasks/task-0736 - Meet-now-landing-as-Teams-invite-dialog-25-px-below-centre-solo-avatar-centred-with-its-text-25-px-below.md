---
id: TASK-0736
title: >-
  Meet now landing as Teams: invite dialog 25 px below centre, solo avatar
  centred with its text 25 px below
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T05:21:00Z'
updated_date: '2026-12-12T08:26:00Z'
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
- [x] #1 The invite dialog's top is (window height - dialog height)/2 + 25 at every window size, as Teams'
- [x] #2 Alone in a meeting, the avatar is centred in the stage and the status text's top is 25 px below the avatar, as Teams'
- [x] #3 Teams and OST measurements at the same window size in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's invite dialog and solo stage layout live over CDP (with and without the No Microphone notice)
2. Place OST's InviteDialog 25 px below centre and split the solo stage Column into a centred avatar and a text 25 px below it
3. Live-check OST with the patched QML (OST_QML_DIR) at the same window size
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams desktop 26334 on testpc2 (ost-test2 alone in a Meet now, 1184x692, CDP, 2026-12-12 05:13 UTC):
- The dialog is a Fluent v0 ui-dialog (role dialog, 400 x 274) with margin-top 50 px inside ui-dialog__overlay, a fixed full-window flex column with align-items and justify-content centre. Its top is (692 - 274 - 50) / 2 + 50 = 234, i.e. (H - h) / 2 + 25.
- Dismissing the No Microphone notice (ufd_NoAvailableMicrophone, absolute, z 256 in the stage) leaves the dialog at y 234: the notice moves nothing. The 25 px was a real gap.
- Stage y 95..689 (centre 392): the 154 px avatar at y 315 (centred alone), the 24 px semibold text at y 494 (an absolute row with margin-top 102 from the stage's middle: 25 below the avatar).

OST before (harness build of main, ost-test3, same 1184x692): dialog y 209 (centred); stage 98..686 (centre 392); avatar y 287, text y 465 (avatar + 24 + text centred as one Column), 28-29 px higher than Teams.

OST after (this branch's QML through OST_QML_DIR on the same harness binary, 05:23 UTC): dialog x 392, y 234 (Teams 392, 234). An other-device banner was up (a test2 / test3 call elsewhere), so the stage was 134..686 (centre 410): avatar y 333 = centre - 77, text y 512 = avatar bottom + 25, Teams' rule; without the banner that is 315 / 494 as Teams.

Screenshots: meetx scratch shots/s2-invite-a.png and s2-invite-b.png (Teams with and without the notice), s2-ost-invite.png (OST before), s3-ost-0736.png (OST after).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Meet now landing matches Teams 26334: the Invite people to join you dialog sits 25 px below centre, and alone on the stage the avatar is centred with the status text 25 px below it.

Changes:
- InviteDialog.qml: x/y instead of anchors.centerIn; y = (overlay height - height) / 2 + 25 (Teams' v0 ui-dialog has margin-top 50 in a centred full-window overlay).
- CallWindow.qml: the solo avatar + text Column becomes an Item filling the stage, the avatar centred and the text anchored 25 below it.
- docs/spec/call-and-meeting-window.md: the positions, and that Teams' No Microphone notice moves neither.

Tests: live in testpc2 WSL with the patched QML on a harness build (dialog 392,234 as Teams; avatar / text at stage centre - 77 / avatar + 25 as Teams); Teams read over CDP with and without its No Microphone notice.
<!-- SECTION:FINAL_SUMMARY:END -->
