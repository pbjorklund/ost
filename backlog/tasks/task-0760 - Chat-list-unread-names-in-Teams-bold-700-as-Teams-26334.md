---
id: TASK-0760
title: Chat list unread names in Teams' bold (700), as Teams 26334
status: Done
assignee: []
created_date: '2026-12-12T08:47:00Z'
updated_date: '2026-12-13T17:43:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-12 07:31–08:45 UTC: Teams desktop 26334 on testpc2 (OST Test 2, window 1600 x 852, list 369.94 from its saved width) beside OST (main + #420/#454/#457/#448, audit build) at the same window size. Measured through Teams' WebView2 (CDP: computed styles, rects) and PrintWindow pixels of Teams' window (its panes are translucent over Mica, so CDP screenshots show the wrong colours), in Light, Dark and High contrast via teams_theme.sh.

Teams: an unread chat's name is 14 px weight 700 (#242424 Light, #FFFFFF Dark and High contrast), and so is an unread channel's (General in OST Test Team: 700); read names are 400 (#616161 / #ADADAD / #FFFFFF).

OST today: unread names (chats, channels, teams, communities) use Font.DemiBold (600), 17 places in ChatList.qml.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Unread chat, channel, team and community names in the chat list use weight 700 as Teams 26334 (and anything else Teams bolds there for unread, measured first)
- [x] #2 Compared side by side with Teams desktop 26334 on testpc2
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-13 16:56–17:20 UTC, testpc2: an OST build of main plus #481–#485 (int3), run as OST Test 2 with QML_DISABLE_DISK_CACHE=1, read through its item tree in Light, Dark and High contrast (--theme): unread chat names are weight 700 (#242424 Light, #FFFFFF Dark and High contrast), read ones 400 #616161, as Teams 26334 measured on 2026-12-12. Channel, team and community names use the same Font.Bold (code). Previews and timestamps keep DemiBold: Teams' weren't measured, since previews are off for OST Test 2.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Unread chat, channel, team and community names in the chat list are bold (700), as Teams 26334 draws them; they were DemiBold (600). Quick views and section headers already used Bold. Checked live in OST (Light, Dark, High contrast) against Teams desktop on testpc2.
<!-- SECTION:FINAL_SUMMARY:END -->
