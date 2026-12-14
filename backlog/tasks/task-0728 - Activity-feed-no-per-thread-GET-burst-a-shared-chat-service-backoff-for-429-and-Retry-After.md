---
id: TASK-0728
title: >-
  Activity feed: no per-thread GET burst; a shared chat-service backoff for 429
  and Retry-After
status: Done
assignee: []
created_date: '2026-12-12T02:33:00Z'
updated_date: '2026-12-12T08:54:00Z'
labels:
  - perf
  - desktop
  - chat
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen 2026-12-12 on testpc1 (ost-test1, spatest log of a 02:28:24 UTC run): 22 HTTP 429s, all GET {chat service}/v1/threads/{id}?view=msnp24Equivalent (amer.ng.msg.teams.microsoft.com), within ~0.8 s (02:29:05.22-06.00), 41 s after start; 20 from activity ("activity: thread ... not read"). Cause: activity::resolve (src/api/activity.rs:483-488) calls thread_facts for every thread its feed items name, four at a time (chunks(4) + join_all), and thread_facts makes two GETs per thread (/v1/users/ME/conversations/{id} and /v1/threads/{id}): a feed naming 20+ threads sends ~40 requests in under a second. A 429 is not cached (asked again next time) and Retry-After is ignored on this path, so every feed refresh repeats the burst; chat_sync honours Retry-After (5 s doubling to 5 min) but the other chat_get callers have no shared backoff. ost-test1 is shared by several OST instances, which adds to the same per-user quota.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Capture what Teams 26334 does for the same activity feed: whether it GETs threads per item at all, and its 429 handling
- [x] #2 No per-thread GET burst: batch or bound the concurrency, and cache failures briefly
- [x] #3 A shared chat-service backoff honours 429 and Retry-After for every caller, not just chat_sync
- [x] #4 A test shows a 429 makes all chat-service callers back off
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- AC #1, Teams desktop 26304 on testpc2 as OST Test 2 (2026-12-12 03:15 and 03:51 UTC):
  - Warm open of Activity (Chat ▸ Activity, CDP on every page and worker target): Teams sent no per-item thread reads. On the chat service it made one GET threads/{id}/consumptionhorizons and one PUT conversations/48:notifications/properties (its read horizon).
  - Its worker names an activity's place from its own conversation store (getConversationFromConversationManager by sourceThreadId), not from a read per item. A chat with a topic gives NamedGroupChat (with backroom variants); an unnamed one gives its members' names; a channel gives locationParams {teamName, channelName}, and failing that "Unavailable conversation".
  - Its retry policies retry a 429 after max(Retry-After, nextDelay), where nextDelay = (0.5·4^n + random·2^n) s, capped at 144 s.
  - Cold start: not captured. Teams can't be restarted on the shared PC.
- Built:
  - one chat-service gate (client::chat_gate) for every chat_* caller except message sends, which keep their own per-message retry;
  - Activity names places from the teams list (listed_channel) and the chat list (listed_chat_topic, with backroom_of) before any read;
  - a thread read only for a conversation neither list has had: two at a time, behind the gate, with a failure remembered for 2 minutes.

- Live (testpc2 WSL, OST Test 3, first 100 s of a run, RUST_LOG client=debug): main's Activity made 53 chat-service GETs, 8 of them conversations/{id}?view and 14 threads/{id}?view. This branch made 35 GETs, with 0 conversation reads and 6 thread reads (the 6 are other features' title and roster reads: the 14 before, less Activity's 8). No 429s either time. Activity named every place from the teams and chat lists.
- Settings: Teams' settings app has no failure UI for a preference save (read receipts, locale: optimistic updateUserPreferences; an error only logs and the control reverts). OST's "Couldn't save your setting. Try again." line, which isn't a Teams string, is gone.

- 2026-12-12 (Codex on #457 after the rebase): chat_get wraps the gate's at-once refusal in its context, so the chat list's roster reads (generated_titles) didn't see HTTP 429 in its text and dropped those chats from their retry. client::is_throttled now finds the HttpError in the chain; unit test a_wrapped_throttle_is_still_a_throttle and the gate net test cover it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Activity no longer bursts thread reads, and one 429 holds back every chat-service caller.

- client::chat_gate: one throttle per chat-service host for every chat_* call (message sends keep their own retry). A 429 closes it for Retry-After or Teams' backoff (0.5·4^n + 0.5·2^n s, at most 144 s). The longer of two deadlines wins. A caller waits out the last 2 s (and looks again after) or is refused at once without sending. Only an answer after the wait reopens it.
- Activity names places as Teams does, from what OST holds: the teams list for a channel's team and name, the chat list for a chat's topic and backroom kind. A thread is read only for a conversation neither list has had: two at a time, behind the gate, a failure remembered for 2 minutes.
- Settings: a failed save shows nothing, as in Teams.
- Tests: the gate holds every caller (and keeps the longest wait), a short wait is waited out, the backoff steps, listed conversations are named without reads. All 1296 net tests pass.
- Live: OST Test 3's first 100 s went from 53 chat-service GETs (22 per-thread) to 35 (6, none from Activity).
<!-- SECTION:FINAL_SUMMARY:END -->
