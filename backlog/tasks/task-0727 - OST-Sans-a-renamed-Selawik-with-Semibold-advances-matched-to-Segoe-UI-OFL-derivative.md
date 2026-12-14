---
id: TASK-0727
title: >-
  OST Sans: a renamed Selawik with Semibold advances matched to Segoe UI (OFL
  derivative)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T02:21:00Z'
updated_date: '2026-12-13T21:26:00Z'
labels:
  - desktop
  - fonts
  - licensing
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0724, which measured OST's Selawik against Segoe UI as Teams desktop 26334 lays it out, over 1,200 of the app's strings. Regular and Bold match to 0.1 %. Selawik Semibold runs 1.6-1.9 % wide: a 2.25-2.7 px mean gap per string at 12-16 px, up to 14 px on long strings. The coordinator approved fixing it once, at the font, as a renamed derivative.

The work:
- Build "OST Sans" from the upstream Selawik files, pinned by hash, with a reproducible fontTools step under tools/fonts.
  - All five files get the new family name. "Selawik" is a Reserved Font Name under the OFL, so it mustn't appear in the names.
  - The name table's copyright, licence and description follow the OFL: the original copyright notices kept, ours added for the modification.
  - In the Semibold file, the advance widths are scaled by 1/1.0165; the outlines stay untouched. Every other file keeps its upstream advances byte for byte.
