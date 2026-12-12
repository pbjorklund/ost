---
id: TASK-0627
title: 'Call window multitasking as Teams: floating-window prompt and Notes pop-out'
status: In Progress
assignee:
  - '@meetx'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-10T06:04:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §11 L899-L900; calls.md §22): after the meeting window is minimized 4 times Teams asks "Don't need the floating window?" (leading to Settings ▸ Accessibility's "Hide Call Monitor when minimizing meeting window"). Chat and Notes can be popped out into their own windows.
Gap items: docs/parity/gaps-calls-meetings.md §13 (2 items).
Built so far: the Hide Call Monitor setting (desktop/qml/AccessibilityPane.qml:155, CallWindow.qml:4643) and the meeting chat's "Open in new window" (CallWindow.qml:958).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The fourth minimize shows Teams' "Don't need the floating window?" prompt with its actions, checked side by side with Teams desktop
- [x] #2 Notes pops out into its own window if Teams desktop offers it (recorded either way)
- [x] #3 The minimize count that triggers the prompt is kept across calls and reset as Teams does, with a unit test
- [x] #4 While you present, the call window minimizes into the compact view with your share preview and video (1:1 calls too) and comes back when the share stops
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- PR #336: the call monitor's Minimize clicks (enableCallMonitorNotShownOnMinimize, not while sharing, lightweight / horizontal gallery) count per account in desktop.json's callMonitorMinimizeClickCount (Teams' clientPreferences key); the 4th (callMonitorMinimizeSuggestionThreshold) shows the floating UFD "Don't need the floating window?" (Stack glyph, text, primary Hide window with StackOff, Close), centred 70 px down; then the count is set handled (threshold + 1). src/calling/call_monitor.rs has the rules and tests.
- Notes pop-out (enableMeetingNotesPopoutContent, desktop only): Teams desktop 26334 (testpc1) side by side: the notes' More menu ends with a divider and "Open in new window"; the window "Notes | <meeting>" opens over the pane at its size, its menu without the item. OST matches; it pops out only once the notes exist.
- Live (testpc1 WSL, test3): the 4th Minimize click showed the prompt; the pop-out showed the meeting's notes page. Not yet: the UFD side by side on Teams desktop (needs 4 clicks on Teams' own call monitor) and AC #4 (presenting into the compact view).

- AC #4 (presenting): Teams desktop 26334 on testpc1 (2026-12-10, sharing a test pattern window in a Meet now) minimized the meeting window into the gallery call monitor (data-cm-mode gallery, 190 x 285: duration, Minimize / Show only active speaker / Maximize, Mic / Camera / Stop sharing / People, share preview 184 x 103 over your video 180 x 99) and brought the window back when sharing stopped. The minimize rule is the share tray's Ya (call_monitor::minimize_on_share, ECS read live); the preview is the outgoing share (frame "myshare").

- Live (testpc1 WSL, ost-test1, solo Meet now): with sharing set through the harness (WSLg has no screencast portal), shareMinimizes said minimize (a window) and the compact view showed in its gallery form, 190 x 285, matching Teams' layout; the preview frame comes from the screen sender.
<!-- SECTION:NOTES:END -->
