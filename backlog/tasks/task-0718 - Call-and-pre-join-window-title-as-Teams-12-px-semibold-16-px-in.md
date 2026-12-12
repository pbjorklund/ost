---
id: TASK-0718
title: 'Call and pre-join window title as Teams: 12 px semibold, 16 px in'
status: To Do
assignee: []
created_date: '2026-12-12T01:07:00Z'
labels:
  - calls
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' meeting and pre-join windows draw their title (title-bar-title) 12 px semibold (600) at x 16; OST's are 12 px regular (400) at x 8. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The call and pre-join windows' title text is 12 px semibold at x 16, as Teams
<!-- AC:END -->
