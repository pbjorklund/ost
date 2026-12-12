---
id: TASK-0652
title: >-
  Group chat audio drop-in as Teams: live roster popover and Ring others to join
  (Ring, Ring all)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T12:17:00Z'
updated_date: '2026-12-11T17:06:00Z'
labels:
  - calling
  - chat
dependencies: []
references:
  - desktop/qml/PeoplePane.qml
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Moved from TASK-0623 AC7. In Teams desktop 26304 "Ring" and "Ring all" are not in the call/meeting People pane (whose chat members get "Request to join", calling-roster Nudge / calling_roster_button_request_to_join) but in a group chat's audio drop-in (huddle), ECS enableGroupChatAudioDropin on in prod.

Teams' behaviour (bundle 944031, module 532811, read 2026-12-09):
- The chat header's live roster button (audio-drop-in-live-roster-button, tooltip messaging:audio_dropin_view_participants_button_title) opens a popover: the participants list (title messaging:audio_dropin_participants_list_title) and, when you're in the call, "Ring others to join" (audio-dropin-add-participants-roster-button).
- That opens the "Ring others to join" dialog (audio-dropin-add-participants-dialog-renderer): a Close button, "Call people who haven't joined yet." (_dialog_content), a subtitle (_dialog_subtitle, "Others in the chat"), a checkbox list of the chat's members not in the call (ChatAudioDropinChatMembersQuery chatMembers(convId), excluding you and those in the call; each with avatar and presence), then secondary "Ring all" (rings every member listed) and primary "Ring" (rings the checked ones). Each ring is the addParticipant mutation (kt.G {teamsCallId, userId}).
- Strings (messaging namespace, main-locale en-us): "Ring others to join", "Call people who haven't joined yet.", "Ring", "Ring all", "Others in the chat", "In this call", "ring others to join dialog members not in the call list" (the list's aria label).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A group chat's audio drop-in shows Teams' live roster popover with "Ring others to join" while you're in the call
- [x] #2 "Ring others to join" opens Teams' dialog listing the chat's members not in the call with checkboxes; Ring rings the checked members and Ring all rings every member listed
- [x] #3 Checked side by side with Teams desktop in a test group chat; unit tests for who is listed
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 chunk 805363 (read 2026-12-11): the header roster 349182 `hI` (people only, up to 3 avatars else 1 and "+N" text), the popover 242900 `J` and the dialog `W` (chatMembers minus you and those in the call; Ring = ticked, Ring all = everyone listed; each the addParticipant mutation).
OST: AudioDropInRoster.qml (popover), RingOthersDialog.qml (dialog), audio_dropin.mjs (who is listed, when Ring is offered, the avatar count; desktop/tests/audio_dropin.test.mjs). Ring goes through callBackend.inviteToCall (Teams' add participant).
Measured on Teams desktop 2026-12-11 (testpc1, ost-test1, Meet now in OST perf chat 18): popover 186 wide, 132 tall; dialog 600 x 254; numbers in docs/spec/chat-list-and-header.md §7.9b.
Live in OST (testpc1 WSL, test3, the PR's build): the pill with OST Test 1 before joining and the popover with only "In this call"; after joining, both people plus Ring others to join; the dialog listing only OST Test 2. Ringing OST Test 2 from OST reached Teams desktop on testpc2 ("OST Test 3 wants you to join a meeting"), and declining showed in OST's invites as declined. Teams' own popover with both in the call matched (Teams lists OST Test 3 then OST Test 1; OST lists the roster order).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A group chat's audio drop-in now works like Teams. The live roster button opens Teams' popover: "In this call", then the people in the call. While you're in the call, it adds "Ring others to join", which opens Teams' dialog listing the chat's members not in the call with checkboxes. Ring rings the ticked members and Ring all rings everyone listed.

The header shows up to 3 avatars, else 1 avatar and "+N" text.

Unit tests cover who is listed. Checked side by side with Teams desktop, including a real ring arriving on Teams desktop.
<!-- SECTION:FINAL_SUMMARY:END -->
