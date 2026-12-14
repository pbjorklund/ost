---
id: TASK-0630
title: >-
  Calls app as Teams: group calls from the dial box, voicemail playback, speed
  dial in the account, full history
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-14T00:47:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Calls app (docs/parity/calls.md §1-2, §5, §9-11; docs/spec/calls-history.md): the dial picker can take several people or numbers to start a group call (verify on Teams 26304); the History Voicemail filter lists voicemails, and a voicemail's details pane has the transcript, playback (play/pause, scrub, speed) and Call back; speed dial is kept in the account (verify where); history keeps 3,000 records or 6 months.
Gap items: docs/parity/gaps-calls-meetings.md §19 (4 items: group call from the dial box, voicemail, speed dial storage, history limits).
Built so far: dial pane picks one person (desktop/qml/CallsDialPane.qml:52; TASK-0354), Voicemail filter that always shows nothing (desktop/qml/CallsView.qml:77, 89; TASK-0355), greeting recording (TASK-0152), speed dial in a local setting (CallsView.qml:113), history read 1000 log messages (desktop/src/backend.rs:5247, src/api/chat.rs:3784).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Picking several people (or numbers) in the dial box starts a group call when Teams does, checked side by side
- [x] #2 Voicemails show in History (All and Voicemail filter) with Teams' row text; the details pane plays the voicemail (play/pause, scrub, speed) and shows its transcript as Teams
- [x] #3 Speed dial is read and saved where Teams keeps it, so Teams desktop and OST show the same list
- [x] #4 Calls history shows as many records as Teams (3,000 / 6 months)
- [ ] #5 Tests cover the voicemail parsing and the speed dial service; live comparison with Teams desktop on testpc
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: Recap / View summary (the line picker, CallsView.qml:261-273, moved to TASK-0631 AC #2 with the line tabs)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Call history service with voicemails and ECS item limits
2. Voicemail card (play/pause, position, speed, transcript) as Teams
3. Speed dial on the contacts' Favorites tag
4. Dial box chips and a group call as Teams sends it (captured on the wire)
5. AC6: row menu Recap / View summary and the line picker after reading Teams
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Dial box (Teams on the web, ost-test3, 2026-12-09): OST Test 1 + OST Test 2 as chips; Call sent one POST epconv groupCall on the existing chat of exactly those three, participants.to both. OST: CallsDialPane chips, callBackend.callPeople -> picked_conversation -> GroupCallKind::Ring.
- Voicemail: History loads 100 (ECS callHistoryItemLimits.personal for ost-test3), Voicemail filter lists the 2 in range, Details plays the 45 s mp3; card geometry matches Teams on the web.

- AC6 (Teams 26304 287061 history row, read 2026-12-09): "View summary" (data-is-pa-summary-button, small subtle) shows on a hovered row when the call was handled by the Personal Attendant (ECS enablePersonalAttendant and the row's attendant data) or, with Copilot (isCopilotEnabled / isCopilotRecapModeEnabled), when it has a transcript. Details' recap area (187223) has View recap / Recording / Transcript buttons only for calls with recordings. The line picker is the row's split Call button (si): only with a delegator you may call for (makeCalls), on-behalf-of users, or more than one multi-line number. None of these exist for the test accounts (no Copilot licence, no PA, no delegations, no phone numbers: TASK-0354), so Teams shows neither for them and neither does OST; building them needs those features in the tenant.

- AC #6 narrowed (coordinator, 2026-12-12): the Calls app's line picker goes to TASK-0631 AC #2 (multi-line, with its line tabs); this task keeps Recap / View summary.

- AC6 live (2026-12-12 09:21–09:33 UTC, Teams desktop 26300 on testpc1 as ost-test1, which now has Copilot: isCopilotEnabled true): OST ost-test3 called ost-test1; Teams recorded 57 s (More → Record → language dialog → Confirm; recording and transcript; no camera, avatars only), then everything was deleted ("Delete recap content" in the recap window: recording, transcript, AI summary; drive item 404, nothing in Recordings or either recycle bin).
- History row: a 16 px icon cell before the time. Teams 26304 287061 rule: Copilot icon (Copilot users, the call has a transcript), recap icon (no Copilot, recap mode, transcript), recording icon (a recording whose contentTypes is empty, Recording or Recording+Transcript), transcript icon (transcript), voicemail icon (red if missed). Seen: copilot_indicator + transcript_indicator, #242424, 8 px apart.
- Details (row click; history-item-summary, 359 px): Details h4 + close; avatar 70, name bold; chat/org/video/audio 32 px buttons; quick message; divider; then the recap area. Here enableNewCallsRecap2 is off, so the older container (fn): Copilot users get a "Copilot" button (call-summary-copilot-button, subtle, 42 px, 1 px #f0f0f0 border, radius 4; toggles the Copilot pane for the call); without Copilot, "Recap" (call-summary-copilot-recap-button) only in Copilot recap mode with enableNewCallsRecap off. Below (ECS Host enableRecordingAndTranscribingInCallsAppV2; isNewCallsRecapAvailable): each recording's chat card (control-message-renderer, 325 px): "Call with OST Test 3" 16/600, "Saturday, December 12, 2026 1:22 AM - 1:23 AM" 12 #616161, View recap (primary, 108x32) + Share (32), "1 file" chip, thumbnail 265x147 radius 6 with a "57s" badge (12 px white on 40% black), "Expires in 120 days" 10 px. After deletion the card stays with a video-icon placeholder and no badge or expiry. Then the call timeline card (date bold 12, Incoming / Answered by you / time, Call ended / time, Total call time).
- View recap opens Teams' recap window (meetingrecap deep link with driveId): title, date picker, player, Speakers/Topics/Chapters, AI summary / Custom summary / Mentions / Transcript; More options → Go to chat, Delete recap content.
- The recording message (Video.2/CallRecording.1 URIObject) carries the call id (Identifiers callId), RecordingContent contentTypes Recording+Transcript, duration 0:00:57.6, the onedriveForBusinessVideo item (driveId, driveItemId) and AMS views. That is what recap_for_call matches. historyItem.recordings held [{contentTypes Recording+Transcript, linkedMessage {conversationId: the 1:1 chat, linkedMessageId}}].

- Built so far (AC6 part 1, Details recap area):
  - Data: recap_of_call reads the chat's raw messages for the cards carrying the call's id (a 1:1 call's chat has no end of the call, so the recording's Title and span name the card); load_call_recap(thread, peer, call) finds a 1:1 call's chat from its person, caches the thumbnail, and returns {key, recap, copilot}.
  - UI: Details shows a Copilot user's Copilot button and the recording's card (RecapCard's new narrow layout, Teams' measured 306 x 320) between the voicemail and the timeline. View recap, the recording and Share open what a chat's card opens.
  - Tests: recap_of_call on today's recording message (ids replaced) and on a meeting's end. qmllint: nothing above the baseline.
- Unverified, not live-checked: OST's rendering next to Teams' Details; the card after the recording is deleted (the message may not tell; Teams shows a placeholder with no pill or expiry); Details doesn't scroll, so a tall card plus timeline can clip in a short window.
- Differences: Teams' Copilot button shows on every call for Copilot users and opens the call's Copilot; OST opens the recap, so it shows only with one. Teams' Recap button (no Copilot, recap mode, enableNewCallsRecap off) isn't shown: OST has no recap-mode signal. Teams gates the card on ECS Host enableRecordingAndTranscribingInCallsAppV2; OST doesn't read it. Share isn't offered from the popped-out Calls window.
- Remaining for AC6: the History row icons (Copilot / recap / recording / transcript; they need the call log's transcript and recordings fields, not yet seen raw) and the hovered row's "View summary".

- Copilot area reworked to Teams' rule (coordinator, 2026-12-12). It comes from Teams' code plus a table test; the live side-by-side is to follow.
  - Source: Teams 26304 187223 `fn` and its context: isCopilotEnabled is the AI licence for CallSummary; isCopilotRecapModeEnabled is isTPManagement && calling.enableCopilotRecapInCallSummary; enableNewCallsRecap2 with either shows the newer container (`un`, not built here).
  - Copilot user: "Copilot". It opens Microsoft 365 Copilot (bizChat) when enableBizChatCopilotForCallingDetails is on and enableBizChatM365CopilotForCallDetails off, else the Copilot pane. The second flag adds a "Microsoft 365 Copilot" button.
  - Recap mode without Copilot: "Recap" while enableNewCallsRecap is off. Otherwise nothing.
  - The rule is computed in Rust (call_summary_copilot, table test) and shown on every call's Details.
- What opens:
  - Copilot (pane or bizChat) opens the call's Copilot in Details' place, as Teams' `rn` does: a Back header over OST's Copilot pane (Microsoft 365 Copilot), with request {kind "meeting", chat: the call's chat, recap: the call's ref, transcript, live false}.
  - Like Teams (`_K` needs callId, organizer, thread and vroom), it opens only with a recording and a transcript.
  - Recap opens the recap window.
- Differences, unverified:
  - Teams' `rn` body is its meeting collab panel (triggeringControl CallSummary); OST hosts its Copilot pane with the meeting-chat entry id.
  - Teams' bizChat path opens Microsoft 365 Copilot via Compose (CallsApp entry point, meetingCallsApp CMM id); OST opens the same in-Details pane.
  - The organizer is OST's own fallback (Teams reads the transcript message's storage id).
  - The "Microsoft 365 Copilot" and "Recap" labels are guesses: Teams' strings are hashed and not mapped.
  - Recap mode's pane shows Teams' intelligent recap; OST opens its recap window.
- ost-test1's entitlement: OST reads the licence's isCopilot (the same as its other Copilot entry points; TASK-0188 notes ost-test1 licensed since 2026-11-15), so it should match Teams' isCopilotEnabled true seen today. Not checked live.
- Codex on #487 (all fixed):
  - Older chat pages are searched (10 x 200).
  - Details scroll.
  - Each Calls view keeps its own answer.
  - No Share in the popped-out window.
  - Narrow card is explicit (chat rows unchanged).

- Newer recap vs older section (live on Teams 26334, testpc2 as ost-test2, no Copilot, 2026-12-13; Teams 26304 187223 `vt`/`it`/`tt`):
  - isNewCallsRecapAvailable = (Copilot or isTPManagement) && calling.enableNewCallsRecap.
  - With it, Details show each recording's chat card (`tt` → the recap card).
  - Without it, a box titled "Recording and transcript" (14/700) with the older tiles: the recording tile (preview 128x72 on #242424 with the duration, "Recording" over who recorded it), the expiration notice, and the transcript tile.
  - Built: new_calls_recap_available (tested); load_call_recap returns newRecap; the recording's initiator is parsed for the subtitle.
  - Not built: the tiles' ··· menus (Open in Stream, Get link, Learn more; transcript options) and the transcript tile's status line ("Upload failed" etc.), whose rule I couldn't pin. Teams' separate `q` transcript entry (from the call log's transcript) isn't built either; live it rendered nothing, the transcript tile coming from the recording's.

Built so far: #487 (History Details recap area as Teams): the call's recap read by its call id (recording and transcript cards, paging back through the chat); Teams' rule for the Copilot/Recap button (call_summary_copilot: Copilot → Microsoft 365 Copilot or the Copilot pane in place of Details, through the Calls-app entry; Recap in recap mode); the new-recap gate (Copilot or Teams Premium management plus enableNewCallsRecap: the chat card in the narrow RecapCard layout) and, without it, the older "Recording and transcript" section (recording tile with badge and recorder, expiry notice, Transcript tile); Details scroll. Live side by side 2026-12-13/14 against Teams 26304 (ost-test1, Copilot) and 26334 (ost-test2, no Copilot): matches, screenshots in the PR.
Still open (follow-ups to #487):
  1. The older section's Transcript tile: Teams' status line ("Upload failed" etc.) and its grey style, and the recording/transcript tiles' "…" menus (Open in Stream, Get link, Learn more; transcript options).
  2. A live Copilot run with the call's recording loaded for ost-test1 (the 2026-12-14 run had test1's chat service throttled, so OST showed the no-recording prompts; Teams showed "Recap the call…").
  3. Re-check after Teams Premium shows for the test accounts (trial since 2026-12-13): test2 should then get the card and, in recap mode, the Recap button.
(AC #6's History row icons and the hovered row's "View summary" remain as noted above.)
<!-- SECTION:NOTES:END -->
