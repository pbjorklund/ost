---
id: TASK-0772
title: 'Meeting chat pane compose box: Teams 26334''s gutters, top and height'
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-13T16:58:00Z'
updated_date: '2026-12-13T19:37:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane at 1008x712, Teams 26334's compose box (testpc2, 2026-12-12/13, screenshots meetx scratch shots/s9-teams-msg.png) spans x 663..993 (331 wide) with its top edge at y 603 and its bottom edge at 687 (a 2 px brand focus line at 685-686 while focused). OST's (shots/s14-ost-own.png, harness build) spans 661..994, its top hairline split across 604/605, its bottom at 686, so it is 2 px further left, 1 px further right, about 1.5 px lower at the top and 1 px shorter. The side gutter is the pane-only paneComposeGut (12). Teams' box sits 14-15 in. Read Teams' compose container (gutter, border, radius, padding, editor and toolbar rows, focused and unfocused) over CDP and match it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Side-by-side measurements in the notes
- [x] #2 The meeting chat pane's compose box has Teams' left and right gutters and bottom edge at the same pane size (x 663..994, bottom edge 688 at 1008 x 712), and the pane's content reaches the window's right and bottom edges as Teams' does, in all three chat tabs
- [x] #3 The box's own height, rows, radii and focus line (the shared ComposeBox, also the main chat's) are handed to the compose agent as TASK-0776, with Teams' Light, Dark and High contrast values and its wrap behaviour
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 (testpc2, ost-test2 alone in a Meet now, 1008x712, CDP, 2026-12-13 17:31 UTC):
- message-pane-footer spans x 649..1008 (359 wide), from 1 px inside the pane to the window's right edge. Its 128.81 height plus its 6 px bottom margin reaches the window's bottom (577.19 + 128.81 + 6 = 712).
- The compose box spans x 663..994 (14 in on each side) and y 603..688 (85 tall); its bottom edge is 18 above the footer's bottom (706).
- Editor row: 331x42 at 663,603, with a 1 px #E0E0E0 top and side edge, radius 6 6 0 0; ckeditor padding 10 16 8 12.
- Toolbar row: 331x45 at 663,643 (2 px over the editor row), with a 1 px #E0E0E0 bottom edge, radius 0 0 4 4. Focused: inset 0 -4px 0 -2px #4F52B2. Buttons 32x32 at y 649; send at 955.
- 19:23-19:28 UTC, the same in Dark and High contrast:
  - Dark: edge #525252, fill #292929, focus line #7579EB, placeholder #ADADAD.
  - HC: edge #FFFFFF, fill #000000, no visible focus line, placeholder #FFFFFF.
  - Typing a wrapping line (never sent, then cleared): the editor row grows upward by 20 per line while the toolbar stays.

OST before (harness build, 2026-12-13 16:49): box x 661..994, top about 604.5, bottom edge 687.
- The pane gutter was 12.
- The three chat-pane Loaders (Everyone, private, lobby) inset their Conversation 1 px on every side, so the pane ended 1 px short of the window's right and bottom edges. That is also why your own bubble's right edge was 979 against Teams' 980.

OST now (paneComposeGut 14; the Loaders 1 in on the left and top only). Live at 19:35 UTC: testpc2 WSL, integration harness build with this change's QML through OST_QML_DIR (rq3), QML disk cache off, ost-test3 in a Meet now, 1008x712.
- The pane Conversation is at x 649, 359 wide, and reaches the bottom (93..712). The compose item spans x 663..994 and ends at 706.
- Pixels (shots/s17-ost-compose.png): left edge 663, right edge 993, bottom edge 687, all exactly Teams' (s9-teams-msg.png: 663 / 993 / 687).
- The top is 605.3 against Teams' 603: the box is 82.7 tall against 85. That is the shared ComposeBox's multiline layout, which the main chat uses too.
- On the coordinator's instruction that went to the compose agent (aca7b8faddff77560) as TASK-0776 (#520), with Teams' Light/Dark/HC values and the wrap behaviour. Grown upward from this bottom, the box lands on 603..688.
- A solo OST Meet now got no meeting chat thread within 65 s (the pane said "Select a chat to start messaging"). The pane's chatName was set through RC to show the compose box; nothing was sent.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The meeting chat pane's compose box now sits where Teams 26334's does: 14 px in from each side, with the pane reaching the window's right and bottom edges.

Changes:
- Conversation.qml: paneComposeGut 12 -> 14. Followed threads keep their own 32.
- CallWindow.qml: the three meeting-chat-pane Loaders (Everyone, private, lobby) inset their Conversation 1 px on the left and top only, not on every side. That also puts your own bubbles' right edge on Teams'.
- docs/spec/call-and-meeting-window.md: the pane's and compose box's geometry.

Left to the compose agent (TASK-0776): the box's own height (82.7 vs 85), rows, radii and focus line. That is the shared ComposeBox, with Teams' Light, Dark and HC values sent.

Tests: live in testpc2 WSL against Teams 26334 at 1008x712. Left, right and bottom edges are exact: 663 / 993 / 687. Also qmllint_pr_check.
<!-- SECTION:FINAL_SUMMARY:END -->
