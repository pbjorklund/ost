---
id: TASK-0707
title: >-
  Chat unread state as Teams for every chat (OST has 15 of OST Test 2's unread
  chats as read)
status: In Progress
assignee: []
created_date: '2026-12-12T00:47:00Z'
updated_date: '2026-12-12T03:35:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Measured on 2026-12-12 at 00:40 UTC on testpc2, OST Test 2 (TASK-0609 AC #5):
- Teams desktop 26304 shows 31 on the folded Chats section. After See more, 32 rows are bold.
- OST's --chat-badge-check (#420) loaded 205 chats and counted 17 unread.

OST has these as read; Teams has them unread:
- 7 "OST and OST Test 3" group chats;
- "+1 805-697-1662 and OST";
- OST TEST 513 recording consent, OST TEST 350 copy;
- OST TEST 348 ost, OST TEST 348 invite B, OST TEST 348 invite;
- "Event group: Quarterly all-hands", OST large chat test.

One known cause: chat_unread_states (src/api/messages.rs) reads only the chat service's first 100 conversations (pageSize=100). A chat past those stays read. The recent group chats need a cause of their own; check their lastMessage, consumptionhorizon and bookmark against Teams' rule.

It makes every count built on unread wrong: the bold rows, the dots, the folded Chats badge and the app bar's Chat badge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every chat Teams desktop 26304 shows as unread is unread in OST, and every chat it shows as read is read in OST, compared chat by chat for OST Test 2 (harness plus Teams' list)
- [x] #2 The unread state covers all of your chats, not only the chat service's first 100 conversations
- [ ] #3 The folded Chats section's number badge and the app bar's Chat badge give the same counts as Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-12 03:20–03:35 UTC, testpc2, OST Test 2 (OST_DEBUG_UNREAD=1 dumps, Teams desktop 26304's worker code):
  - Cause 1, fixed: OST takes the list's unread state from load_server_unread → unread_chat_ids. That read only the chat service's first slice of conversations (pageSize=100, latest changed first). The CSA list's own is_unread can't stand in: its view has no consumption horizons. unread_chat_ids now follows `_metadata.backwardLink` through every slice (at most 20; a later slice failing keeps what came). A pushed change still reads only the first slice (check_unread). With all slices, OST TEST 348 ost, OST TEST 348 invite, OST TEST 348 invite B, OST large chat test, OST TEST 513 recording consent and "Quarterly all-hands" come out unread, as in Teams: 6 of the 15.
  - Cause 2, still open (AC #1, #3): the 7 "OST and OST Test 3" chats, "+1 805-697-1662 and OST" and OST TEST 350 copy have no lastMessage and no horizon in either the CSA mychats view or the chat service's msnp24Equivalent view, so OST has them read. Teams' badge rule (chat-badge-count-publisher isConvUnread) needs `!!lastMessage`, yet Teams counts them. So Teams' own conversation sync carries a lastMessage for them that these listings don't. Next: read their state the way Teams' sync does (CSA v3 teams/users/me, which chat_sync already reads for communities), then compare chat by chat again.
  - OST_DEBUG_UNREAD=1 logs each chat's inputs (UNREAD-DEBUG for the CSA list, UNREAD-SERVICE for the service) for that comparison.
<!-- SECTION:NOTES:END -->
