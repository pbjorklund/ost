---
id: TASK-0779
title: >-
  Watermarked meeting: OST's audio-only experience and Share disabled reason,
  live with Teams Premium
status: To Do
assignee: []
created_date: '2026-12-13T19:05:00Z'
updated_date: '2026-12-14T01:19:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
TASK-0626 built the Share disabled reasons from Teams 26304's ShareButton rules, including the audio-only case for a meeting with a watermark or screen-capture protection that the client can't enforce, but only from Teams' source: no watermarked meeting could be made without Teams Premium. test1/test2/test3 now have Teams Premium (trial until 2027-01-12). Organize a meeting in Teams 26334 with Meeting options > Advanced protection > Apply a watermark (to shared content / to everyone's video), join it in OST and in Teams, and compare what OST shows (pre-join and in-meeting banners, audio-only stage, Share button state and tooltip) with what Teams shows a client that can't enforce the watermark (read Teams' rules for which clients get audio-only). Pre-join banners are TASK-0625's; this task covers the in-meeting side.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's behaviour for a watermarked meeting is recorded: what an enforcing client (Teams desktop) and a non-enforcing client see, from a live meeting
- [ ] #2 OST joins a watermarked meeting as Teams treats a client that can't enforce the watermark: stage, banners and the Share button's disabled tooltip, checked side by side
- [ ] #3 The test meeting is cancelled afterwards
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-14 01:12 UTC, Teams 26334 on testpc2 as ost-test2 (Teams Premium active), in its own Meet now: Controls > "View more options" (Meeting options).
  - Advanced protection: "Require unverified participants to verify their info before joining" (off) and "Restrict copying or forwarding of meeting content" (off).
  - Also listed: Enable Green room, Enable multilingual speech recognition, Show meeting info on join screen.
  - No watermark rows and no end-to-end encryption. The meeting policy isn't why: the tenant's Global policy already has AllowWatermarkForScreenSharing and AllowWatermarkForCameraVideo True, according to the test-infra agent. A test-only "OST-TEST watermark" policy granted to test2 on 2026-12-14 reads back identical to Global. Still to find: whether Teams offers watermarks for a Meet now at all (or only for scheduled meetings), and Teams' own gate in its meeting-options code, before the next try.

- Teams 26334's Meeting options form comes from the service. Its client chunks (calling-meeting-options-form, meeting-options-app, meeting-options-panel, on Microsoft's CDN) hold no watermark, green-room or verify-info keys or labels, only MeetingOptions GraphQL fragments. So the service decides per meeting which rows show. Next try: a meeting scheduled by test2 from its calendar (not a Meet now), opening its Meeting options, to see whether the watermark rows appear there.
<!-- SECTION:NOTES:END -->
