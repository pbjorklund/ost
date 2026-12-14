---
id: TASK-0717
title: 'Meeting chat pane system messages as Teams: 20 px line height and spacing'
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T01:06:00Z'
updated_date: '2026-12-13T16:56:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane Teams' system messages (joined, named the meeting, chat turned on, meeting started) wrap with a 20 px line height and start at y 395 in a 712 px window; OST's wrap at 16 px and start at y 414, so a wrapped line sits 4 px tighter and the block 19 px lower. Measured side by side 2026-12-12 00:43-01:03 UTC: Teams desktop 26304 on testpc1 (WebView2, CDP) as ost-test1, OST main 25923ffa (harness build) in testpc1 WSL as ost-test1/ost-test3, both windows 1008x712. testpc2's Teams is now 26334: re-check there first and match 26334 where they differ.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 System messages in the meeting chat pane use Teams' 20 px line height and row spacing
- [x] #2 The block's position matches Teams' at the same pane size
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2 alone in a Meet now, the meeting window resized to 1008x712 with SetWindowPos, chat pane open, CDP, 06:21 UTC, an other-device banner up):
- Rows (data-tid chat-pane-item, x 663, 317 wide, padding-top 8): joined [437, 28 tall], named the meeting [465, 48 tall, two lines], chat turned on [513, 28], Meeting started [541, 28]. Text divs at x 695, 277 wide, 12px/400/20px #616161, line boxes at 445, 473, 521, 549. Glyph rows (screenshot) 451, 479 / 499, 527, 555.
- The last row ends at 569; the compose box starts at 604.

OST before (main, same size and banner): 16 px lines (a two-line row 44 tall) and the block 21 px lower: glyph rows 456, 484 / 505, 525, 554.

OST now (this branch's QML through OST_QML_DIR on a harness build in testpc2 WSL, ost-test3, 06:47 UTC): glyph rows 451, 479 / 500, 527, 556, as Teams within 1 px (shots/s7-ost-chatpane3.png against Teams' s6-chatpane.png, meetx scratch).
- Conversation.paneRows (a pane on a meeting chat): rows 8 + 20 per line; the text on a 20 px line (lineHeight for plain and styled text; a div with CSS line-height for rich text, whose first line Qt keeps at 16 and whose lineCount reads 1, so its row height comes from its height); text drawn 10 down (rich 7) to land on Teams' glyphs; the list ends 27 over the compose box (12 elsewhere).
- Measured with event rows only; a regular message's spacing above the compose box wasn't re-read.

- Re-read after a regular message (07:49-07:53 UTC, 1008x712). Teams 26334: ost-test2 sent "OST spacing check (test accounts only)" in its Meet now. Its own bubble item ended at 569 and the compose box started at 603, the same as after event rows (569 / 604). OST (this branch's QML, ost-test3, the same message sent from the pane): the bubble ends about 572 and the compose box starts at 605, a 33 px gap against Teams' 34. The 27 px list margin holds after a message too (shots/s9-teams-msg.png, s9-ost-msg.png).
- Separate difference seen there: OST's own bubble wraps that text onto two lines where Teams' fits it on one at the same bubble width. Filed as its own task.

- 2026-12-13 16:40 UTC: re-read on a tree with main's newer compose layout. There the compose item starts flush with its box, where the older base had it 9 px above. With a message last, 27 left OST's bubble 8 px low (28 over the box against Teams' 34). Main's own 34 (TASK-0701) puts it 34 over the box, as Teams: time and text glyphs within 2 px, and OST's compose box itself sits 2 px lower (605 against 603). So the pane now uses main's 34, and the 27 special case is gone. The event rows are positioned from the same bottom, so they keep Teams' spacing.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The meeting chat pane's event rows (joined, named the meeting, chat turned on, Meeting started) sit on Teams' 20 px lines and in Teams' place: 8 + 20 px per line, and the last row or message 34 over the compose box.

Changes:
- Conversation.qml: paneRows (pane && meeting chat). In it, event and call rows are 8 + 20 per line, the time and label text get a 20 px line (CSS line-height in rich text), and the text is drawn where Teams' glyphs are. The list keeps main's 34 over the compose box (TASK-0701), which the pane shares. The rich-text review entry follows rowLabel's binding into rowText.
- docs/spec/call-and-meeting-window.md: the rows.

Tests: live in testpc2 WSL against Teams 26334 at 1008x712 (glyph rows within 1 px; the gap after a message re-read on main's compose layout); qmllint_pr_check; the rich-text review test.
<!-- SECTION:FINAL_SUMMARY:END -->
