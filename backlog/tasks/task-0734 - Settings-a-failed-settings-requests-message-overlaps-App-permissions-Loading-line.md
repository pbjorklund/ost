---
id: TASK-0734
title: >-
  Settings: a failed settings request's message overlaps App permissions'
  Loading line
status: To Do
assignee: []
created_date: '2026-12-12T04:40:00Z'
labels:
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Live check 2026-12-12, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST built from the gold-polish fixes (OST_PROFILE=test1, same size) under WSLg; Teams measured over CDP and from its screenshots.
With the account's /users/ME/properties answering HTTP 429 (API calls quota exceeded), OST shows "Couldn't save your setting. Try again." under every page's cards, as it does after a failed save. On App permissions, while the apps load, it is drawn over "Loading...". (It is also shown for a failed read, not only a failed save.)
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The message never overlaps other text on any page
- [ ] #2 A failed read and a failed save are told apart as Teams does (read Teams' settings-app error handling first)
<!-- AC:END -->
