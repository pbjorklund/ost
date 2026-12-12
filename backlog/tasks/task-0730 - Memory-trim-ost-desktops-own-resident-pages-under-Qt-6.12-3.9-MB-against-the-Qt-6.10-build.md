---
id: TASK-0730
title: >-
  Memory: trim ost-desktop's own resident pages under Qt 6.12 (+3.9 MB against
  the Qt 6.10 build)
status: To Do
assignee: []
created_date: '2026-12-12T03:49:00Z'
labels:
  - performance
  - memory
dependencies: []
references:
  - desktop/build.rs
  - desktop/packaging/build-appimage.sh
priority: low
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Built against Qt 6.12.1 (#432's AppImage), OST's own binary keeps about 3.9 MB more resident at idle than the same app code built against Qt 6.10 (mean of 3 x 10-min idle runs each on linuxlt, 2026-12-12, per-library smaps 9 minutes in: ost-desktop mapping 25.5 -> 29.4 MB PSS). The bundled Qt libraries are 3.6 MB lower and the heap/anon shift nets +1.5 MB, so the binary is the one attributable cost: Qt 6.12's headers and qmlcachegen output, not anything #432 bundles. Low priority, after #432 merges.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 ost-desktop's resident pages are split by section (.text, .rodata, .data.rel.ro, .data, relocations/GOT) for Qt 6.10 and Qt 6.12 builds of the same commit at idle (smaps per segment plus readelf section sizes), and the difference is attributed to code or tables
- [ ] #2 Where Qt 6.12's generated code or metatype/type-registration tables cause it, a change (qmlcachegen options, unused QML types or modules, relocation-heavy tables, link flags) is tried and measured; the outcome, kept or not, is recorded here
- [ ] #3 Any kept change leaves start-up and idle PSS/private/committed at or below the build without it (ost_bench, linuxlt quiet window, alternating runs)
<!-- AC:END -->
