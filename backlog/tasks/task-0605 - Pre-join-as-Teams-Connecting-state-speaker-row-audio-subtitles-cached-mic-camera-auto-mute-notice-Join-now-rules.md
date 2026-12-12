---
id: TASK-0605
title: >-
  Pre-join as Teams: Connecting state, speaker row, audio subtitles, cached
  mic/camera, auto-mute notice, Join now rules
status: Done
assignee:
  - '@claude-people-pane'
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-10T14:46:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §2, L363-L440, table at L766-L772, L863-L866, L896): after Join now the pre-join stays up in the Connecting state (title "Connecting" with animated dots, everything disabled, focus on Cancel; Cancel calls tryStopCall / abandonCallingIntent) until the call connects or the lobby holds it. Computer audio's speaker row has a speaker on/off switch ("Turn speaker off/on ({{shortcut}})") and a volume slider (enablePrejoinComputerAudioVolumeSlider) beside the speaker flyout. Audio options show the wide subtitles ("Use your default mic and speaker.", "Use the meeting room's audio system.", "We'll mute your device when you join.") when nothing is selected or on the suggested option, narrow forms below 720 px, and Don't use audio's body "Join muted to avoid causing audio disruption.". Mic and camera state are cached between pre-joins (L418). "There are already {{n}} people in the meeting. We have muted your mic." (threshold preJoinAutoMuteParticipantThreshold, likely 4). Join now is enabled only when the state allows, an audio option is chosen, you're online and the name is valid (L408).
Gap items: docs/parity/gaps-calls-meetings.md §14 (7 items: Connecting state, Computer audio content, audio subtitles, cached choices, auto-mute notice, Join now enabled).
Built so far: desktop/qml/PreJoin.qml (lobby state L110-L113, mic switch and device flyouts L905-L960, AudioFlyout.qml, Test mic and speaker, Phone/Room subtitles L1017/L1052, prejoinAudio cache L309/L326, canJoin L312); TASK-0049, TASK-0219, TASK-0356.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After Join now the pre-join stays open showing "Connecting" with animated dots, all controls disabled and focus on Cancel; Cancel abandons the join; it closes when the call connects, as Teams desktop does, checked side by side
- [x] #2 Mic and camera on/off are remembered between pre-joins as Teams remembers them
- [x] #3 Joining a meeting that already has Teams' threshold of people shows the auto-mute notice and joins muted
- [x] #4 Join now is disabled offline and while the state forbids it, matching Teams
- [x] #5 Unit tests for the state rules; live comparison with Teams desktop on testpc1/testpc2
- [x] #6 Computer audio's speaker row has Teams desktop's speaker on/off button (no volume slider on desktop: enablePrejoinComputerAudioVolumeSlider off), and joining with the speaker off joins with the speaker off
- [x] #7 Audio options show Teams' wide and narrow subtitles under Teams' rules, and Don't use audio shows Teams desktop's "Join with your microphone and speakers off to avoid audio disruptions." when selected
- [x] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "More video settings" in the pre-join camera flyout; the Don't use audio text (Teams desktop 26304's own wording)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Connecting state, speaker on/off (Ctrl+Shift+U), cached mic/camera (prejoinScreenMicState only when switched), auto-mute at 4 (shouldParticipantBeMuted), Join now rules incl. offline: PreJoin.qml, Main.qml, roster.rs (AUTO_MUTE_THRESHOLD, prejoin_people tests).
- Live on testpc1 (2026-12-09): Connecting captured; Cancel while Connecting checked at each stage (waiting for the preheat, promoting it, a fresh join) with no stray leg in Teams' People pane; speaker off: volume 0 in that call, restored after, next call at 100; auto-mute note in the wide and narrow layouts (threshold lowered to 1 for the check).
- AC2 corrected: Teams desktop 26304 shows no volume slider in the pre-join (enablePrejoinComputerAudioVolumeSlider off for desktop; the speaker glyph is its on/off button, measured on testpc2). Built as Teams: the speaker button and joining with it off.
- AC3/AC8 corrected: Teams desktop 26304 shows "Join with your microphone and speakers off to avoid audio disruptions." under Don't use audio (read live from its UI tree on testpc2, 2026-12-09); "Join muted to avoid causing audio disruption." is an older string Teams no longer shows. Subtitles as Teams (narrow popover: Use this device / Dial in or receive a call on my phone / Connect to a Teams room system / We'll mute your mic and speaker).
- AC8: "More video settings" closes the pre-join camera flyout (measured on testpc2: 360 wide, divider then the 125 x 33 button), opening Settings > Devices.

- Built so far: AC8 is built (More video settings measured on Teams desktop; the Don't use audio wording read live from Teams); OST's flyout not yet captured live.

AC #8 live (2026-12-10, testpc1 WSL, --prejoin-review=camflyout on a test meeting): OST's camera flyout shows 'Camera' / 'No camera is connected', a divider, then 'More video settings' (about 360 wide, as Teams desktop's measured on testpc2), and Don't use audio shows Teams desktop 26304's 'Join with your microphone and speakers off to avoid audio disruptions.' under the selected card. Side by side with the Teams desktop measurements and wording recorded above. (The run also caught a binding loop in the Don't use audio card's height when it's selected, now fixed.)
<!-- SECTION:NOTES:END -->
