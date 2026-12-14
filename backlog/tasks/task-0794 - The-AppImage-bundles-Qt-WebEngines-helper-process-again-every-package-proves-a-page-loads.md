---
id: TASK-0794
title: >-
  The AppImage bundles Qt WebEngine's helper process again; every package proves
  a page loads
status: Done
assignee:
  - '@claude'
created_date: '2026-12-13T23:16:00Z'
updated_date: '2026-12-14T02:31:00Z'
labels:
  - packaging
  - bug
  - qtwebengine
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Since 4ebd49da5 (TASK-0492, #339: Qt WebEngine loaded when a web page is first shown) ost-desktop no longer links libQt6WebEngineCore. linuxdeploy-plugin-qt deploys QtWebEngineProcess, its .pak resources, icudtl.dat and the locales only for a binary that links WebEngineCore, and build-appimage.sh's EXTRA_QT_MODULES named webenginequick but never webenginecore. So every AppImage built from main since then (and the tarball and AUR ost-bin made from it) aborts at its first web page (sign-in, the silent renewal, web apps, Immersive Reader): "could not find Qt WebEngine Process". v0.5.0 (2026-12-07) predates it. Found by the PR B web-app A/B on linuxlt (2026-12-13).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 build-appimage.sh deploys Qt WebEngine's helper, resources and locales (EXTRA_QT_MODULES has webenginecore)
- [x] #2 build-appimage.sh fails unless the AppDir has QtWebEngineProcess, every resource Qt WebEngine installs (but the dev tools' .pak) and the locales
- [x] #3 ost-desktop --check-web loads a local page in Qt WebEngine offscreen, runs script in it and exits 0, or exits non-zero on a failure, an abort or a timeout
- [x] #4 The built AppImage, the installed .deb and .rpm and the Flatpak each pass --check-web in CI
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. build-appimage.sh: name webenginecore in EXTRA_QT_MODULES so linuxdeploy-plugin-qt deploys QtWebEngineProcess, its resources and locales.
2. build-appimage.sh: fail unless the AppDir has QtWebEngineProcess, every resource Qt's WebEngine installs (but DevTools) and every locale.
3. ost-desktop --check-web (release builds too): src/check_web.qml loads a data: page in a WebEngineView, runs script, exits 0; load failure, renderer end, abort or 60 s timeout exit non-zero.
4. Run --check-web on the built AppImage (build-appimage.sh), in test-installed-app.sh (.deb, .rpm) and in release.yml's Flatpak test.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Proof on testpc1 (CI AppImages): main's fails the AppDir check (no QtWebEngineProcess, 0/4 resources, 0/53 locales) and --check-web aborts (exit 134, "could not find Qt WebEngine Process", with this branch's binary in main's AppImage); this branch's AppImage passes both (check-web: ok, QtWebEngine 6.10.2 / Chrome 134).
- Reproducible CI (faa480c29): check-web ok for the installed .deb and the built AppImage. Release dry run 49190965183 for the .rpm and the Flatpak.

- Release dry run 49190965183 on faa480c29 (success): --check-web ok in every package job: the Ubuntu 26.04 .deb and the AppImage (QtWebEngine 6.10.2, Chrome 134); the .debs for Debian testing and Ubuntu 26.10 and the ci job (6.11.2, Chrome 140); the .rpms for Fedora 45 and openSUSE Tumbleweed (6.140.0, Chrome 140); the Flatpak (6.11.3, Chrome 140).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The AppImage bundles Qt WebEngine's helper process again, and every package build proves it can show a page in Qt WebEngine.

Root cause: 4ebd49da5 (TASK-0492, #339) stopped linking Qt WebEngine; linuxdeploy-plugin-qt deploys QtWebEngineProcess, its resources and locales only for a binary that links WebEngineCore, and EXTRA_QT_MODULES never named webenginecore. Every AppImage built from main since then aborted at its first web page. v0.5.0 predates it.

Changes:
- build-appimage.sh names webenginecore, bundles the offscreen platform plugin, and fails unless the AppDir has QtWebEngineProcess, every resource this Qt's WebEngine installs (but DevTools) and every locale.
- ost-desktop --check-web (release builds too): a fixed data: page in a WebEngineView, script run in it, exit 0; a load failure, the renderer ending, an abort or 60 s exit non-zero.
- --check-web runs on the built AppImage (build-appimage.sh), the installed .deb and .rpm (test-installed-app.sh) and the Flatpak (release.yml).

Tests: proof on testpc1 (main's AppImage fails the AppDir check and aborts with exit 134; this one passes both); reproducible CI and release dry run 49190965183 with --check-web ok for every package.
<!-- SECTION:FINAL_SUMMARY:END -->
