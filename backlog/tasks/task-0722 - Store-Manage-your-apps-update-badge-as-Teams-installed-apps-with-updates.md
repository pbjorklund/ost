---
id: TASK-0722
title: 'Store: Manage your apps update badge as Teams (installed apps with updates)'
status: To Do
assignee: []
created_date: '2026-12-12T01:52:00Z'
labels:
  - parity
  - desktop
  - store
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Split from TASK-0686. Teams 26304's Store header gear (store-v2-manage-apps-update-badge) shows a danger badge with the number of installed apps that have an update (installedAppsForUser.updateCount, sortType MRU). Its tooltip and name are "{{numberOfUpdates}} app updates available" (extensibility kbftverka), or "App update available" (k5058esn4) for one. The badge hides once Manage your apps is opened (appsBadgeRead). On testpc1 ost-test1 has one. OST's api::manage_apps builds the list from entitlements and knows no updates (it should also sort apps with an update first).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Manage your apps knows which installed apps have an update, as Teams' installedAppsForUser (isUpdateAvailable, updateCount), from Teams' source
- [ ] #2 The Store's gear shows Teams' danger badge, tooltip and name while there are updates and you haven't opened Manage your apps since
- [ ] #3 Checked side by side with Teams desktop
<!-- AC:END -->
