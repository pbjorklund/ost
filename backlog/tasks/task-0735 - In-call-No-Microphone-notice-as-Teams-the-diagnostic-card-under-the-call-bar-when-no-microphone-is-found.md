---
id: TASK-0735
title: >-
  In-call No Microphone notice as Teams: the diagnostic card under the call bar
  when no microphone is found
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T05:21:00Z'
updated_date: '2026-12-12T10:18:00Z'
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
- [x] #1 Joining a call or meeting with no microphone available shows OST's No Microphone notice where Teams shows it, with Teams' size, colours, text and fonts, in Light, Dark and High contrast
- [x] #2 The notice's Close button dismisses it as Teams' does, and the notice moves nothing else on the stage
- [x] #3 The notice appears and goes away under the same conditions as Teams' (joining without a microphone; check a microphone arriving or leaving mid-call)
- [x] #4 Side-by-side screenshots (Teams 26334 and OST, same window size) in the notes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26334's ufd_NoAvailableMicrophone card live (testpc2 has no microphone)
2. Add the card to CallWindow (shown while connected with computer audio and no microphone, below the other calling alerts, closed for the rest of the call)
3. Live-check in OST (patched QML on a harness build) in Light, Dark and High contrast
4. Read Teams' card in Dark and High contrast (teams_theme.sh) and match
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2, no microphone, Meet now 1184x692, CDP, 2026-12-12 05:13 UTC), Light:
- card ufd_NoAvailableMicrophone: 320 x 90 at x 432..752, y 103 (stage top 95 + 8; the bar ends at 92), in an absolute wrapper (left 50%, translateX -160, top 8, z-index 256); background #FAFAFA, 1 px #F0F0F0 border, radius 8, no box-shadow on the card or its two wrappers.
- "No Microphone" 12/400/20 #242424 at 13, 13 (padding 12 12 0 inside the 1 px border); Close: callingAlertDismissButton_NoAvailableMicrophone, title Close, a 16 x 16 button at 291, 15 with a 20 px dismiss glyph #616161 at 289, 13.
- Body "No microphone was found, plug one in or enjoy just listening in." 14/400/20 #616161 at 13, 41, 296 wide (two lines), 8 above the bottom.
- Closing it (script click) left the invite dialog at y 234: the card moves nothing. The Mic button is disabled meanwhile.

