---
id: TASK-0766
title: >-
  QML disk cache keyed by the build's QML/JS content: a build never runs another
  build's cached code
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T10:35:00Z'
updated_date: '2026-12-12T10:38:00Z'
labels:
  - qml
  - reliability
dependencies: []
references:
  - desktop/build.rs
  - desktop/src/main.rs
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Qt keeps the units it compiles at run time (OST's qml/*.mjs modules, which aren't compiled ahead of time) in ~/.cache/OST/qmlcache, named by the file's qrc path and checked only by the resource's time stamp (Qt 6.10/6.12 CompilationUnit::verifyHeader: no content hash). Two builds whose resources carry the same time stamp share each other's compiled JavaScript: a build loaded another build's older html_attr.mjs (an empty event page). Package builds use rcc format 1 (no time stamps), so Qt never saves those units and released packages aren't affected; builds from a checkout (format 3, file times) are, and any packaging change that gives rcc time stamps would expose users.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The QML disk cache lives in a folder named by a hash of the shipped QML and JS sources (computed at build time), so a build only ever reads units compiled from its own sources; other builds' folders are removed
- [x] #2 A test fails when the compiled-in key doesn't match the sources on disk (build.rs not rerun) and when two different contents give the same key
- [x] #3 QML_DISK_CACHE_PATH set from outside is respected (test harness, measurements)
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Qt 6.10/6.12 (qtdeclarative src/qml/common/qv4compileddata.cpp): a unit compiled at run time is saved as <CacheLocation>/qmlcache/<sha1 of its qrc path>.mjsc and accepted when its V4 structure version and source time stamp match (verifyHeader); no content hash. OST's qml/*.mjs are plain qrc resources (not compiled ahead of time: the QML module takes .qml only), so they go through this path. The stamp is the resource's time (rcc format 2/3: the file's mtime, or SOURCE_DATE_EPOCH/QT_RCC_SOURCE_DATE_OVERRIDE when rcc sees them); a unit stamped 0 is never saved.
- Released packages: reproducible.sh makes rcc write format 1 (no stamps), so their .mjs units are never saved: not affected (each start compiles the .mjs from source). The AUR source build (cargo, format 3) stamps the release tarball's commit time: a new or older release has another stamp. Builds from a checkout share ~/.cache/OST/qmlcache and are exposed whenever two builds' stamps coincide; any packaging change that gave rcc stamps would expose users the same way.
- Fix: build.rs computes a key (FNV-1a over qml/**/*.qml|mjs|js, paths and contents; src/qml_cache_key.rs) as OST_QML_SOURCES_KEY; main sets QML_DISK_CACHE_PATH=<cache>/ost/qmlcache/<key> before Qt starts (unless set from outside) and removes the other key folders. Tests: the compiled-in key equals the key of the sources on disk; edits, renames and shifted bytes change it.

- Other builds' key folders are removed on a thread of their own a minute after start (remove_other_qml_caches, called just before the event loop), not before Qt starts; at start OST only creates its own folder and sets QML_DISK_CACHE_PATH. Start-up before/after to be measured in a linuxlt window (with the .mjs ahead-of-time follow-up).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
A build of OST now only reads QML units compiled from its own sources. That fixes one build running another build's cached JavaScript, such as an older html_attr.mjs that left the event page empty.

Why: Qt keeps the units it compiles at run time (OST's qml/*.mjs) in a shared cache. Each one is named by its qrc path and accepted on matching time stamps alone, with no content check. Released packages never save these units (rcc format 1 has no stamps), but builds from a checkout do and can collide.

Changes:
- desktop/src/qml_cache_key.rs: a stable key over qml/**/*.qml, *.mjs and *.js (paths and contents).
- build.rs compiles the key in as OST_QML_SOURCES_KEY.
- At start, before Qt, main points QML_DISK_CACHE_PATH at <cache>/ost/qmlcache/<key>, keeps any QML_DISK_CACHE_PATH set from outside, and removes other builds' key folders.

Tests: the compiled-in key matches the sources on disk; edits, renames and shifted bytes change it.
<!-- SECTION:FINAL_SUMMARY:END -->
