---
id: TASK-0687
title: >-
  Search box as Teams: centered on the window, pills that fit plus Expand
  filters, You in People, Send feedback footer
status: To Do
assignee: []
created_date: '2026-12-12T00:00:00Z'
labels:
  - parity
  - desktop
  - search
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams: the box is 417 x 32 at x 307.5 at rest and 468 wide at x 256.5 while focused or holding a query, centred on the window (centre 490 at 984). The empty-focus popup (468 wide) shows the scope pills that fit (Messages, Files, Channels, Group chats, Meetings) and an 'Expand filters' chevron (28 px at its end); People includes you ('OST Test 1 (You)'); the footer is 'Send feedback' (12 px #616161) with thumbs up/down. Typed: from:<person>, Messages, Files, Channels pills that fit, then the chevron.
OST: the box is 468 wide at x 138 (centre 372), all six pills with no chevron, People without you, and a 'Tip: Go right to a chat or channel (Ctrl+G)' footer.
Note: the title bar itself is TASK-0632's; coordinate the box position with that task's owner.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The search box is positioned and sized as Teams at rest, focused and with a query
- [ ] #2 The suggestion pills show the ones that fit and an Expand filters chevron that shows the rest, as Teams
- [ ] #3 People in the empty-focus popup include you as Teams; the footer is Teams' Send feedback with the thumbs
- [ ] #4 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
