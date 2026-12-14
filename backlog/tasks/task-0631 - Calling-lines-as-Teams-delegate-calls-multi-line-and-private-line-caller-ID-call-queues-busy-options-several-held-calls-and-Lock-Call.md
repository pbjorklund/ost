---
id: TASK-0631
title: >-
  Calling lines as Teams: delegate calls, multi-line and private line, caller
  ID, call queues, busy options, several held calls and Lock Call
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-12T05:30:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams Phone features (docs/parity/calls.md §3, §12-16, §24-25): Calls app line tabs (Personal plus delegator tabs with Ongoing/Join, number tabs for multi-line users), Call as myself / on behalf of a delegator, shared line appearance, caller ID choice, private line, Settings › Calls › Call queues (agent opt-in/out), busy options (busy-on-busy) when policy allows, emergency calling and location.
Gap items: docs/parity/gaps-calls-meetings.md §19 (1 item), §20 (2 items: call queues on the Calls page, busy options), §22 (2 items: PSTN caller ID/multi-line/private line, delegation/queues/emergency); §7 (2 items: multiple held calls; delegate consult transfer and Lock/Unlock).
Built so far: Personal tab only (desktop/qml/CallsView.qml:312), Manage delegates settings (desktop/qml/SettingsView.qml:4637), forwarding/unanswered/call groups (SettingsView.qml:4152), park (TASK-0186, TASK-0354), DND priority access (SettingsView.qml:2225), dial-out (TASK-0354, connected call pending KYC).

Also (docs/parity/calls.md §8, §14; spec §1.8 L330, §5 L565): up to 3 held calls on desktop with a held-call bar and Resume; Transfer during a delegate's consult (CallTransferDuringConsult); Lock Call / Unlock Call for shared line appearance. Built: call waiting holds one call while a second is answered (TASK-0502, desktop/src/call_waiting.rs).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A delegate sees delegator tabs and can place and answer calls on behalf of the delegator as Teams, checked with two test accounts
- [ ] #2 Multi-line / private line users see their line tabs and caller ID choice as Teams
- [ ] #3 Settings › Calls shows Call queues for a queue agent and opt-in/out saves where Teams saves it
- [ ] #4 Busy options show and save when the calling policy allows it
- [ ] #5 Emergency location shows and is sent with calls as Teams
- [x] #6 Up to three calls can be held at once, each in Teams' held-call bar with Resume
- [ ] #7 A delegate consult can be transferred (CallTransferDuringConsult), and Lock Call / Unlock Call work on a shared-line call, as Teams
- [ ] #8 Tests cover the policy and settings reads; live comparison with Teams desktop where licences allow
- [ ] #9 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the call queue (agent opt-in) setting and its notifications; the "Choose a call to merge" dialog: merging works only inside a consult (src/calling/ubar.rs:882), so a held call and an active one can't be merged; the More call options menu's delegate items and Audio call ‹mobile›/‹work› (Conversation.qml:2056)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams desktop with two calls (ost-test1 receiving over CDP): call waiting toast, held call window, Merge Calls and its dialog
2. Merge Calls for a held call and the active one (not only inside a consult), with Teams' "Choose a call to merge"
3. Up to three held calls
4. PSTN-only parts (delegate lines, multi-line, private line, caller ID, queues, busy options, emergency): blocked on ost-test1's number (TASK-0354)
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams desktop 26304, measured 2026-12-09 14:05 UTC: ost-test1's Teams desktop on testpc1 (WebView2 CDP, under teams-testpc1.lock) answered ost-test2 (Teams web), then ost-test3 (Teams web) called.
- Call waiting toast: the ordinary toast (364 x 240) with "OST Test 3 / is calling you" and only two buttons, Accept with audio and Decline call (159 x 32 each); no video accept.
- Accepting holds the first call. Each call has its own window: the held one reads "On hold 00:12", its bar has Resume (106 x 32, left of Leave) and no Hold, Mic/Camera/Share/Copilot/Dial pad/Consult/Transfer disabled; the active one's bar gains Merge Calls (59 x 48, between Transfer and More).
- Merge Calls opens "Choose a call to merge" (400 x 224, padding 24, radius 8, title 20/28 semibold): a selected row per held call (32 px group icon, "Call with" 14/20 over the person 12/16, brand fill), [Cancel] [Merge] 96 x 32. Merge turned the two into one group call window ("OST Test 2, OST Test 3"); the held window closed. Teams desktop's call requests come from its native stack, so the merge request itself wasn't visible over CDP.
- OST on testpc1 WSL to Teams desktop on the same PC: DTLS got 0 datagrams from the Windows side (WSL/Windows path), so OST wasn't a caller here.

- Live Merge Calls (testpc1, 2026-12-10, OST ost-test3 receiving; Teams on the web ost-test1 then ost-test2 calling; accounts' locks held): the waiting call accepted holds the first; OST publishes the held call (Merge Calls' "Choose a call to merge" row). Merge: Teams' mergeCalls wire (group chat of the three, the held person added with ReplaceParticipant); both Teams clients then showed "Currently in this call (3)". Found and fixed: (1) the held call's old conversation ends after the move with no tag, call id or sender ("only one participant was remaining", subCode 5010) and OST took it as the merged call's end; (2) the move took 15 s once, and the fixed 15 s leave of the held call cut the person off; now the held call is left after the call shown's moved re-offer (or a minute), and our own leave's end is the old leg's; (3) the other-device banner showed for the held call ("You're in a call with OST Test 1 on another device"). Fix (2) still needs its live check.
- Merge Calls' place: Teams' classic bar keeps it in More (callingOverflow, as OST draws it); the centered new controls put it on the bar after Transfer (the contextual group), as measured on Teams desktop.
- Under WSLg the notifications window kept showing an answered call's card while OST's banner list was empty and the window hidden (a WSLg artifact; not seen elsewhere).

