---
id: TASK-0680
title: >-
  Settings text and values as Teams 26304: App language value, language note,
  DND note, Editor spellcheck card
status: Done
assignee:
  - '@claude'
created_date: '2026-12-11T23:57:00Z'
updated_date: '2026-12-12T01:37:00Z'
labels:
  - parity
  - desktop
  - settings
  - polish
dependencies: []
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Audit 2026-12-11, Teams desktop 26304.1215 on testpc1 (ost-test1, window 984x780 CSS px, 100%) side by side with OST main cb00488d (OST_PROFILE=test1, same size) under WSLg; measurements from Teams' WebView2 over CDP (getBoundingClientRect, computed styles, matched CSS rules).
Teams 26304: the disabled App language dropdown shows the current language ('English (United States)') while Follow OS settings is on; the Language card's note is 'Restart Teams to apply language settings'; Privacy's DND sub-setting note is 'Turning this setting off will change your status to busy and let you receive calls and notifications.'; Editor spellcheck shows its text and Manage only.
OST: an empty App language box (search icon only), 'Please restart OST to apply language settings. Date time and time format settings are applied automatically.', '... receive calls, as well as urgent and priority contact notifications.', and the Editor card lists the language, Correct words while typing, Spelling and four checkboxes.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 App language shows the current language while disabled, as Teams
- [x] #2 The notes match Teams 26304's strings (with Teams' name where OST shows its own)
- [x] #3 The Editor spellcheck card shows what Teams 26304 shows (its rows only when Teams shows them)
- [x] #4 Checked side by side with Teams desktop
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams 26304 (testpc1, CDP dump):
  - App language shows the OS's language greyed while Follow OS settings is on.
  - The Language note is "Restart Teams to apply language and regional format settings".
  - The DND sub-setting note ends "...let you receive calls and notifications."
  - Editor spellcheck shows only its text and Manage while ost-test1 has no saved languages.
- OST:
  - App language falls back to opts.os.appLanguage.
  - Both notes use Teams' strings, with OST's name.
  - editorSettingsJson() gives `saved`, and the card lists only those languages. Editor still checks the app language when none are saved.
- Live on testpc1 (OST test1): App language reads "English (United States)" greyed, the notes match, and the Editor card shows text and Manage (`saved` = []).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Settings texts and values now match Teams 26304:
- App language shows the OS language while it follows the OS.
- The Language note reads "Restart OST to apply language and regional format settings".
- The do-not-disturb note says "receive calls and notifications".
- Editor spellcheck lists only the languages you saved; with none saved it is its text and Manage.

Changes: desktop/qml/SettingsView.qml, desktop/src/backend_settings.rs (editorSettingsJson `saved`).

Checks: live on testpc1 against Teams desktop; qmllint shows no new findings; qmllint_pr_check passes.
<!-- SECTION:FINAL_SUMMARY:END -->
