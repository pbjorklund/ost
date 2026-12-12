---
id: TASK-0672
title: >-
  High contrast: search suggestion text invisible; results tab pills without
  borders
status: Done
assignee:
  - '@claude'
created_date: '2026-12-11T23:55:00Z'
updated_date: '2026-12-12T01:36:00Z'
labels:
  - parity
  - desktop
  - search
  - accessibility
  - polish
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
In High contrast, OST's typed search suggestions (Ctrl+E, type 'OST') draw only the avatars and icons: every row's name, the match and the sub-line are invisible, and the 'Recent messages' rows are blank. Teams draws them white (#FFFFFF) with the match bold, the selected row in #1AEBFF. On the results page Teams' tab pills have a 1 px white border (All: #1AEBFF fill, black text); OST's have none.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In High contrast every suggestion row's text (name, match, sub-line, group headers) is visible in Teams' colours
- [x] #2 The results page's tab pills and filter buttons have Teams' High contrast borders and selected fill
- [x] #3 Checked side by side with Teams desktop in High contrast
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Cause: each suggestion row's text asked Theme.onFill() about the row Item, which has no colour. Qt.color(undefined) threw, so the binding failed and the text kept its default black on the black popup. Outside High contrast onFill() returns early, which is why only High contrast broke.
- Fix: onFill() skips items without a colour, and every row asks its RowFill: white normally, black on the cyan hover, as in Teams.
- The results page's resting tab pills get Teams' white edge in High contrast (Teams: 1 px white border; All filled #1AEBFF with black text).
- Live on testpc1 (OST test1, High contrast), compared with Teams desktop 26304 in High contrast: the "OST" suggestions (names, matches, sub-lines, Recent messages) are white, the hovered row is cyan with black text, and the results tabs have white edges.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
In High contrast the typed search suggestions are readable again, and the results tab pills have Teams' white edge.

Cause: rows passed a colourless Item to Theme.onFill(); Qt.color(undefined) threw and left the text black on black. onFill() now skips colourless items (this protects every caller), and the suggestion rows pass their RowFill.

Changes: desktop/qml/Theme.qml, SearchSuggest.qml, SearchView.qml.

Checks: live on testpc1 in High contrast against Teams desktop; qmllint shows no new findings; qmllint_pr_check passes.
<!-- SECTION:FINAL_SUMMARY:END -->
