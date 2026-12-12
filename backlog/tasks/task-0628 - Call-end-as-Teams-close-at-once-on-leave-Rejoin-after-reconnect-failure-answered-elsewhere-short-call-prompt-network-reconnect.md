---
id: TASK-0628
title: >-
  Call end as Teams: close at once on leave, Rejoin after reconnect failure,
  answered elsewhere, short-call prompt, network reconnect
status: In Progress
assignee:
  - '@claude'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-10T01:07:00Z'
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
- [ ] #1 Leaving a call or meeting normally closes the call window at once, as Teams desktop does, checked side by side
- [x] #2 After a network loss OST tries to reconnect the call as Teams does, and on failure shows the Rejoin / Call back screen
- [ ] #3 A call answered on another device shows "Call was answered elsewhere"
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
<!-- SECTION:NOTES:END -->
