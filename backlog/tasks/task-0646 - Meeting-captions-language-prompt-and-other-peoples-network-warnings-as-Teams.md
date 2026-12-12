---
id: TASK-0646
title: Meeting captions language prompt and other people's network warnings as Teams
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T02:55:00Z'
updated_date: '2026-12-10T17:12:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/parity/meetings.md §captions, line 634; docs/spec/call-and-meeting-window.md network indicator):
- When the spoken language detected in captions differs from the meeting's spoken language, Teams prompts to change it ("Yes, change it" / Settings).
- The network strength indicator also shows when other participants have a poor network (on their tile; Teams draws no roster-row indicator, see AC #2), not only for you.

Gap items: docs/parity/gaps-calls-meetings.md Live captions, Network strength indicator (partial after the 2026-12-08 recheck).

Built so far: live captions with a manual Meeting spoken language (CaptionsSettingsMenu.qml:123); your own 3-bar network indicator (MeetingTile.qml:251, CallWindow.qml:457-486).

Priority from the gap list: P2. Created by the 2026-12-08 recheck of the parity audit.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A spoken-language mismatch in captions shows Teams' prompt, and Yes, change it updates the meeting's spoken language
- [x] #2 Other participants' poor network shows on their tile as Teams shows it (from the roster's network state); Teams draws no roster-row indicator (CallingParticipantNsi is used only in the tile name tag, 119108 St/zt)
- [x] #3 Checked in a test meeting against Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Spoken-language prompt: the speech service's LanguageMismatch data-channel event (transcript::language_mismatch). Teams' rules are followed: isLanguageMismatched via languageLocaleMappings; shown only to whoever started the transcript or the organizer, while the transcript or Copilot runs; only for a language you read (checkIsMismatchedLanguageUFDAllowed); never for English in a code-switching meeting; the locale offered comes from getDetectedLanguageWithLocale (transcript::mismatch_locale). Drawn as Teams desktop draws it (measured live): the titled calling-alert card, one alert at a time, waiting behind the recording notice.
Others' network: roster::network_of reads each endpoint's clientMediaUfd state (type 78) and keeps the level across names-only and participant-level updates. The tile shows Poor or Bad, and Good for 120 s afterwards, tracked per participant in CallWindow.remoteStrength. The remote popover opens only with renderLocalNSIFeedbackForm and holds just the heading and the accuracy prompt. OST publishes its own strength as Teams' reportToRemote does: content as an object, 10 s debounce, Good only after a worse level, and no first report in meetings of 100 or more, counted from the live roster.
AC #2 corrected: Teams draws no roster-row indicator; CallingParticipantNsi is used only in the tile name tag (119108 St/zt).
Live checks 2026-12-10: the alert on OST and on Teams desktop (Yes, change it set English (US)). Teams desktop drew 1 bar for OST under a cgroup-scoped UDP drop of 22–25%, then 3 bars after recovery, then none after about two minutes. Poor (2 bars) was not reachable: OST's send-side rating is Good or Bad only, and the test PCs' Teams has no mic, so OST received no audio to lose.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Teams' spoken-language mismatch alert and other participants' network bars, as Teams desktop shows them, with OST's own strength published so Teams users see OST's bars. Both were checked live against Teams desktop. Spec §1.8f and §8.2b.
<!-- SECTION:FINAL_SUMMARY:END -->
