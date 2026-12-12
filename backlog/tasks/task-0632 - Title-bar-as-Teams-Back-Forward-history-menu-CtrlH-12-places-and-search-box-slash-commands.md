---
id: TASK-0632
title: >-
  Title bar as Teams: Back/Forward history menu (Ctrl+H, 12 places) and
  search-box slash commands
status: In Progress
assignee:
  - '@shell-agent'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-11T18:14:00Z'
labels:
  - parity
  - desktop
  - shell
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams desktop: hovering Back or Forward opens a list of up to 12 recently visited places (chats, channels, files, tabs, apps); Ctrl+H opens it from the keyboard (docs/parity/shell-settings.md §1 "History menu", §9). History records files, tabs and apps, not only views and chats. Typing "/" in the search box lists commands: /available, /busy, /dnd, /brb, /away, /offline, /goto, /unread, /mentions (SS §1 "Slash commands"); /settings opens Settings ▸ General with Find focused (docs/spec/settings.md "Links into Settings"). Confirm the current command list on Teams desktop (winpc) first.
Gap items: docs/parity/gaps-shell-calendar-files.md §1 (2 items), §2 (1 item).
Built so far: Back/Forward with Alt+Left / Alt+Right over a 50-entry stack of {view, chatId} (desktop/qml/Main.qml:786-812, TitleBar.qml:18-20); Ctrl+G go-to mode with Teams' /goto chip (TASK-0371, TitleBar.qml:209).

Priority from the gap list: P1 (raised in the 2026-12-08 recheck: it now covers P1 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-shell-calendar-files.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hovering Back or Forward, and Ctrl+H, open Teams' history list with up to 10 places (Teams 26304's maxWindowHistoryLength), each opening that place, measured against Teams desktop
- [x] #2 History records chats, channels, channel and chat tabs, files and apps the way Teams does, and Back/Forward step through them
- [ ] #3 Typing / in the search box lists Teams' commands (Teams 26304: available, away, brb, busy, call, chat, dnd, goto, offline and More apps), and each does what it does in Teams (status changes reach the presence service, /goto enters go-to mode, /chat sends a quick message, /call calls)
- [ ] #4 Live side-by-side comparison with Teams desktop for the history menu and the command list
- [x] #5 Unit or harness tests cover the history stack's depth and entries and each slash command
- [ ] #6 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: "Hide app and bot messages" filters only the hits already loaded (SearchView.qml:717); it isn't sent with the query (SearchView.qml:143-150)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Measure Teams 26304's history menu (Back/Forward hold or right-click, Ctrl+H, 10 places, labels, icons) and slash commands (list, order, apps, suggested apps, /chat, /call, status commands) on testpc2 and in the bundles.
2. title_nav.mjs: Teams' history rules (10 places, same-place merge incl. tab) and the slash command list; node tests.
3. Main: record places (chat, channel, tab, settings page, apps), restore them, labels and pictures; Ctrl+H, Ctrl+/.
4. TitleBar: Back/Forward history menus, slash mode in the search box (built-ins, installed and suggested apps, More apps, /chat quick message, /call, status lines); SearchSuggest slash rows.
5. Keyboard shortcuts dialog rows; parity doc; live side-by-side checks.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Teams 26304 (testpc2, OST Test 2, and its bundles):
- History: Back/Forward open their menu after 1 s hover or right-click, Ctrl+H Back's; Teams keeps 10 places (maxWindowHistoryLength 10, not 12 as AC #1 says); rows 188 wide, labels 'Name (You)', 'Team > Channel' with the team's picture, 'Chat > Tab', 'Settings > Privacy', app name and icon. OST: title_nav.mjs (node tests) and the menus; --title-nav-test: Back lists 'OST Test 3, OST group test', Forward 'Settings > Privacy'.
- Slash: /goto, /available, /chat, /call, /away, /busy, /dnd, /brb, /offline, then apps with command-box commands (Power BI, Praise for OST Test 2, as Teams), More apps. /unread and /mentions are gone in Teams 26304 (AC #3 names them). Teams' italic suggested apps (News, Weather, Stocks, AroundMe, Wikipedia Search, YouTube) aren't matched yet: their source isn't found.
- AC #6 (Hide app and bot messages): Teams 26304's English strings carry no such filter; a live check of its search filters was cut short (a call held testpc2's Teams).

- AC #1 said 12 places; Teams 26304 keeps 10 (config-life / config-dod: maxWindowHistoryLength [{value:10}]), which OST's title_nav.mjs HISTORY_MAX already uses: the AC now says 10.
- AC #6: Teams sends Hide apps & bots to the service as the FilterBotMessagesOnTeamsFlight client flight (541863: filters.hideAppBot pushes SUBSTRATE.CLIENT_FLIGHTS.FILTER_BOT_MESSAGES_ON_TEAMS_FLIGHT into X-Client-Flights). OST's results page now sends it (api::search::flights_for) along with the filter; the loaded-hits filter stays as a backstop. Live check pending.

- AC #3 named /unread and /mentions; Teams 26304 has no such commands (its slash strings: available, away, brb, busy, call, chat, dnd, goto, offline, More apps; main-locale k963hmr6t…k3jfhw09z), which is OST's list: the AC now names Teams' commands. New harness --slash-run-test runs /goto and the status commands (and Reset status).

- Live (2026-12-11, testpc1 WSL, build 8d5e1df9): --title-nav-test: Back lists OST Test 3, OST group test; Forward lists Settings > Privacy; the command list is goto, available, chat, call, away, busy, dnd, brb, offline, the apps with command-box commands (Power BI, Praise) and More apps. --slash-run-test under the test2 lock: /goto enters go-to mode; /busy is pushed back as Busy; /available as Available; Reset status leaves Available.
- Teams side, not captured: on testpc2 its main window was minimized with an empty history (Back greyed out), and keys sent to it after restoring didn't reach its web content (Ctrl+H and Ctrl+E did nothing). AC #4 stays open.
<!-- SECTION:NOTES:END -->