- Ship the OFL text and a FONTLOG (what changed, how it's built).
- Update the licence inventory (BUNDLED-LIBRARIES or its equivalent), the SBOM component and the REUSE/SPDX data for the font files.
- Point Theme.font, Main.qml's FontLoaders and native.cpp at OST Sans. Segoe UI is still used where the machine has it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/fonts builds OST Sans reproducibly from upstream Selawik files pinned by SHA-256; all five files are named OST Sans, with the OFL copyright, licence and description fields and our modification notice
- [x] #2 Semibold's advance widths are scaled by 1/1.0165 with the outlines untouched; a test checks the sampled strings' widths against Segoe UI's (from TASK-0724) and that the other files' advances are byte-identical to upstream
- [x] #3 The OFL text and a FONTLOG ship with the fonts; the licence inventory, the SBOM component and the REUSE/SPDX data cover them
- [x] #4 OST uses OST Sans where Segoe UI isn't installed; the AppImage's start-up is measured before and after and shows no cost
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Built with tools/fonts/build_ost_sans.py (fontTools 4.60.1, pinned by hash). The inputs are Selawik 1.01's five files, moved to tools/fonts/upstream and pinned by SHA-256. The outputs are byte-identical across builds (tools/fonts/ost-sans.sha256). Each file shrank from 44 KB to 38 KB, mostly from dropping the DSIG table.
- Names: OST Sans / OSTSans-* (IDs 1, 3, 4, 6, 16); ID 0 keeps Microsoft's notice and adds ours; ID 5 adds "OST Sans 1.0"; ID 10 describes the change; ID 7 (the trademark notice) and DSIG are dropped; IDs 13 and 14 (the OFL) are unchanged. Upstream's Semilight has usWeightClass 300, the same as Light; that's kept as it is.
- tools/fonts/test_ost_sans.py (standard library only; lint.sh py runs it):
  - the shipped files match the manifest, and the upstream files match their pins;
  - Regular, Bold, Semilight and Light keep upstream's hmtx and glyf byte for byte;
  - Semibold keeps glyf and GPOS, with advances equal to round(upstream / 1.0165);
  - no name outside the notices says Selawik;
  - over the 1,200 sampled strings (testdata, Teams 26334's Segoe UI widths), OST Sans Semibold's ratio is 1.0002 at 12, 14 and 16 px, with a 0.32-0.42 px mean difference. Red drill: the unscaled Selawik Semibold gives 1.0167 and 2.0-2.7 px, and fails.
- Licensing: desktop/assets/fonts has OFL.txt (both copyright lines, then the OFL text), FONTLOG.txt and SPDX .license sidecars (also on the upstream inputs). NOTICE.md and THIRD-PARTY-NOTICES.md are updated; the assets section was regenerated with the generator's own assets_section(), and the rest of the file is unchanged. The bundled-libraries SBOM gets a font:ost-sans@1.0 component: OFL-1.1, the five files' SHA-256, and Selawik 1.01 as its pedigree ancestor with its hashes. Its test is updated.
- Cost: on testpc2 WSL (Qt 6.10.2, offscreen, 3 runs of 6 alternating loads each), loading the four FontLoader files takes 0-2 ms for either family, and 200 text layouts take 10-11 ms for both. The files are smaller.
- AC #4 stays open: there's no AppImage build in the agent tooling (ghbuild builds harness, clippy and example only), so the AppImage start-up itself still needs measuring, on a release build or with build-appimage.sh on a build box.

- AC #4, start-up (linuxlt, 2026-12-13 21:24-21:26 UTC, in its slot; Randy's keyboard and touchpad interrupts watched, no input during the run):
  - A = main ebee4abc, B = this branch 21654e92: each a release build with the test-harness feature (wslbuild, testpc2, Ubuntu 26.04's FFmpeg 8.0.1 and Qt 6.10.2), put in its own release dry run's extracted AppImage (A: run 48920619879, B: run 48920622760) and run on that AppImage's libraries (LD_LIBRARY_PATH): FFmpeg sonames all in the AppImage, its Qt 6.10.2; only OpenSSL from the system, as the AppImage ships.
  - Cold: before every start, all 1736 files of both extracted trees and each build's QML cache had their pages dropped (posix_fadvise DONTNEED, no sudo; 0 bytes cached at each start); fresh home, own QML cache per build (filled by one untimed start each), xcb on a private Xvfb (the AppImage ships no offscreen plugin), --perf-test --perf-startup, t0 from the launcher's clock in ms.
  - 7 alternating starts each, all exit 0. Medians (p90, sd) in ms: qml_ready A 918 (946, 19.8), B 907 (921, 8.6); first frame A 1415 (1448, 18.7), B 1398 (1415, 9.6). B is 11 and 17 ms faster, inside the spread: the font change costs nothing at start-up.
  - The binaries, the extracted trees and the scratch folder on linuxlt are removed; build/ostsans-a-main, build/ostsans-b-pr446, wip/ost-ostsans-a and wip/ost-ostsans-b are deleted.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
OST now draws its text in OST Sans, a derivative of Selawik whose Semibold advance widths are scaled to Segoe UI's, where Segoe UI isn't installed. Semibold labels (tabs, names, headings) were 1.6-1.9 % wider than Teams'; Regular and Bold already matched within 0.1 %.

- tools/fonts/build_ost_sans.py rebuilds the five files from the upstream Selawik files, which are pinned by SHA-256 (fontTools pinned with hashes). It renames the family (the OFL's Reserved Font Name), keeps the original copyright and adds ours, and leaves Regular, Bold, Semilight and Light unchanged except for their names.
- Licensing: OFL.txt, FONTLOG.txt, SPDX sidecars, NOTICE.md, THIRD-PARTY-NOTICES and an SBOM component (font:ost-sans 1.0 with Selawik as its pedigree).
- tools/fonts/test_ost_sans.py checks the upstream pins and the manifest, that the unchanged files are byte-identical in outlines and advances, the Semibold scaling, the names, and the widths against sampled Segoe UI widths. It runs in lint.sh py.
- AppImage start-up, A/B on linuxlt (7 alternating cold starts each, release builds on each dry run's AppImage): qml_ready median 918 ms against 907 ms, first frame 1415 ms against 1398 ms. The difference is within the spread, so there is no cost.
<!-- SECTION:FINAL_SUMMARY:END -->