- Merge Calls' leave of the held call now matches Teams' code (26304 CallMergeService.handleMergeCallInfo: mergeParticipants, then leaveCall of the call merged once it resolves; a failure shows the merge failed alert and keeps it): OST waits for the held person's conversation/addParticipantSuccess on the call shown and then leaves the held call; addParticipantFailure (or no answer in a minute) keeps it ("Couldn't merge calls"). This replaces the move/grace timers above; live 03:57 the timed leave caused addParticipantFailure 404/10202 "Replacement call was not found." while live 02:58 (success first) kept all three.

- Live (testpc1, 2026-12-10 05:52 UTC, the build with Teams' leave-after-add): Merge Calls with ost-test1 held and ost-test2 shown: the service's add of the held person took 35 s (conversation/addParticipantSuccess), the held call stayed until then and was left at once after; OST stayed in the merged call ("OST Test 2, OST Test 1"), and both Teams clients showed "Currently in this call (3)" with all three a minute and a half later.
- Still open here: up to three held calls with the held-call bar (AC #6) aren't built; the PSTN parts (delegate lines, multi-line, private line caller ID, call queues, busy options, emergency location, Lock Call) are blocked on ost-test1's phone number (TASK-0354, KYC pending).

- AC #6 live (testpc2, 2026-12-10, OST ost-test3; Teams on the web as ost-test1 and ost-test2, two profiles each; account locks held): four calls in, each later one accepted as a waiting call, so three were held at once. The held-call bar under the call bar listed all three, newest first, each "‹name› · On hold mm:ss" with Resume. Resume on the oldest put the call shown on hold (its Teams showed it held) and brought that one back, resumed (resumeCompletion); the bar again listed three. The call shown hung up: the newest held call came back on hold, the other two still held. Retest (08:30, two people): a call brought back keeps its own clock (03:34, not the other call's), and merging the held call (ost-test2) into the shown one (ost-test1) left the window's title until the add succeeded (addParticipantSuccess 4.5 s later), then "OST Test 1, OST Test 2" with both Teams clients at "Currently in this call (3)".
- Merge with two calls from the same person (ost-test1 on two Teams web profiles) failed: 404/10202 "Replacement call was not found." The held call kept its other side's merge leg mixed with the other call's, as answered calls' events are untagged and told apart by that person. TASK-0661 gives answered calls their own callback tag, as Teams' calling stack has per-call callbacks.

- Phone lines (2026-12-12, call bar agent; the line picker under AC #2 by agreement with the calls agent). Teams 26304 (linuxlt ~/teams-26304, read this session):
  - Tabs (precompiled shared worker, calls-app-multiline-tabs: dYe/hue/pue): Personal (id 2e5426a1-157b-4113-80e8-e81cfb4ead99) holds the Primary number (alternateId) and the Private one (privateLineId); every other number is a PHONELINE tab `multilineTabId:<number>` named with it; every delegator in delegationSettingsPolicy (= voiceAdminSettings.delegationSettings).userDelegators.delegators is an SLA tab (showAvatar). Data: the aggregated setting teamsUserPhoneNumbers {phoneNumbers: [{telephoneNumber, assignmentCategory Primary | Private | Alternate}]} (useraggregatesettings; getAggregatedSettingValue in module 527114).
  - Numbers to call from (calls-app-phone-numbers, mue): Primary first, then Alternate.
  - Call (module 287061, split-call-button): with alternate numbers or delegators, Call is a Fluent SplitButton; its menu (Xe) is the tab's line, Call as myself (": <primary>" with other numbers), the other numbers ("Call as myself: <number>"), a divider, the delegators ("Call as <name>"); the button's label (ft): Call as <name> on a delegator's tab, Call as myself: <number> with other numbers, Call as myself for a delegate, else Call. A pick calls onStartCall({callFromMri, alternateId}) into Teams' native calling stack.
  - The tabs' history is the call history service's, filtered by alternateId / delegatorId (CallHistoryFilterInput) on the server.
- Built so far (branch task-0631-lines): src/calling/phone_lines.rs (tabs and lines exactly as above, unit tests from Teams' data shapes); api::preferences::user_phone_numbers (the aggregated teamsUserPhoneNumbers, net test); the settings load puts phoneLines {tabs, lines} in mt (line tabs and the choice of number with ECS calling.enableMultilineCalling, delegator tabs with enableBossLineTabs); CallsView's header shows the line and delegator tabs after Personal and CallsDialPane's Call becomes the split button with Teams' choices. Nothing shows without the data, so no test account sees a change.
- Not producible: calling from another number or on a delegator's behalf (Teams hands alternateId / callFromMri to its native stack; the wire can't be learned without such an account), so OST lists those choices unavailable and Call from such a tab is off; a tab's own history (server-side filter) isn't read, the history stays yours. The test tenant has no phone numbers (KYC paused, TASK-0354) and no delegators with Teams Phone, so ACs #1-#5 and #7 can't be checked live.
- The Calls app's line picker (CallsView.qml:261-273), listed under TASK-0630 AC #6 before, belongs here under AC #2 (multi-line), with the line tabs (coordinator, 2026-12-12).
<!-- SECTION:NOTES:END -->
