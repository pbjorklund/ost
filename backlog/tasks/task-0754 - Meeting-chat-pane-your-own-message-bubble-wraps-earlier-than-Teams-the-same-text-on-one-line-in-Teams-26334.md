---
id: TASK-0754
title: >-
  Meeting chat pane: your own message bubble wraps earlier than Teams' (the same
  text on one line in Teams 26334)
status: Done
assignee:
  - '@claude-meetx'
created_date: '2026-12-12T07:58:00Z'
updated_date: '2026-12-13T16:56:00Z'
labels:
  - calls
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In the meeting chat pane at 1008x712, Teams 26334 (testpc2, ost-test2, 2026-12-12 07:49 UTC, CDP) shows your own message "OST spacing check (test accounts only)" on one line in a bubble 263 wide (x 717..980, the chat-pane-message 36 tall). OST (the same text sent from its pane, ost-test3, integration harness build) draws the bubble at the same width but wraps the text onto two lines ("... (test accounts" / "only)"), so the bubble is taller. The bubble's text padding or font metrics differ. Screenshots: meetx scratch shots/s9-teams-msg.png and s9-ost-msg.png.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Your own message's bubble in the meeting chat pane has Teams' width, padding and line breaks at the same pane size (checked with that text and a longer one)
- [x] #2 Others' messages in the pane are checked the same way
- [x] #3 Side-by-side measurements in the notes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26334 on testpc2 (ost-test2 as organizer in "OST organizer card check", meeting chat pane, 1008x712, CDP, 2026-12-12 10:40 UTC). Own message bubble (chat-pane-message):
- 263.25 x 36 at x 716.75.
- padding 6px 11px 8px inside a 1 px transparent border, so the text is 12 in on each side, 7 down, 9 above the bottom.
- max-width calc(100% - 66px) of the 331 px column (265); radius 6; #E8EBFA; 14px/400/20px.
- The text "OST spacing check (test accounts only)" is 239.25 wide, on one line.
- The time "2:40 AM" (12/400 #616161) is 12 under the item's top, right-aligned to the bubble at 980; the bubble starts 2 under it.

OST before (main): bubble padding 16 (the main chat's), so the same text had 265 - 32 = 233 px and wrapped onto two lines (shots/s9-ost-msg.png). The body already sits 7 down.

OST now: in a meeting chat pane (pane && meeting chat) the bubble's horizontal padding is 12; the main chat keeps 16.
- Others' messages (AC #2) weren't observable: the session had one account in the meeting. To check.

- Others' bubbles (Teams 26334, 2026-12-13 16:46 UTC: ost-test2 in Teams and ost-test3 in OST in Teams' Meet now, 1008x712). Teams pads them 6px 11px 8px 15px inside the 1 px edge, so the text is 16 in on the left and 12 on the right. max-width calc(100% - 70px) (261 in the 331 column), #F5F5F5, x 679. "OST spacing check (test accounts only)" wraps there (233 for the text), unlike your own bubble.
- OST now: pad is the left inset and padR the right one, padH their sum (the 28 symmetric uses became padH). In a meeting chat pane: yours 12 / 12, others' 16 / 12. Elsewhere unchanged.
- Live, 16:49 UTC (testpc2 WSL, integration harness build, this change on its Conversation.qml through OST_QML_DIR, QML disk cache off, ost-test3, 1008x712):
  - your own "OST spacing check (test accounts only)": bubble x 716.02, 262.98 wide, text x 728.02, one line. Teams: 716.75, 263.25, 728.75.
  - others' "OST others check (test accounts only)": bubble x 679, text x 695 (16 in), 258.69 wide (text 230.69 + 28), as Teams' rule gives. Screenshots shots/s14-ost-both.png and s14-teams-others.png.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Message bubbles in the meeting chat pane now inset their text as Teams 26334's chat-pane-message does. Your own bubbles have 12 on each side; others' have 16 on the left and 12 on the right. Before, OST used the main chat's 16 on both sides, so a message Teams fits on one line wrapped onto two.

Changes:
- Conversation.qml: the bubble's pad is now its left inset and padR its right one, and padH (their sum) replaces every 2 * pad. In a meeting chat pane: yours 12 / 12, others' 16 / 12. Every other bubble is unchanged.
- docs/spec/call-and-meeting-window.md: the pane bubble's metrics, yours and others'.

Tests: live in testpc2 WSL against Teams 26334, with both accounts in one meeting (bubbles within 1 px); qmllint_pr_check; the rich-text review test.
<!-- SECTION:FINAL_SUMMARY:END -->
