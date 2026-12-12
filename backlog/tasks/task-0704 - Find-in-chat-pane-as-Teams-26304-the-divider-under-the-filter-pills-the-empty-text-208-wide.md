---
id: TASK-0704
title: >-
  Find in chat pane as Teams 26304: the divider under the filter pills, the
  empty text 208 wide
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T00:07:00Z'
updated_date: '2026-12-12T02:04:00Z'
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
- [x] #1 The pane draws Teams' divider under the filter pills in every theme
- [x] #2 The empty state's text wraps as Teams' (208 wide)
- [x] #3 Compared side by side with Teams desktop 26304 on testpc2 in Light, Dark and High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- FindPane: the line under the filter pills is now 1 px at 153 (a whole pixel), drawn over the list and its idle state, in #F0F0F0 (Dark #3D3D3D, High contrast white). The idle hint is 208 wide.
- Live check (testpc2, Teams desktop 26334, 2026-12-12 01:52-01:55): the line is at y 201 in both apps (pane top 48), #F0F0F0 / #3D3D3D / white in Light / Dark / High contrast. The hint wraps after "shared" in both.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The Find pane gets Teams' line under the filter pills, and the idle hint wraps where Teams' does.

Changes:
- A 1 px line at 153 across the pane, on top of the list and the idle state: #F0F0F0, Dark #3D3D3D, High contrast white. Before, OST's 0.67 px line sat hidden under them.
- The idle hint is 208 wide, so it breaks after "shared".

Tests: qmllint (0 above the baseline), live side-by-side check against Teams desktop 26334 in Light, Dark and High contrast.
<!-- SECTION:FINAL_SUMMARY:END -->
