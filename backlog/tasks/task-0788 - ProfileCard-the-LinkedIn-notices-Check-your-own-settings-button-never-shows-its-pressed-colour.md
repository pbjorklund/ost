---
id: TASK-0788
title: >-
  Primary buttons that never show their pressed fill: the LinkedIn notice's
  Check your own settings and the app dialog's Open
status: Done
assignee:
  - '@claude'
created_date: '2026-12-13T22:23:00Z'
updated_date: '2026-12-14T02:33:00Z'
labels:
  - qml
  - bug
dependencies: []
references:
  - desktop/qml/ProfileCard.qml
  - desktop/qml/ContextlessDialog.qml
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ProfileCard.qml's Check your own settings button (the LinkedIn tab's notice) colours itself with setHover.pressed, but setHover is a HoverHandler, which has no pressed property: the read is undefined, so the button never takes its pressed fill while it is held. ContextlessDialog.qml's Open button (an app with a personal place) reads openHover.pressed, a property declared false and never set: the same. Found by qmllint (missing-property) during TASK-0782.

Measured in Teams web (Chrome 159, OST Test 6, 2026-12-13) on the notice's button itself (OST Test 4's card, LinkedIn tab): at rest #5B5FC7 light, #4F52B2 dark, #FFFFFF in High contrast (BrandBackground); hovered #4F52B2, #5B5FC7, #1AEBFF (BrandBackgroundHover); held #383966 in light and dark, #1AEBFF in High contrast (BrandBackgroundPressed); its text white, black in High contrast. OST had the held fill as #444791 (#3D3E78 dark in the dialog), and the notice's button at rest in BrandForeground1 (#7F85F5 dark, #1AEBFF in High contrast) rather than BrandBackground.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The button shows the pressed fill while it is held, as Teams desktop draws its primary buttons pressed (checked against Teams)
- [x] #2 A test covers the pressed, hovered and normal fills
- [x] #3 The notice's button at rest and hovered takes Teams' fills in light, dark and High contrast (checked against Teams)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Colour each button from its TapHandler's pressed (the state the pointer press really sets), not a HoverHandler property that never changes.
2. Take the fills measured in Teams web on the notice's button: BrandBackground at rest, BrandBackgroundHover hovered, #383966 held (light and dark), #1AEBFF in High contrast.
3. Qt Quick Tests with real mouse events for rest, hovered, held and released, in light, dark and High contrast; red drill against the old code.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Live in OST (harness build under WSLg on testpc1, OST Test 6's own card, LinkedIn tab, 2026-12-14 01:06-01:13 UTC), the real Windows pointer (testinfra/wslpoint.sh) at rest, hovered and held, the button's fill sampled from each capture:
  - main, light: #5B5FC7, #4F52B2, #4F52B2 (no pressed state); dark: #7F85F5, #5B5FC7, #5B5FC7.
  - fixed, light: #5B5FC7, #4F52B2, #383966; dark: #4F52B2, #5B5FC7, #383966 (Teams' fills).
- The held fill reads Theme.brandPressed (TASK-0791, #548).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The LinkedIn notice's "Check your own settings" (ProfileCard) and the app dialog's Open (ContextlessDialog) show Teams' held fill: they read their TapHandler's pressed (a HoverHandler has none; the dialog's was a property never set) and Theme.brandPressed (#383966 light and dark, #1AEBFF High contrast). The notice's button at rest is BrandBackground (brandFill), as Teams draws it, not BrandForeground1.

Checked against Teams web on the notice's button itself (light, dark, High contrast) and live in OST with the real pointer (before and after, light and dark).

Tests: tst_profile_card_settings.qml and tst_contextless_open_button.qml (real mouse events; red on main); brand_pressed.test.mjs lists both buttons. qmllint: ProfileCard missing-property 8 to 7.
<!-- SECTION:FINAL_SUMMARY:END -->
