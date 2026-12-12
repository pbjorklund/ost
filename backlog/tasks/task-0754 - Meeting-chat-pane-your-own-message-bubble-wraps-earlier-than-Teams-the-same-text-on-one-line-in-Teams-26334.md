---
id: TASK-0754
title: >-
  Meeting chat pane: your own message bubble wraps earlier than Teams' (the same
  text on one line in Teams 26334)
status: To Do
assignee: []
created_date: '2026-12-12T07:58:00Z'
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
- [ ] #1 Your own message's bubble in the meeting chat pane has Teams' width, padding and line breaks at the same pane size (checked with that text and a longer one)
- [ ] #2 Others' messages in the pane are checked the same way
- [ ] #3 Side-by-side measurements in the notes
<!-- AC:END -->
