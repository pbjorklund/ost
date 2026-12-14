---
id: TASK-0628
title: >-
  Call end as Teams: close at once on leave, Rejoin after reconnect failure,
  answered elsewhere, short-call prompt, network reconnect
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-13T16:29:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §12 L934-L945): a normal leave closes the call window at once. Abnormal ends show the retry screen: reconnect failed ("Rejoin" / "Rejoin meeting" / "Call back" / "Try again"), removed, not admitted, breakout closed; "Call was answered elsewhere". Before reconnect failed Teams tries to reconnect after a network loss (call controller replacement / reconnect). Short calls may prompt "We noticed your call was pretty short…".
Gap items: docs/parity/gaps-calls-meetings.md §16 (4 items).
Built so far: RetryScreen.qml (denied, not admitted, removed, breakout refused; TASK-0106), call quality survey (CallQualitySurvey.qml; TASK-0104, TASK-0360); a 2 s "Call ended" before closing (Main.qml:1633); no reconnect code.

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Leaving a call or meeting normally closes the call window at once, as Teams desktop does, checked side by side
- [x] #2 After a network loss OST tries to reconnect the call as Teams does, and on failure shows the Rejoin / Call back screen
- [x] #3 A call answered on another device shows "Call was answered elsewhere"
- [x] #4 The short-call prompt shows under Teams' rule and routes like the quality survey
- [x] #5 Unit tests for end-reason mapping; live check with a dropped network on linuxlt
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Close the window at once on a normal leave
2. Reconnect watch on the media path (ICE consent, RTP/RTCP), Teams' 90 s limit, Call dropped / Rejoin
3. Answered elsewhere (queue toast), short-call prompt
4. Live checks; network drop on linuxlt
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Live (testpc1 WSL, 2026-12-09): a call that went to the voicemail service showed a false "Hold on" after 11 s (that media server stops answering ICE consent); fixed by counting the peer's authenticated RTP/RTCP, per call. After the fix: 14 s on voicemail and 70 s on a live call to Teams on the web with no reconnect.
- The network-drop check (AC5) waits for linuxlt (quiet window until 13:15 UTC).

- AC5 live drop (linuxlt, 2026-12-10 01:00 UTC): OST (ost-test3) in a call with Teams on the web (ost-test2), OST's UDP cut by an iptables OUTPUT rule on its own cgroup: "Hold on" 10 s later, kept through Teams' ICE restarts (its re-offers fail while cut), and at Teams' 90 s limit "gave up; the call dropped" (Call dropped / Call back). Earlier runs on 2026-12-09 found two flaws, now fixed: the peer's own checks and media counted as a working path (now only answers to our consent checks once the peer answers them; RTP/RTCP only for a peer that never does, as the voicemail service), and each ICE restart's new media session started without a stamp (now it continues the call's; a call's end forgets it). A 20 s cut recovered ("media path back") through Teams' ICE restart.

