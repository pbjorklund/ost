---
id: TASK-0633
title: >-
  App shell leftovers as Teams: missing shortcuts, offline banner, Teams app
  badge, collapsed app bar, F11, pane dividers, Restart pill
status: Done
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-12T01:15:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop (docs/parity/shell-settings.md §1, §4, §7-§9, §12, §13): Ctrl+H history, Ctrl+L list, Ctrl+M message pane, Ctrl+F6 / Ctrl+Shift+F6 next / previous section, F11 full screen, Ctrl+Alt+Shift+1 downloads diagnostic logs, Ctrl+Alt+Enter focuses the pane divider (arrows resize) and Ctrl+Shift+Enter restores the default width, Alt+/ shows shortcuts. An Offline / Reconnecting banner sits at the top of the main pane ("You're offline…" / "Reconnecting…"; confirm wording on winpc). Collapse app bar leaves a ≡ button in the rail; right-click ▸ Pin AppBar keeps it visible. In the Separate view the Teams app badges channels with unread @mentions and followed threads (2026 badge model, SS §4 "Badges"). A Restart pill appears beside ··· when an update is staged. Pinned windows shrink slightly. With enableResizableSlotsPolishedCursor a focused divider also shows Resize smaller / Resize larger buttons (docs/spec/chat-list-and-header.md §1; check the live flag). (Double-click pop-out of a chat row is in the chat keyboard task.)
Gap items: docs/parity/gaps-shell-calendar-files.md §1 (2 items), §6 (1 item), §7 (3 items), §9 (1 item), §20 (1 item), §21 (1 item); docs/parity/gaps-chat-messages.md §A1 (divider shortcuts, Resize buttons), §A12 (Ctrl+L, Ctrl+F6).
Built so far: F1, Ctrl+=/-/0, Ctrl+Alt+Shift+R, Ctrl+O, Ctrl+Shift+N (Main.qml:383-395, 683-685; Conversation.qml:904); F11 only in the meeting window (CallWindow.qml:5142); chat list divider with drag, double-click reset and arrow keys (ChatList.qml:795-812); Chat badge rules (Main.qml:2618-2620, ChatList.qml:563); auto collapse hides the whole rail (AppRail.qml:84-90); About's update line and Update now (TASK-0154); tray Help ▸ Collect Support Files (TASK-0041); outbox queue and replay (src/api/outbox.rs); the bottom red statusText strip (Main.qml:5135).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Ctrl+L, Ctrl+M, Ctrl+F6, Ctrl+Shift+F6, F11, Alt+/, Ctrl+Alt+Shift+1, Ctrl+Alt+Enter and Ctrl+Shift+Enter work in the main window as in Teams desktop, and the Keyboard shortcuts dialog lists them
- [x] #2 Losing the network shows Teams' Offline banner at the top of the main pane (Teams 26304: offline_banner_messagev2 with its connectivity page link while the network is offline; no separate Reconnecting state), and it clears on reconnect
- [x] #3 With Collapse app bar the rail keeps Teams' ≡ button, and right-click ▸ Pin AppBar works as in Teams
- [x] #4 In the Separate view the Teams app shows Teams' badge count
- [x] #5 A staged update (a newer release found) shows Teams' Restart pill beside ··· that restarts OST, or the item is recorded as not applicable with the reason
- [x] #6 Pin on top behaves as Teams desktop does (checked live), and harness tests cover the new shortcuts (chat-list double-click pop-out is TASK-0599)
- [x] #7 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: the warning after two pop-out windows ("may slow the system… Proceed"); drag to reorder on the app bar (only Move up / Move down, AppRail.qml:315-316); the count is unread unmuted chats plus Activity only (Main.qml:734-735): no Teams/channel count, mention or followed-thread rules
- [x] #8 Open application in background starts OST hidden in the tray at sign-in, as Teams
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304 on testpc2: shortcuts dialog (General, Navigation, Debug), Ctrl+L/M/F6/Alt+/, F11, collapsed app bar toggle and its menu, pin on top, offline banner source.
2. Title bar app bar toggle (Ctrl+\, badge, Customize app bar), Unpin window button while pinned.
3. Shortcuts: Ctrl+L, Ctrl+M, Ctrl+F6/F6 sections, Alt+/, Ctrl+Alt+Enter / Ctrl+Shift+Enter dividers, Ctrl+Alt+Shift+1 logs; dialog rows as Teams.
4. Offline banner from NetworkManager's state with Teams' text and connectivity help article.
5. Separate view Teams app badge; Update and restart when a newer OST is installed over the running one.
6. Harness --shell-keys-test; live checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (testpc2):
- Keys: Ctrl+F6/F6 go Search -> Activity -> More list options -> header picture -> compose, Ctrl+Shift+F6 back; Alt+/ opens Keyboard shortcuts; F11 does nothing in the main window (Teams: meetings only); the dialog lists Teams' General/Navigation/Debug rows. OST --shell-keys-test shows the same order and the other keys.
- Offline banner: Teams' Severe shell banner from the OS online state; OST reads NetworkManager (not reproducible with a firewall block: the OS stays online).
- Collapse app bar: Teams 26304 has a title-bar toggle (badge 'Expand app bar, N notifications', right-click Customize app bar), no Pin AppBar: OST follows that.
- Restart pill: Teams 26304 offers 'Update and restart Teams' in ··· when an update is staged; OST: 'Update and restart OST' when a newer binary replaced the running one.
- Pin on top: the window keeps its size; 'Unpin window' button before ···.
- Pop-out warning: seven Teams windows (four apps popped out) showed no 'Multiple windows may affect performance' warning for OST Test 2, so OST shows none.
- App bar drag to reorder; the taskbar sums the app bar's badges (Chat, Activity, Teams' @mentions and followed threads).
- Open application in background: Auto-start's entry passes --autostart and OST then stays in the tray once signed in.

