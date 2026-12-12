---
id: TASK-0661
title: >-
  Answered calls get their own callback tag, so two calls with one person stay
  apart, as Teams
status: In Progress
assignee: []
created_date: '2026-12-10T07:23:00Z'
updated_date: '2026-12-11T22:22:00Z'
labels:
  - calling
dependencies: []
references:
  - TASK-0631
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's placed calls give each call its own callback URLs (…/x<tag>/callAgent/…), so every event comes back with a callTag naming its call. Answered calls use untagged callbacks: their events are told apart by call id when there is one, and otherwise by the other person (the held call's roster and end events, call_waiting::owns). Two calls with the same person (Teams on two devices, or two endpoints of one account) can then be mixed up: live on 2026-12-10 (TASK-0631, four callers into OST, test1 on two Teams web profiles) the held call's roster updates, which carry the person's merge leg, were filed under the other call with test1, and Merge Calls named a dead leg (addParticipantFailure 404/10202 "Replacement call was not found."). Teams' native calling stack registers per-call callbacks, so it never has this ambiguity.

Give answered calls a callback tag as placed calls have: forked answers build their callbacks from LocalParticipant (incoming.rs local_participant, trouter_callback), non-forked answers are accepted without our callback set and need to answer with one. Then held_owns/owns, left_tags and the end paths can rely on the tag. Review every place that infers "placed" or "another call" from an event having a tag: backend.rs superseded_untagged (a transfer or consult merge superseding an answered call must leave its tag in left_tags), ends_unanswered_call(tagged), the group-invite end, own_server_mute/early_rosters, live_roster::owns (watched calls), outgoing::is_other_calls_event, call_waiting::restore (the second call's late ends).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every answered call (forked or not) answers with its own callback tag, and its events carry it as callTag
- [x] #2 Two calls with the same person at once (two endpoints of one account): each call's roster, merge leg, hold, re-offer and end events go to that call only; Merge Calls of one into the other's held call succeeds (live, test accounts only)
- [x] #3 Transfer, consult transfer and consult merge of an answered call: the superseded call's late events don't end or change the call that replaced it (tests)
- [x] #4 Call waiting with answered calls: accept, restore after the second call ends, Resume of a held call and a held call's own end behave as before (tests and a live check)
- [x] #5 Events still untagged (an unanswered ringing call's end, a group invitation's end, watched meetings) are handled as before (tests)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built: a forked answered call's callbacks go under its own tag (incoming.rs answered_call_tag: FNV-1a of its call id, 12 hex digits, so its attach and its answer give the same one; tagged_surl), as placed calls' do; ActiveCall::call_tag. Held answered calls are told by it (call_waiting Held::tag/owner); a call left, merged, superseded (transfer, consult merge) or the second call of call waiting leaves its tag in left_tags. A held call keeps its people's merge legs from its own roster updates.
- Non-forked answers (the v1 accept, which sends no callbacks of ours) stay untagged, as agreed: a test shows such a call has no tag and its answer and accept carry no callbacks (incoming_net_tests a_legacy_call_is_answered_accepted_and_hung_up_in_order); untagged events still go by call id and the other side (call_waiting a_held_answered_calls_untagged_events_are_told_by_its_other_side). The calls seen live all came forked (callNotification).
- Live (testpc1, 2026-12-10 10:20 UTC, OST ost-test3; Teams on the web as ost-test1 on two profiles, then ost-test2; account locks held): both test1 calls held, test2's shown. test1's first call hung up: its tagged end (callTag 6bbf81936ed0) took only that held call. Merge of the other test1 call into test2's: addParticipantSuccess 15 s later, OST in "OST Test 2, OST Test 1", both Teams clients "Currently in this call (3)" (the case that failed with 404/10202 before).
- Still to do: AC #3 tests for transfer / consult transfer / consult merge of an answered call (its late tagged events), AC #4's live Resume with tagged calls, AC #5's group-invitation and watched-meeting cases.

- AC #3: the transfer-to-us and consult-merge paths share CallSlot::supersede_answered (untagged flag plus the old call's tag in left_tags) and the dispatcher's CallSlot::is_left_call_event; backend.rs superseded_call_tests::a_superseded_answered_calls_late_events_are_its_own covers both (the old call's tagged events are its own, the new call's are not, a non-forked one falls back to the untagged flag). A call transferred away ends the window (end_call_ui), so its late events find no call.
- AC #5: still-untagged events behave as before: an unanswered ringing call's end (ends_unanswered_call, unanswered_while_busy_tests), a group invitation's end (untagged, on the endpoint's own callbacks, unchanged), and a watched meeting takes only untagged events or its own tag (live_roster_tests: an untagged watch refuses a tagged event, now including an answered call's).

- AC #4 live (testpc2, 2026-12-10 14:42 UTC, #382 at 8a5305613 + the held-call helper fix; OST ost-test3, Teams on the web ost-test1 and ost-test2; account locks held): test1 answered; test2 accepted as a waiting call (test1 held); Resume of test1 swapped them (test2 held); test2 hung up while held: only that held call went ("the held call ended"), test1 carried on; test2 called again and was accepted (test1 held); test2 hung up while shown: test1 came back on hold ("back to the held call"), and Resume (Hold) resumed it. Each call's events carried its own callTag (six tags in the log, one per answered or probed call).

Built so far: #382 (which carries the #347, #353, #373 and #380 stack) ships ACs #2 to #5. A forked answered call gets its own callback tag: incoming.rs answered_call_tag (FNV-1a of the call id, 12 hex digits) and tagged_surl, ActiveCall::call_tag, IncomingCall::callback_tag. Its events come back with that callTag. Call waiting tells held answered calls by it (Held::tag/owner, call_waiting_logic owns). A call that is left, merged, superseded (transfer, consult merge: CallSlot::supersede_answered and is_left_call_event) or is the second call of call waiting leaves its tag in left_tags. Unit tests cover this (incoming tag tests, superseded_call_tests, the logic tests' tagged-owner case, live_roster_tests). Live: AC #2 (two calls with ost-test1, a tagged held end and a Merge Calls that succeeded) and AC #4 (accept, Resume swap, held end, restore, resume). Still open: AC #1 for non-forked (v1) answers. They accept without our callbacks, so they stay untagged, as agreed. A test proves their events still go by call id and the other side (incoming_net_tests a_legacy_call_is_answered_accepted_and_hung_up_in_order; a_held_answered_calls_untagged_events_are_told_by_its_other_side). Tagging them needs the v1 answer to send a callback set of ours. No live v1 invitation has been seen yet (all calls came forked).
<!-- SECTION:NOTES:END -->
