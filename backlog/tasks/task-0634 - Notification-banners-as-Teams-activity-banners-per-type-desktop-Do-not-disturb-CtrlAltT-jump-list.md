---
id: TASK-0634
title: >-
  Notification banners as Teams: activity banners per type, desktop Do not
  disturb, Ctrl+Alt+T, jump list
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-10T02:24:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams shows a banner for each activity type whose Settings ▸ Notifications and activity choice is "Show in Activity and banner": mentions (Mention_Team, Visible_ChannelMention_v2, Mention_Tag, MentionInChat_Everyone, Mention_Person), replies (Reply, ReplyToReply), likes (Like, LikeInChat_v2), calendar and app activities (docs/spec/settings.md "Notifications and activity"). Its toast rule drops toasts under Windows Do not disturb when enableOSDnDSupportForCustomToasts is on (docs/spec/presence.md toast decision step 5; SS §10.4 opt-in toggle). Ctrl+Alt+T moves focus to the toast (SS §7). The taskbar jump list lists upcoming and ongoing meetings, Schedule a meeting and New chat (SS §7; on Linux: .desktop actions / the tray menu).
Gap items: docs/parity/gaps-shell-calendar-files.md §8 (4 items), §11.4 (1 item).
Built so far: Teams-style banners (TASK-0145, NotificationBanners.qml) for chat messages and @mentions in chats (backend_chat.rs:3547), meeting start (3883), reminders (2438) and calls; per-type settings saved as Teams saves them (TASK-0088, SettingsView.qml:1597); test notification, position and size; nothing reads the desktop's Do not disturb; the .desktop file has no Actions.

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Reactions, channel replies, tag/team/channel mentions and app activities raise Teams' banner exactly when their Settings choice is Show in Activity and banner, checked live against Teams desktop with two test accounts
- [x] #2 With the opt-in setting on, OST's banners are held while the desktop's Do not disturb (freedesktop notifications inhibition) is on
- [x] #3 Ctrl+Alt+T moves keyboard focus to the newest banner
- [x] #4 OST's launcher entry offers Teams' jump-list items (upcoming meetings, Schedule a meeting, New chat) where the desktop supports actions
- [x] #5 Unit tests cover which activity types banner under each setting
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "Show in Activity and banner" isn't honoured for reactions, replies, tag/team mentions and app activity (no banners for feed-only activity)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's toast resolvers (shared worker X1t/JUt/vTe/GJ/r1t) and defaults; jump list and Windows DND behaviour on testpc2.
2. api::activity::banner_wanted (per type, displayBanner, age, pause, apps) with unit tests; banner new Activity items, click opens the item.
3. Desktop Do not disturb (freedesktop Inhibited / GNOME show-banners) opt-in setting holding banners.
4. Ctrl+Alt+T focuses the newest banner.
5. Launcher actions: Schedule Meeting, New Message, and today's Up next meetings (rewritten every 15 min); msteams /l/meeting/new and /l/chat/0/0 links.
6. Live checks against Teams with two test accounts.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (shared worker toast resolvers X1t/JUt/vTe/GJ/r1t read; testpc2 as OST Test 2):
- Activity banners by type and setting (displayBannerV2/displayBanner first, then the toastSettings key with Teams' defaults; read, older than 5 min, paused: none; personal @mentions and chat messages come from the message). Unit tests for each type under each setting. Live: OST Test 3's heart on OST Test 2's message bannered in OST ('OST Test 3 reacted to your message', 'In chat with you', the message); Teams' own toast couldn't be captured side by side (its window was in another agent's meeting, which holds toasts).
- Banners never take the keyboard: X11 bypasses the window manager (WSLg focused every mapped window), Qt.WindowDoesNotAcceptFocus until Ctrl+Alt+T or a click in Send a quick reply; --banner-focus-test types while banners appear.
- Desktop Do not disturb (opt-in): freedesktop Inhibited, GNOME show-banners. No notification daemon on the test PCs' WSLg to check live.
- Ctrl+Alt+T focuses the newest banner; Ctrl+Shift+J / Ctrl+Shift+R join or open the chat of a meeting-started banner.
- Meeting-started banners break through Do not disturb, the desktop's and Mute all ('except calls and meetings').
- Launcher: Schedule Meeting, New Message, today's Up next meetings (three, refreshed every 15 min) in OST's own entry.

Meeting-started banners: Mute all spares them (Teams' label 'Mute all notifications except calls and meetings'); no evidence of a Do not disturb bypass in Teams 26304, so they follow the toast rule there. The gap list's 'bypasses Focus and DND' stays open.

Live check 2026-12-10 (Teams 26304, testpc1, acct locks held): meeting-started toast shows with OST Test 1 Available (Join / Message, ~30 s after the start) and not under Do not disturb (two runs, 80 s and 3 min; only the in-app 'Meeting Started' bar). OST matches (toast rule, urgent=false); gap item closed. Test meetings cancelled, test1 reset to Available.
<!-- SECTION:NOTES:END -->
