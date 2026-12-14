---
id: TASK-0607
title: >-
  Your own presence as Teams: priority contacts through Do not disturb, pushed
  own presence, app-set states, status-change alerts, flyout picture
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:02:00Z'
updated_date: '2026-12-12T03:11:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' toast rule (docs/spec/presence.md "Do not disturb and notifications"): a chat toast's isUrgent = isFromPriorityContact || isUrgent; isFromPriorityContact is a 1:1 chat (or activity type UserContact / Mention / Reaction) whose sender is in the priority-contacts list (enablePriorityContactsNotifications), so priority contacts break through DND and Presenting (redacted while presenting). Teams follows your own presence through presenceUpdateEvent, not a poll, and shows app-set states on you: In a call / In a meeting / Presenting, Out of office (purple), Focusing, Away with Last seen (docs/parity/shell-settings.md §3.2, §3.7). Outside calls you can only pick a status less available than the computed one (SS §3.3, order Available > Busy > In a meeting > In a call > DND > BRB > Away > Offline). Notify when available raises a banner and feed item when a tagged person (up to 15) becomes available (SS §3.5). Clicking the avatar in the profile flyout changes your picture (SS §2 header).
Gap items: docs/parity/gaps-shell-calendar-files.md §4 (1 item), §5 (5 items).
Built so far: toast_decision drops banners under DND/Presenting and lets urgent ones through (desktop/src/backend.rs:6051, TASK-0041); Privacy ▸ Manage priority access edits the list (TASK-0088, SettingsView.qml:2225, api::contacts PeopleList::Priority); own presence comes from the minute presence poll through the self chat entry (Main.qml:1959-1961, desktop/src/presence_watch.rs); Presence.activityLabel words call activities on cards (Presence.qml:43); Notify when available tagging (TASK-0075, contactsv3) and Settings ▸ Notifications ▸ Presence ▸ Manage status notifications (TASK-0088); View account in the flyout (TitleBar.qml:1308); ProfilePictureDialog.qml exists for personal accounts only.

Priority from the gap list: P1. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A 1:1 message from a priority-access contact shows a banner while you are Do not disturb (redacted while presenting), exactly as Teams desktop shows it, checked live with two test accounts
- [x] #2 Your status in the title bar and flyout follows the presence service's pushed updates (no 60 s lag) and never falls back to Available when the self chat is missing
- [ ] #3 Your own flyout and title bar show In a call, In a meeting, Presenting, Out of office and Focusing with Teams' labels and colours, checked side by side with Teams on winpc
- [x] #4 Outside calls the status menu only lets you pick a status less available than the computed one, as Teams does
- [x] #5 When a person you tagged with Notify when available becomes available or goes offline, OST shows Teams' banner (Teams 26304: a banner only, no feed item), checked live against Teams desktop
- [x] #6 Clicking the avatar in a work account's profile flyout opens Teams' change-picture flow and the new picture shows in Teams
- [x] #7 Unit tests cover the priority-contact toast rule and the status ordering rule
- [x] #8 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: your own Out of office presence isn't shown in your flyout and title bar (TitleBar.qml:1208)
- [x] #9 Status Duration offers Custom with Teams' Expiration date and time pickers after the presets
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Research Teams 26304 (bundles + live on testpc2 as OST Test 2): toast rule, priority access, me control labels (async-entry P/x), follow-presence job, edit-avatar dialog, availability order.
2. Presence pushes: subscribePresence on each Trouter connect (you + Notify when available people), route /unifiedPresenceService pushes to the desktop, apply them like the poll (apply_presences).
3. Title bar/flyout/tray read your pushed presence (my_presence_json), words and badge per the me control; no Available fallback.
4. Priority contacts in the toast rule; urgent sound for priority.
5. Follow-presence banner (Now available / Now offline).
6. Work flyout avatar → Change your profile picture dialog (PATCH {mt}/beta/users/profilePicture).
7. Availability order for optimistic status; service read back.
8. Unit tests (Rust + node), harness --presence-watch-test; live side-by-side checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 checked on testpc2 (OST Test 2) and in its bundles:
- Pushes: subscribePresence (v1/pubsub/subscriptions/{epid}, x-ms-client-type and x-ms-client-version required) on each Trouter connect; one request at a time, the first retried. Live: Busy and Available set in Teams reached OST about 0.1 s after the click.
- Words: the me control's table (In a call, In a meeting, Presenting, Focusing, '{status}, Out of office', Out of office); OOF badge in the title bar, flyout and tray.
- Priority contacts: a 1:1 message or @mention from a priority-access person is urgent to the toast rule (shows under DND, redacted while presenting, through Mute all when urgent ones are allowed). Live: OST Test 3's 1:1 message under DND bannered in Teams and in OST.
- Order: outside a call a more available pick isn't shown at once (pick_shows); the service's answer decides.
- Follow presence: Teams shows a banner only ('Now available' / 'Now offline'), no feed item: AC #5's 'and feed item' doesn't match Teams 26304. Live trigger not seen (OST Test 3 stayed Available).
- Picture: work flyout avatar opens 'Change your profile picture' (PATCH {mt}/beta/users/profilePicture); not saved live (shared account).
- Duration ▸ Custom: Expiration date (170x32, 'Wed Dec 09 2026') and Expiration time (107x33, half hours), page 320x325, as measured.
- Focusing: no test-account focus time to trigger it; In a meeting / Presenting labels from the bundle table.