- AC1 live (2026-12-12 03:45 UTC, Teams desktop 26304 on testpc1 as ost-test1, OST ost-test3 on testpc2 WSL; account, Teams and build locks held): Teams desktop called OST, OST answered. OST hung up: within 1 s OST's window was hidden and its call state idle, and Teams desktop's call window had closed too. Teams desktop's Leave (UIA): OST's window closed at once, no retry screen, and Teams' own window was gone within 1.5 s. (OST in WSL and Teams desktop on the same PC get no media through, DTLS 0 datagrams, so the call crosses PCs.)
- AC3 built: Teams 26304's call end screen for a call taken elsewhere (calling-app CallAcceptedElsewhere end state, components-calling-call-accepted-elsewhere-screen; ECS enableCallAcceptedElsewhereCallEndScreen, on by default; not for meetings): the end names who took it (acceptedElsewhereBy) or is 487 / 10003. OST shows it in the call window: the filled call-missed glyph (24) and 'Call was answered by <name>' (else 'Call was answered elsewhere') as a bold 24/32 heading, then Dismiss. A ringing call that's answered elsewhere only loses its toast, as in Teams desktop, where the 'answered by' toast is for call queues only (ECS enableCQUpdatableToast on desktop, disableCQOnly off; OST's queue toast already says it). call_toast::answered_elsewhere_end is unit tested.
- AC3 live, not yet: OST as OST Test 2 answered first and the call ran normally. Teams desktop 26334 on testpc2 showed no incoming toast to UIA, so the near-simultaneous accept that ends one side with 487 / 10003 couldn't be timed. Retry with a Teams web endpoint as the second device.

Built so far: ACs #1, #2, #4 and #5 are done: the window closes at once on a normal leave (live against Teams desktop), the reconnect watch with Teams' 90 s limit and the Call dropped / Rejoin screens, the short-call prompt, and the end-reason tests. For AC #3, the call-queue toast's 'answered by' line and the call end screen for a call taken elsewhere ('Call was answered by <name>' / 'Call was answered elsewhere') are built and unit tested. Open: AC #3's live check (a near-simultaneous accept on two endpoints of one account, next via CDP into Teams desktop's WebView2).

- Race live (2026-12-12 09:10–09:15 UTC, reserved slot): Teams desktop 26334 (testpc2, ost-test2) vs OST ost-test2 (testpc2 WSL), rung by Teams testpc1 (ost-test1). At 1.9 s OST won: Teams showed its own "Call was answered by OST Test 2" (filled call-missed glyph, bold title, Dismiss), as #450 draws it. At 0.8 / 1.5 s Teams won: OST's answer got a 412 and the end (3 ms before) carried acceptedElsewhereBy, but OST showed nothing and put "Call acceptance failed: HTTP 412" in the status bar. The screen was gated on slot.active, which is set only once the answer returns.
- Fix: the slot marks the call whose answer is out (answering). Its end, if it says answered elsewhere, shows the screen and ends the window; the answer's failure is then that loss, not an error (a 412 waits up to 3 s for that end, which can come after it). A waiting call accepted over a call keeps its restore path. Unit tests: an_end_while_our_answer_is_out_is_that_calls, an_answer_refused_as_taken_is_told_by_its_412. Live re-run pending.

- AC3 live re-run (2026-12-13 16:08–16:13 UTC; build main + #450 at fdaa972db + #464 + #487, QML_DISABLE_DISK_CACHE=1): Teams desktop 26334 on testpc2 (ost-test2, CDP) vs OST ost-test2 on testpc2 WSL, both rung by Teams desktop 26304 on testpc1 (ost-test1).
  - Teams won while OST's answer was out (1.15 s: Teams clicked 40 ms before OST's accept went out): OST logged "our answer lost to another device's", showed "Call was answered by OST Test 2" (filled call-missed glyph, bold title, Dismiss: window visible, retryReason acceptedElsewhere, answeredBy "OST Test 2"), and took the 412 that followed as the loss ("answer refused, the call taken elsewhere"), no status error. Same look as Teams' own screen (12-12 1.9 s run).
  - OST won (1.5 s): Teams 26334 showed its end screen, this time "Call was answered elsewhere" (no name).
  - OST's accept after the end (0.8 s): the call only rang here, so no screen, as Teams.
- AC1 re-check with the cache off (same runs): the caller left a connected call and OST's window closed at once with no retry screen (window hidden, no reason).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Call end as Teams desktop.

- AC1: leaving a call or meeting closes the call window at once (checked side by side with Teams desktop 26304; re-checked with the QML cache off).
- AC3: Teams' "Call was answered by <name>" / "Call was answered elsewhere" end screen (calling-app CallAcceptedElsewhere, ECS enableCallAcceptedElsewhereCallEndScreen, not for meetings) for a call this device answered, including an accept that lost the race while its answer was out (CallSlot.answering; the answer's 412, told by its status from either acceptance via signaling::Refused, is that loss, not an error). A call that only rang loses its toast. Checked live both ways against Teams desktop 26334.
- New icon call-missed-24-filled (Fluent 1.1.347).

Tests: call_toast an_end_answered_elsewhere_is_told_by_who_or_its_code; backend answering_tests; signaling/incoming net tests drive both acceptances to a 412.
<!-- SECTION:FINAL_SUMMARY:END -->
