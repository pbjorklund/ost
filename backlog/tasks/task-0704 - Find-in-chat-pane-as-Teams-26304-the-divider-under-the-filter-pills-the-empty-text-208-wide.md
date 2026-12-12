---
id: TASK-0704
title: >-
  Find in chat pane as Teams 26304: the divider under the filter pills, the
  empty text 208 wide
status: To Do
assignee: []
created_date: '2026-12-12T00:07:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354) at the same 1384 x 851 content size, Find in chat open in "OST Test 3". Teams measured through its WebView2 (CDP) and pixels, OST through its item tree.

Teams:
- A 1 px NeutralStroke3 line (#F0F0F0 in Light) runs across the whole pane (x 1024 to 1383) at y 201, under the filter pills (161, 24 tall).
- The empty state's text ("Find messages, files, and URLs shared in this chat.", 12 px NeutralForeground3) is 208 wide, centred (1100.5), so it breaks after "shared".

OST today:
- No line under the pills.
- The text is 228 wide (1090.67) and breaks after "shared in".
- The rest matches within 1 px (search box, pills, picture, "Search in this chat", Send feedback footer).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The pane draws Teams' divider under the filter pills in every theme
- [ ] #2 The empty state's text wraps as Teams' (208 wide)
- [ ] #3 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