Follow-up (2026-12-11):
- AC #2: Teams 26304's offline banner (react-web-client-on-pre-warm-jobs, xs()): on the network state going Offline it shows framework offline_banner_messagev2 ("Something went wrong while connecting to Teams. Reconnect to keep the conversation going. For more options, visit our connectivity page", the link from connectivityPageUrl) unless disableOfflineBanner_v2 (unset in config-prod), and dismisses it when back online; there is no Reconnecting state, so the AC now says what Teams does. OST shows that text with its Help article as the connectivity page (#350's NetworkManager watcher). Live (--offline-banner-test, testpc1): offline -> the banner, 36 px; online -> gone.
- AC #7: drag to reorder: live (--rail-reorder-test): dropping Activity on Chat moved it after Chat, the 2 px indicator over the target, and dropping it back restored the order. The taskbar count adds the Teams app's badge (its @mentions and followed threads) since #350. The pop-out warning: its string is in Teams 26304's locale (k2yzbph67, "Opening another app in a separate window may slow down your system's performance. Would you like to proceed?", among the app bar's strings) but no code path or setting that shows it was found in the bundles, and Teams didn't show it with 7 pop-outs open: left open for that item only.

Close-out (2026-12-12): the pop-out warning is Teams' string with no code path in Teams 26304's bundles and it didn't show with seven Teams windows open, so OST showing none is the match (coordinator's ruling); AC #7 checked with that evidence and the drag-to-reorder and taskbar-count results above.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
App shell leftovers matched to Teams 26304 (measured on testpc2).

Changes:
- Keyboard: Ctrl+L, Ctrl+M, Ctrl+F6 / Ctrl+Shift+F6 in Teams' section order, Alt+/ for Keyboard shortcuts, Ctrl+Alt+Enter / Ctrl+Shift+Enter for the pane divider, Ctrl+Alt+Shift+1 logs; F11 stays a meeting-window key, as Teams. The shortcuts dialog lists Teams' General / Navigation / Debug rows.
- Offline banner: Teams' offline_banner_messagev2 text with the connectivity page while NetworkManager says offline, cleared on reconnect (no Reconnecting state, as Teams).
- App bar: the title-bar collapse toggle with its badge and Customize app bar; drag to reorder with the drop indicator; the taskbar count sums Chat, Activity and the Teams app's @mentions and followed threads.
- Update and restart OST in ··· when a newer binary replaced the running one; Pin on top keeps the size and shows Unpin window; Open application in background starts in the tray.
- No pop-out performance warning: Teams 26304 never shows it.

Tests: --shell-keys-test, --offline-banner-test, --rail-reorder-test (harness), the launcher badge unit tests; live checks on testpc1/testpc2 noted above.
<!-- SECTION:FINAL_SUMMARY:END -->
