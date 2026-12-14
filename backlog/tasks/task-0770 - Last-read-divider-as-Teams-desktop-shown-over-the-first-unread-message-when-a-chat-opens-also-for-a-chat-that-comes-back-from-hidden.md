---
id: TASK-0770
title: >-
  Last read divider as Teams desktop: shown over the first unread message when a
  chat opens, also for a chat that comes back from hidden
status: To Do
assignee: []
created_date: '2026-12-13T16:12:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen while checking TASK-0706 (2026-12-12, testpc2, Teams desktop 26334, OST as test2). OST Test 3 sent a message into a chat that test2 had just hidden, so the chat came back with one unread message. Opening it:
- Teams draws its "Last read" divider over the unread message: a brand rule across the list with "Last read" centred in brand text.
- OST draws none.

TASK-0614 built OST's Last read rule, so this case escapes it: either OST marks the chat read before the rows are made, or the first_unread rule misses a chat that was hidden. To do:
- Measure Teams' divider: its text, rule, colours and spacing, in Light, Dark and High contrast.
- Read the rule for when it shows and when it clears from Teams' bundles.
- Make OST match for this case and the ordinary unread case.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' rule for when the Last read divider shows and clears is read from its bundles and documented in docs/spec
- [ ] #2 OST shows the divider where Teams does (ordinary unread chat, and a hidden chat that a new message brings back), with Teams' text, rule, colours and spacing
- [ ] #3 Compared side by side with Teams desktop on testpc2 in Light, Dark and High contrast
<!-- AC:END -->
