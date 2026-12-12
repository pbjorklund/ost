---
id: TASK-0665
title: >-
  Delete channel 403 on new private and shared channels: no bug in OST (the
  check passed the team thread)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-10T12:34:00Z'
updated_date: '2026-12-10T12:35:00Z'
labels:
  - parity
  - desktop
  - chat
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Seen 2026-12-10 while checking Leave channel for TASK-0609: deleting the test channels through OST answered 403. The live check's cleanup had called channelAction("delete-channel", teamId, teamThread, channelId), passing the team's thread where the channel goes. OST read the team's thread (no private group in it) and asked the middle tier to delete the team's own thread, which the service refused. OST's own Delete channel (ChannelMenu) passes the channel itself.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST's Delete channel removes a private channel made in OST Test Team (no 403), checked live
- [x] #2 The harness passes the channel where the channel goes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read a real new private channel's thread
2. Delete it through OST, live
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-10, testpc1 WSL, OST Test 3. Thread 19:EUixnTs4ufIx-Pk50BHGop57gAuusQgOIPAvATTp8KU1@thread.tacv2 ("OST delete check private", made through OST with --chat-channel-check=make) has threadSubType PrivateChannel, substrateGroupId and tenantid, so private_channel_group finds its group.
- --chat-channel-check=cleanup, now passing the channel (fixed in #369), deleted it through OST: "the test channels deleted through OST", 0 failures.
- The 403 seen before was the check calling delete-channel with the team's thread as the channel.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
No change to OST: its Delete channel works for a new private channel (verified live on testpc1 as OST Test 3). The 403 seen on 2026-12-10 came from --chat-channel-check passing the team's thread where the channel goes; that call is fixed in #369.
<!-- SECTION:FINAL_SUMMARY:END -->
