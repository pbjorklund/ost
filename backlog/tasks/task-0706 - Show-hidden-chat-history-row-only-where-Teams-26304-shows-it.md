---
id: TASK-0706
title: Show hidden chat history row only where Teams 26304 shows it
status: To Do
assignee: []
created_date: '2026-12-12T00:08:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354), chat "OST group test" (OST Test 2 hid that chat earlier; its history before the hiding time isn't shown).

Teams: the timeline shows "Monday" and "Monday 6:12 PM Call ended 49s" with nothing above them: no "Show hidden chat history" row.
OST today: a "Show hidden chat history" row (link, 12 px brand, history icon) sits above "Monday" (Conversation.qml's synthetic ShowChatHistory event, added whenever the chat's historyHidden time has messages before it, TASK-0616), pushing the rest 23 px down.

Teams' rule for that row (the ThreadActivity/ShowChatHistory item: which hidden chats get it, and when) has to be read from its bundles and checked live: hiding a chat and getting a message in it again, with and without loaded history before the hiding time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Teams' rule for showing "Show hidden chat history" is documented in docs/spec (from its source, with the client version)
- [ ] #2 OST shows the row exactly where Teams does, checked live with a test chat hidden and shown again
- [ ] #3 Selecting the row shows the hidden history as Teams' does
<!-- AC:END -->
