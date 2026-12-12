---
id: TASK-0667
title: >-
  Start-up: drop QQmlApplicationEngine's file selector (QML type loading checks
  every URL for +selector variants)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-10T15:18:00Z'
updated_date: '2026-12-11T16:50:00Z'
labels:
  - performance
dependencies: []
references:
  - desktop/src/native.cpp
  - desktop/src/main.rs
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
QQmlApplicationEngine installs a QQmlFileSelector. Its URL interceptor runs every URL the QML type loader resolves through QFileSelector, which probes the resources for "+<selector>/" variants (QResource::isValid). OST has no +selector folders, so the probing buys nothing.

The TASK-0654 profile on linuxlt (perf, DWARF call graphs of the QQmlThread type loader) put it at 5% of all start-up samples under Qt 6.12. Setting QT_NO_BUILTIN_SELECTORS=1 moved qml_ready from 1276 to 1178 ms and the chat list from 1734 to 1600 ms (medians of 7 alternating cold launches). Qt 6.10 pays a smaller share of the same cost.

Removing the interceptor in C++ right after the engine is created gives the gain to every package format (.deb, .rpm, Flatpak and AppImage) on any Qt.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 OST deletes QQmlApplicationEngine's QQmlFileSelector after creating the engine and before anything loads; the engine's URL interceptors drop by one and a warning is logged if Qt ever stops making one
- [x] #2 The development QML-folder interceptor (OST_QML_DIR) and the net guard still work
- [x] #3 On linuxlt (quiet window, alternating cold launches, the distro Qt 6.10), qml_ready, first frame and chat list are at or below main's, and they are measured on Qt 6.12 as well
- [x] #4 Every surface still loads: the test-harness smoke suites pass
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Delete QQmlApplicationEngine's QQmlFileSelector (its destructor removes its URL interceptor) right after the engine is made; warn if none.
2. Release builds of main and this branch against Ubuntu's Qt 6.10 and against Qt 6.12 (wslbuild, testpc).
3. linuxlt 17:35-18:20: alternating cold launches, qml_ready / first_frame / chatlist; profile the loader thread.
4. Smoke suites; PR.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- v1 deleted nothing: QQmlApplicationEngine makes its QQmlFileSelector on its first load (ensureInitialized in startLoad, 6.10.2 to 6.12.1); the 17:55 linuxlt A/B logged the warning and measured main = fix.
- v2 loads one QtObject (deleted) to have the selector made, then deletes it. Reproducer (build/qml-loadtime, Qt's official binaries, 25 alternating launches): interceptors removed 1 on 6.10.2 and 6.12.1; load 141.9 -> 136.3 ms (6.10.2), 179.7 -> 140.9 ms (6.12.1). 6.12.1 hands the interceptors 2118 QML URLs for 301 files (6.10.2: 307).

- linuxlt 2026-12-11 (9 alternating cold launches, spatest, medians qml_ready/first_frame/chat list ms): main-610 1447/1880/1996, fix-610 1439/1870/1983, main-612 1520/1925/2039, fix-612 1376/1774/1891. No "selector not removed" warning.
- OST_QML_DIR: a marked disk copy of the QML loaded and reached the chat list (same as main). Net guard: CI --net-guard-test green.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST drops QQmlApplicationEngine's file selector at start-up. That brings Qt 6.12's QML loading back to (and below) Qt 6.10's, and it changes nothing on Qt 6.10.

Why: QQmlApplicationEngine installs a QQmlFileSelector, whose URL interceptor sends every URL the type loader resolves through QFileSelector (QResource::isValid probes for "+selector" variants). OST has none. Qt 6.12's type loader asks the interceptors about each QML file about 7 times (2118 URLs for 301 files; 6.10.2: 307), which made QML loading 27% slower than on 6.10.

Changes:
- native.cpp ost_drop_file_selector(). The engine makes its selector on its first load, so OST loads one QtObject (deleted) and then deletes the selector; the selector's destructor removes the interceptor. It runs after the net guard and before OST's QML, and warns if no interceptor was removed.
- main.rs calls it.

Measured:
- Reproducer (build/qml-loadtime, Qt's official binaries): 6.10.2 141.9 -> 136.3 ms, 6.12.1 179.7 -> 140.9 ms.
- OST on linuxlt, medians of 9 cold launches (qml_ready/first_frame/chat list, ms): Qt 6.12 1520/1925/2039 -> 1376/1774/1891 (main on Qt 6.10: 1447/1880/1996); Qt 6.10 1447/1880/1996 -> 1439/1870/1983.

Tests: CI including --net-guard-test; OST_QML_DIR run on linuxlt.

Follow-up: the QTBUG draft (ost-remaining/qtbug-task0654-report.md) for Randy to file.
<!-- SECTION:FINAL_SUMMARY:END -->
