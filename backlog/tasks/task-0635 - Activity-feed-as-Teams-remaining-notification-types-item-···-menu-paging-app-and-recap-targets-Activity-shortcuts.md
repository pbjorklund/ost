---
id: TASK-0635
title: >-
  Activity feed as Teams: remaining notification types, item ··· menu, paging,
  app and recap targets, Activity shortcuts
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-09T12:08:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' Activity (docs/parity/shell-settings.md §5, docs/spec/activity-feed.md): notification types with their own wording and glyphs (@team/@channel, made owner, trending, meeting invite / update / cancel / forward, status-change alert, app notifications); each item's hover ··· (mark read/unread, turn off that kind of notification); 30 days of feed with paging; opening an app activity follows its customTapAction (recaps, Planner tasks); in Activity, Ctrl+Alt+K marks all read and Ctrl+Alt+U / Ctrl+Alt+M filter the feed (re-check on Teams 26304, which binds Ctrl+Alt+U to the chat list's Unread pill); a More filters dropdown (Replies, Reactions, Apps, Voicemail, Missed calls) if Teams 26304 still has it (unverified).
Gap items: docs/parity/gaps-shell-calendar-files.md §9 (1 item), §10 (5 items).
Built so far: src/api/activity.rs words tag mentions, mentions, replies, reactions, reminders, added to team, channel shared with your team, missed calls, voicemail and msGraph app activities (activity.rs:663-765; the rest fall to "{who}: {type}", :766); customTapAction parsed (:860) but never opened (Main.qml:4622-4644); newest 200 loaded (ACTIVITY_LIMIT, backend.rs:13356); header ··· with Mark all as read and Notification settings, filter box and Unread / @Mentions / Tag mentions pills (ActivityView.qml:116-154, TASK-0367); Shift+Esc marks all read (Main.qml:441).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Every activity type Teams words has Teams' headline, place line and glyph in OST, checked against Teams desktop for the same feed
- [ ] #2 Hovering an item shows Teams' ··· with its actions, and each works as in Teams
- [ ] #3 Scrolling to the end loads older items back to Teams' 30-day limit
- [ ] #4 Opening an app activity (meeting recap, Planner task, other apps) goes where Teams goes
- [ ] #5 Activity shortcuts and the filter set match Teams desktop 26304, checked side by side
- [x] #6 Unit tests cover the new types' parsing and wording
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's activity processors (titles per type), item ··· options per processor, retention and paging, app targets; check the feed on testpc2.
2. Parse and word the remaining types (@team/@channel/@Everyone, made owner, shared channel, followed posts); unit tests.
3. Item ··· menu (read/unread, Remove, Notification settings, turn-offs, Call back, Chat) with activity_menu.mjs + tests.
4. 30-day paging on scroll; app items open their customTapAction.
5. Activity shortcuts (Ctrl+Alt+U, Ctrl+Alt+M, Shift+Esc) and dialog section; live checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 activity processors (shared worker m2n: mention_team/channel via the thread's name, General, Everyone, promoted to admin, added to a shared channel, follow) and item options per processor; feed compared with Teams' Activity on testpc2 (reactions, calendar updates, missed calls, voicemail, cancellations).
- New wording with Teams' string ids; unit tests (parse and words).
- Item ··· (read/unread, Remove, Notification settings, Turn off likes and reactions / team and channel mentions / an app, Call back, Chat).
- 30 days: older pages on scroll (syncState), net tests with recent times.
- App items open their customTapAction, else the thread, else the browser.
- Keys in Activity: Ctrl+Alt+U, Ctrl+Alt+M, Shift+Esc; the dialog's Activity feed section as Teams'. Teams 26304 has no More filters dropdown.
- --activity-check-test logs the feed, the first item's menu, the filters and paging (run pending a build that loads; the first run caught a binding on the wrong view, fixed).
<!-- SECTION:NOTES:END -->
