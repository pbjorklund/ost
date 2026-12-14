---
id: TASK-0797
title: >-
  Join a team with a code: a private team's preview and Join (a request to its
  owners), as Teams
status: To Do
assignee: []
created_date: '2026-12-14T01:28:00Z'
labels:
  - qml
  - parity
dependencies: []
references:
  - desktop/qml/JoinTeamPage.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (web, OST Test 6 with a private test team's code, 2026-12-13): Add team posts the code (POST {mt}/beta/teams/joinByCode?restrictJoinToPublicTeam=true) and, for a private team, gets its JoinTeamInfo with isTeamOwnerApprovalRequired true (displayName, accessType Private, description, siteInfo.groupId) and joins nothing. It then shows the team: its picture, name, member count, Private with the lock, description, and Join. Join sends POST {mt}/beta/teams/joinRequest/{groupId} and the button becomes "Request sent"; the owners approve or deny it under Pending requests. OST has no preview: since TASK-0792 it says the team is private and needs a team owner's approval, and sends nothing.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A private team's code shows the team (picture, name, members, privacy, description) with Join, as Teams (checked against Teams)
- [ ] #2 Join sends the request and the button reads Request sent; nothing is sent before Join
- [ ] #3 A test covers the preview, Join and a refused request
<!-- AC:END -->
