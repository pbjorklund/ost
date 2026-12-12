---
id: TASK-0677
title: >-
  Settings > Recognition as Teams 26304: sentence-case titles, Enroll voice and
  Start face capture, text inside the cards
status: To Do
assignee: []
created_date: '2026-12-11T23:56:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams 26304: 'Voice recognition' card (mic icon) with the consent text ('... When you click "Enroll voice", you are consenting ...', Learn more, Privacy policy) and an 'Enroll voice' button at the right; 'Face recognition' card with its text and 'Create my face profile now / Takes about 30 seconds.' plus a 'Start face capture' button.
OST: 'Voice Recognition' / 'Face Recognition', the older 'Start voice capture' text, no buttons, and the text runs past the card's right edge.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both cards have Teams' titles, texts and buttons at Teams' positions, and the buttons start the voice and face profile flows
- [ ] #2 The text wraps inside the cards at every window width
- [ ] #3 Checked side by side with Teams desktop in Light, Dark and High contrast
<!-- AC:END -->
