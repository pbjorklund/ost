---
id: TASK-0705
title: 'High contrast: the Seen eye under your newest message in white, as Teams 26304'
status: To Do
assignee: []
created_date: '2026-12-12T00:08:00Z'
labels:
  - parity
  - desktop
  - chat
  - accessibility
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Gold-polish audit, 2026-12-11: Teams desktop 26304 on testpc2 (OST Test 2) and OST (main + #354), High contrast theme, chat "OST Test 3" (your newest message read by the other person).

Teams: the read receipt's eye under your newest message is white (#FFFFFF) on black.
OST today: it is cyan (#1AEBFF, the High contrast selected/link colour).

Built so far: TASK-0143 (High contrast theme), TASK-0616 (receipt icon size).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In High contrast the Seen (and Sent) receipt icons are drawn as Teams' (white), checked side by side with Teams desktop 26304 on testpc2
- [ ] #2 Light and Dark are unchanged
<!-- AC:END -->
