---
id: TASK-0718
title: 'Call and pre-join window title as Teams: 12 px semibold, 16 px in'
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T01:07:00Z'
updated_date: '2026-12-12T08:19:00Z'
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
- [x] #1 The call and pre-join windows' title text is 12 px semibold at x 16, as Teams
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (2026-12-12, CDP):
- Pre-join "Meeting join | Meeting with OST Test 2": title-bar-title at 16, 8, 12px/600/16px #242424 (1184x692 and 1008x712).
- Meeting window "Meeting with OST Test 2": title-bar-title at 16, 7.5, 12px/600/16px #242424 (1008x712, 06:21 UTC).
This matches 26304 (testpc1): semibold, 16 in.

OST: ChildWindowTitleBar gains meetingTitle (12 px semibold, 16 in, 8 down). CallWindow's and PreJoin's title rows set it; other pop-outs keep 8 in, regular (Help, captions and chat windows were measured that way on winpc).
Live 06:24 UTC (this branch's QML through OST_QML_DIR on a harness build in testpc2 WSL, ost-test3): pre-join title at 16, 8, 12/600 (1184x712 and 1008x712); meeting window title at 16, 8, 12/600 (1008x712).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The meeting and pre-join windows' title is 12 px semibold, 16 px in, as Teams (26304 and 26334). Other pop-outs keep their regular title 8 px in.

Changes:
- ChildWindowTitleBar.qml: meetingTitle (x 16, y 8, Font.DemiBold).
- CallWindow.qml and PreJoin.qml: meetingTitle: true on their title rows.
- docs/spec/call-and-meeting-window.md: the title row line.

Tests: live in testpc2 WSL against Teams 26334 read over CDP; qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
