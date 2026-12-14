---
id: TASK-0804
title: >-
  Calls: offer Teams relay (TURN) candidates as Teams does; calls from behind a
  port-translating NAT end at once (410/301006 MediaCreationFailure)
status: To Do
assignee: []
created_date: '2026-12-14T04:22:00Z'
labels:
  - calls
  - networking
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's real calls never offer a relay candidate. LocalAudio::prepare (src/calling/webrtc_audio.rs) builds the offer's candidates from one host address (sdp::get_local_ip) and one srflx from Google's public STUN (ice::DEFAULT_STUN_SERVER, stun.l.google.com:19302). src/calling/turn.rs has a TURN client for Teams' relays (acquire_relay_credentials from FlightProxy, gather_relay_candidate, TurnClient), but nothing outside its tests calls it. Teams uses Microsoft's relays (STUN and TURN; UDP plus TCP/TLS 443) so calls work behind NAT, double NAT and corporate UDP blocks.

Live evidence (meetx, 2026-12-14, integration harness build d39699139):
- winpc's WSL in NAT networking mode is now the NAT test box (keep it on NAT). Its host address is 172.19.x.x. One UDP socket's mapping is endpoint-independent but port-translating: local 37312 shows as 47.6.x.x:54816 to Google, Google #2 and Cloudflare STUN alike.
- There, OST as ost-test5 starting a Meet now: conversation join 200, call POST 200. The service then ends the call 0.33 s (pre-join preheat) and 0.6 s (join) after it is placed, with callEnd {code 410, subCode 301006, diagReason MediaCreationFailure, phrase "Media creation error", reason clientError}. 04:00:53 and 04:20:56 / 04:21:08 UTC.
- testpc2's WSL in mirrored mode: host 10.10.x.x, port-preserving (local 47758 shows as 47.6.x.x:47758), same audio setup (wsl_silent_mic). The same build and account connect.
- Ending that fast is too quick for ICE checks to time out. The service seems to reject the offer when the srflx port differs from the host port, or when it can't create media without a relay. OST doesn't log its offer at any level, so the first step is logging it (redacted).
- Teams web as ost-test5 calls fine from the same networks (test-infra agent).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 OST's offers and answers carry Teams relay candidates from Microsoft's relays (credentials from FlightProxy as Teams gets them), over UDP and TCP/TLS 443 as Teams uses them, and no longer use Google's STUN
- [ ] #2 When a relay pair wins, media flows through the TURN client
- [ ] #3 The offer SDP and every gathered candidate (host, srflx, relay) are logged at debug, with secrets redacted
- [ ] #4 Live: a call from winpc's NAT WSL connects (no 410/301006), and a normal call on testpc2's mirrored WSL is unchanged; checked with ost-test5 or another test account
- [ ] #5 Tests: a loopback TURN server covers relay allocation and relayed media
<!-- AC:END -->
