---
id: TASK-0721
title: >-
  Video effects policy follow-ups as Teams: NoFilters hides the effects button,
  green screen and uploads gated
status: To Do
assignee: []
created_date: '2026-12-12T01:51:00Z'
labels:
  - parity
  - desktop
  - calls
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0641 (#410), from the meeting-extras agent's notes, verified against Teams 26304's code on testpc1 (2026-12-12):
- The pre-join and call bar Background effects button (w2 in ef8519e7b3156650) shows only with ECS Calling enableVideoBackground and either a policy other than NoFilters or organization images (tenantVideoBackgroundImages). The quick picker's backgrounds part follows the same rule (shouldShowBackgroundsPart).
- Green screen settings (useShouldShowGreenScreenSetting, 328a9de40da2ff63) need customVideoBackgroundsFilterByPolicy set to neither NoFilters nor BlurOnly.
- Add new (_getBackgroundsOperationItemsMetaDataBasedOnPolicy) also needs ECS Calling enableVideoBackgroundUserUpload. Animated backgrounds need AllFilters or BlurAndDefaultBackgrounds.
- The pre-join pane reads the same VideoEffectsState policy (check it live).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The Background effects buttons (pre-join, call bar, video flyout) and the quick pickers' backgrounds part follow Teams' NoFilters rule (shown with organization images)
- [ ] #2 Green screen settings show only when Teams shows them (policy neither NoFilters nor BlurOnly)
- [ ] #3 Add new needs ECS enableVideoBackgroundUserUpload as Teams; animated backgrounds follow the policy
- [ ] #4 Unit tests for the rules; checked against Teams desktop
<!-- AC:END -->
