---
id: TASK-0780
title: >-
  Branded meeting pre-join and lobby as Teams 26334 (meeting customization
  policy: logo, image, accent colour)
status: To Do
assignee: []
created_date: '2026-12-13T19:06:00Z'
labels:
  - calls
  - meetings
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With Teams Premium, a meeting organized by a user under a Teams meeting customization (branding) policy shows its meeting theme: the organization's logo, a brand image and an accent colour, on the pre-join screen and the lobby (waiting) screen. The coordinator is applying a custom policy, 'OST test branding' (neutral OST TEST logo and backgrounds), to test1/test2/test3 only; it can take hours to apply. OST's pre-join (desktop/qml/PreJoin.qml, TASK-0716 / TASK-0738 layout) draws no meeting theme. Once the policy shows in Teams desktop, read Teams 26334's pre-join and lobby for a branded meeting over CDP on testpc2 (organizer and invitee, Light / Dark / High contrast, 1184 and 1008 wide): where the logo, image and colour go, their sizes, the theme toggle if any, and where Teams gets them (teamsMeetingBrandingPolicy in effectivePolicies, the meetingThemes entry, AMS image URLs; src/api/meeting_branding.rs already reads the policy for TASK-0641's backgrounds). Match OST.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams 26334's branded pre-join and lobby are recorded live: logo, image, accent colour, their geometry, and the policy fields they come from
- [ ] #2 OST's pre-join and lobby show the meeting theme as Teams does for a branded meeting, checked side by side at 1184 and 1008 wide, in Light, Dark and High contrast
- [ ] #3 Meetings without a theme are unchanged (the TASK-0716 / TASK-0738 layouts)
<!-- AC:END -->