OST (this branch's QML through OST_QML_DIR on a harness build in testpc2 WSL, ost-test3, 1184x692, micDeviceCount forced to 0 over RC, 05:30-05:40 UTC):
- Light: card at 432, belowBar + 10.7, 320 x 90; #FAFAFA, #F0F0F0 border; title and body text and Close as Teams (shots/s4-nomic-light.png). Mic disabled.
- Dark (#1F1F1F, #3D3D3D border, NeutralBackground2 / NeutralStroke3) and High contrast (black, white border) render (s4-nomic-dark.png, s4-nomic-hc.png); Teams' dark and HC cards still to be read (AC #1).
- noMicClosed: closed, the card stays hidden with no microphone (NOMIC2 visible false); it resets when the call ends (state "" -> false).
- Mid-call device changes in Teams (AC #3) can't be checked on the test PCs (no microphone; adding one needs Randy). OST hides the card while a microphone is present and shows it again if it goes, unless closed.

Teams 26334 Dark and High contrast (testpc2, set with teams_theme.sh, verified on screenshots after restarts; read 05:49-05:53 UTC, after another session's 05:42-05:47 restarts, so not affected by them):
- Dark: card #242424 (not NeutralBackground2's #1F1F1F), 1 px #3D3D3D border; "No Microphone" #FFFFFF; text and Close #ADADAD (shots/s5-toast-dark.png).
- High contrast: card #000000, 1 px #FFFFFF border; title, text and Close #FFFFFF (shots/s5-toast-hc.png).
- Geometry the same in all three themes (320 x 90; title at 13, 13; text at 13, 41; Close glyph at 289, 13).
OST now uses #FAFAFA / #242424 / #000000 with NeutralStroke3 (#F0F0F0 / #3D3D3D / #FFFFFF); text theme.text and theme.textSecondary (#242424 / #FFFFFF / #FFFFFF and #616161 / #ADADAD / #FFFFFF), as Teams. OST shots: s4-nomic-light.png, s4-nomic-dark.png (before the #242424 fix: #1F1F1F), s4-nomic-hc.png.
- AC #3 stays open: mid-call microphone changes can't be produced on the test PCs.

- Shadow (re-read 06:21 UTC, 26334 at 1008x712): Teams draws the card's shadow as a filter on the card, drop-shadow(0 0.6 1.8 rgba(0,0,0,.11)) drop-shadow(0 3.2 7.2 rgba(0,0,0,.13)), i.e. Fluent shadow 4. The box-shadow I read at first was none. OST's card (now NoMicAlert.qml, as BreakoutInviteAlert) draws the same two RectangularShadows. With the chat pane open, the card centres over the stage beside it (x 164 in a 648 wide stage), as OST places its alerts.

- Live on a real build (07:49 UTC): integration harness build de1284cf (main + #460 #463 #470 #471 #472) in testpc2 WSL, ost-test3, 1184x692, no banner, micDeviceCount forced to 0. NoMicAlert shows at 432, 102.7, 320 x 90 with its shadow (Teams 432, 103). OST_QML_DIR can't load a new type on an older binary, hence the build (shots/s9-nomic.png).

- Teams' rule for AC #3, from its code (26334 bundle 85707, the calling alert service's onQualityChanged and getQualityAlert): the alert comes from the calling stack's ZeroCaptureDevicesEnumerated quality event. Level Bad (no capture device enumerated: at join, or when the last microphone goes mid-call) creates NoAvailableMicrophone (dismissable, Error). Level Good (a device appears) dismisses an existing one (dismissLocal). shouldCreateAlert keeps no record of an earlier Close, so the next Bad shows it again. OST now matches: Close hides it until a microphone arrives (micDeviceCount > 0 clears noMicClosed).
- The live mid-call check (a private PipeWire instance on linuxlt with a virtual mic added and removed during an OST call) is scheduled for the 10:10-10:40 UTC slot.

- AC #3 checked live on linuxlt (2026-12-12 10:15-10:17 UTC, its 10:10-10:40 slot). Setup:
  - A private PipeWire (/tmp/meetx-pw, own conf: no ALSA, Bluetooth, D-Bus or session manager; a dummy driver, a null sink and module-access for its own socket).
  - OST (integration harness build plus this branch's QML, profile meetx3 signed in as ost-test3) on that PipeWire only, with PulseAudio blocked.
  - OST saw no inputs and only the private sink as output. Meet now, connected, 1184x692.
  - The virtual mic was an Audio/Source null-audio-sink added (pw-cli create-node) and removed (pw-cli destroy) mid-call.

  | UTC | Step | micDeviceCount | Card |
  |---|---|---|---|
  | 10:15:45 | no microphone | 0 | shown, 432, 102.7, 320 x 90 |
  | 10:16:36 | microphone arrives | 1 | hidden |
  | 10:16:47 | microphone leaves | 0 | shown |
  | 10:16:53 | Close | 0 | hidden (closed) |
  | 10:17:02 | microphone arrives | 1 | hidden, the closed flag cleared |
  | 10:17:11 | microphone leaves again | 0 | shown again |

  That is Teams' ZeroCaptureDevicesEnumerated rule: Bad shows it, Good dismisses it, and nothing remembers a Close. Screenshots: meetx scratch shots/lt-A-mic.png, lt-B-nomic.png, lt-E-reshown.png.
  - Afterwards OST and the private PipeWire were stopped by pid and /tmp/meetx-pw removed. The main PipeWire session had 7 nodes before and after.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now shows Teams' in-call "No Microphone" notice (ufd_NoAvailableMicrophone) whenever it's connected with computer audio and no microphone, and follows Teams' rule as microphones come and go.

Changes:
- NoMicAlert.qml: Teams 26334's card, 320 x 90, centred 8 px under the stage's top.
  - Colours: #FAFAFA (Dark #242424, HC black), a 1 px NeutralStroke3 edge and shadow 4.
  - Text: "No Microphone" 12/20, the text 14/20 NeutralForeground3.
  - Close is keyboard-accessible.
- CallWindow.qml: shows it while connected with computer audio and no microphone.
  - It gives way to every other calling alert in that slot (Teams shows one at a time).
  - It follows Teams' ZeroCaptureDevicesEnumerated rule: a microphone arriving takes it down, and Close holds only until the microphones change.
- docs/spec/call-and-meeting-window.md: the notice and the rule.

Tests:
- Teams read live in Light, Dark and HC on testpc2, and its rule read from its code.
- OST checked in all three themes and on a real integration build.
- The microphone arriving and leaving mid-call was checked live on linuxlt, through a private PipeWire with a virtual mic.
- qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