Follow-up (2026-12-10, testpc1 OST as test2 with --presence-watch-test beside Teams 26304 on testpc2, acct locks held):
- AC #3: In a call (Meet now and a joined scheduled meeting, alone) and Presenting (sharing a screen) match Teams label for label, icon and colour; Busy, Out of office matches (red ring). Teams hides Set work location while you're out of office (me control: hideSetWorkLocation || presence.availability.outOfOffice.isOutOfOffice): OST now does too. In a meeting not reached (joining alone, scheduled or not, is InACall in both); Focusing needs Viva Insights' focus extension, not reproducible here.
- AC #5: OST raised the follow-presence banner for OST Test 3 on Busy -> Available (and on test3 signing in); Teams desktop as test2 showed neither a toast nor an Activity item in three tries, although its rule (worker shouldNotifyFollowPresenceChange) is OST's. Teams' side unverified.
- AC #6: not run: the only copy of test2's picture to restore is a 196 px cache; waiting for approval to change the shared account's picture.

Follow-up, part 2 (2026-12-10):
- AC #3, In a meeting: reproduced and matching. OST Test 3 organized a meeting covering now and test2 accepted it without joining; both clients show "In a meeting" with the red dot (activity InAMeeting). A meeting test2 organizes itself, unjoined, is Busy in both.
- The work plan's Remote location shows Teams' regular home in text colour, as Teams draws it; a hand-set Remote stays filled brand.
- AC #6: OST's dialog saved a new picture, and Graph then served it (420 px). Teams desktop kept its cached avatar for the few minutes watched. test2's original was put back through Teams' own upload: the same image, stored at 420 px.
- AC #5: the Teams side is still unverified (no toast or feed item in three tries).

AC #3 stays open only for Focusing, which needs Viva Insights' focus extension and can't be produced here; the other four states match.

- AC #5 live (2026-12-12, account locks held; Teams 26304 on testpc2 and OST on testpc1, both as OST Test 2, which follows OST Test 3): OST Test 3 signing in to OST as its only client: Teams' toast "OST Test 3 / Now available" at 03:02:46, OST's banner with the same text at 03:02:43; signing out: "Now offline" at 03:04:23 and 03:04:21. No feed item in either (Teams' worker shouldNotifyFollowPresenceChange: Available or Offline, a change, not out of office). The AC now says what Teams does. (Teams' toasts from 02:58 on were captured while testpc2's Teams was left in High contrast by another check: their look, not their text or timing, is affected.)
<!-- SECTION:NOTES:END -->
