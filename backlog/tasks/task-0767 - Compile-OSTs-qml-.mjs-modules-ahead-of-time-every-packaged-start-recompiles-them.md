---
id: TASK-0767
title: >-
  Compile OST's qml/*.mjs modules ahead of time (every packaged start recompiles
  them)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T10:39:00Z'
updated_date: '2026-12-13T18:09:00Z'
labels:
  - performance
  - qml
dependencies: []
references:
  - desktop/build.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
OST's JavaScript modules (qml/*.mjs) are added to the binary as plain resources, so Qt compiles every one from source at run time. Released packages build their resources without time stamps (rcc format 1), so Qt never even caches the result: every start of the AppImage, .deb, .rpm or tarball parses and compiles all of them again. qt-build-utils already runs qmlcachegen over the QML module's files and registers the compiled units; the .mjs modules can go through the same path (they're lowercase, so they don't become QML types in qmldir).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every qml/*.mjs module is compiled by qmlcachegen into the binary and loaded from there (no 'No pre-compiled unit found' for any .mjs in a qt.qml.diskcache log of a start)
- [x] #2 A test or build check fails if an .mjs module is shipped without its compiled unit
- [x] #3 Cold and warm start-up of the AppImage's library stack (qml_ready, first frame, chat list), measured on linuxlt against main, alternating, is at or below main's
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- qt-build-utils 0.10 runs qmlcachegen over every file in the QML module and registers the units in its loader; qmldir lists only files whose names start uppercase, so the lowercase .mjs modules join the module without becoming types. build.rs now adds qml/*.mjs to the module (same qrc paths as before) and fails if a module's qmlcachegen unit (<OUT_DIR>/qmlcachegen/com/ost/desktop/<name>.mjs.cpp) is missing; it also refuses an .mjs whose name starts uppercase.
- Checked on testpc (release test-harness builds against Ubuntu's Qt 6.10, headless, qt.qml.diskcache logging): main (9845822a5) tried the disk cache for 29 .mjs modules at start (each compiled from source); this branch: 0, with 31 .mjs units compiled in. One headless start each: qml_ready 965 ms (main) vs 728 ms (this branch); the linuxlt A/B (cold and warm, AppImage stack, alternating) is still to run.

- linuxlt, 2026-12-13 17:52–18:03 UTC, main's dry-run AppImage library stack (Qt 6.10.2, FFmpeg 8.1.4) with each release test-harness binary swapped in, each build with its own XDG_CACHE_HOME, test1 account (447 chats), rounds alternating A/B/C. A = main 9845822a5 run as a package is (its QML cache emptied before each start: packaged builds never save the .mjs units), B = this branch, C = main + #488. Cold = the stack's, binaries' and caches' pages evicted per file (fadvise DONTNEED, no root). Medians of 7 starts, ms from launch:
  - cold qml_ready / first frame / chat list: A 823 / 1116 / 1538, B 782 / 1082 / 1501 (-41 / -34 / -37)
  - warm: A 536 / 792 / 1229, B 483 / 749 / 1175 (-53 / -43 / -54); A with its dev-build disk cache 485 / 751 / 1183, so the compiled-in units start as fast as cached ones
  - A compiled 28 .mjs modules from source at every start; B none.
- 6 of the 52 starts (A and B alike, none of C) had all their marks shifted early by 0.2–0.8 s, two to impossible negative times. Cause: the runner took --perf-t0 from `date +%s%3N`, and linuxlt's uutils date drops %N's leading zeros (`date +%N:%3N` printed `009566206:956`), so a launch in the first tenth of a second was timed from up to 0.9 s too late. docs/perf/benchmarks.md now lists it under Rules (Launch time), with these results. Leaving them out only widens B's lead: A's warm medians rise by 7 / 20 / 13 ms, every other median moves by 5 ms or less.
<!-- SECTION:NOTES:END -->
