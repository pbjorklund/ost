---
id: TASK-0666
title: 'QML: type the theme so ~17,000 bindings compile to C++ (start-up, any Qt)'
status: To Do
assignee: []
created_date: '2026-12-10T14:45:00Z'
labels:
  - performance
  - qml
dependencies: []
references:
  - desktop/qml/Theme.qml
  - desktop/qml/Main.qml
  - tools/ci/qml-aot-report.sh
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
About 17,000 of OST's QML bindings fall back to the JS engine instead of being compiled to C++ ahead of time, because the theme object they read is untyped. They are evaluated when objects are created, so start-up pays for them on every Qt version.

How it was measured (TASK-0654, option 1):
- A GitHub-runner job (tools/ci/qml-aot-report.sh on branch build/qml-aot-612, run 48547679389) built ost-desktop at abfe2079 against Qt 6.10.2 and Qt 6.12.1.
- It ran qmllint --compiler warning (qmlcachegen's own reasons) on every file in desktop/qml.
- Both versions report the same 37,3xx bindings and functions not compiled, out of about 117,000.

Of those, the theme accounts for at least 17,156, 46% of the uncompiled and 15% of all:
- 10,420 are "Cannot access value for name theme". `theme` is an id in Main.qml and CallWindow.qml that the other 300-plus files reach by unqualified context lookup, which qmlcachegen cannot type.
- 6,736 are "Cannot load property <token> from QVariant", where <token> is one of Theme.qml's tokens: font 2,302, surface 591, textSecondary 545, textStrong 487, menuHover 375, brand 354, and so on. These come through untyped holders such as `property QtObject appTheme`. About 1,525 more "color: ... property text" loads are probably theme.text as well.

Expected gain: these bindings run when Main, TitleBar, ChatList, Conversation and the other start-up surfaces are created. That is the QML object-creation phase, where Qt 6.12 also spends its extra 130-160 ms (TASK-0654).
- An interpreted binding costs several times its compiled form, so the gain is expected in the start-up creation phase on both Qt 6.10 and 6.12. The size is not measured yet; it is estimated at tens of milliseconds.
- A prototype on Main, TitleBar and ChatList, measured with ost_bench, comes first and sizes it before the full change.

Scheduling: the change touches nearly every QML file (327 read theme). Run it as one coordinated change after the current parity wave drains, so it does not conflict with every open PR.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A prototype that types the theme in Main.qml, TitleBar.qml and ChatList.qml has its cold start to chat list and to interactive measured with ost_bench (alternating launches, linuxlt quiet window) against main, on the distro Qt 6.10 and on Qt 6.12, and the result is recorded here before the full change starts
- [ ] #2 qmllint --compiler warning reports no 'Cannot access value for name theme' and no 'Cannot load property <Theme token> from QVariant' in desktop/qml (tools/ci/qml-aot-report.sh's counts recorded before and after)
- [ ] #3 Cold start to chat list and to interactive, and idle PSS, are at or below main on both Qt 6.10 and Qt 6.12
- [ ] #4 Light, dark, classic, high-contrast and zoom changes still restyle every surface live, including call windows with their own theme (visual check of the main surfaces)
- [ ] #5 Landed as one change after the parity wave's open QML PRs have merged, coordinated so no open PR is left conflicting
<!-- AC:END -->
