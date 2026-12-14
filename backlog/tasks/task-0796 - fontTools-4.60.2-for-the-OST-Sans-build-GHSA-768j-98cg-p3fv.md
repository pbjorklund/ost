---
id: TASK-0796
title: fontTools 4.60.2 for the OST Sans build (GHSA-768j-98cg-p3fv)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-14T00:29:00Z'
updated_date: '2026-12-14T00:30:00Z'
labels:
  - security
  - dependencies
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Dependabot alert 1: fontTools 4.33.0 to 4.60.1 can write arbitrary files and inject XML through fontTools.varLib (designspace processing), fixed in 4.60.2. tools/fonts/requirements.txt pins 4.60.1 for build_ost_sans.py. The build script does not use varLib and reads only the repository's own fonts, so it was not exploitable here; the pin moves anyway so the alert closes and a later use of varLib is safe.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 tools/fonts/requirements.txt pins fonttools 4.60.2 with the hashes of its sdist and the cp313 manylinux wheel from PyPI
- [x] #2 build_ost_sans.py with 4.60.2 rebuilds OST Sans byte-identical to tools/fonts/ost-sans.sha256 and test_ost_sans.py passes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- requirements.txt pins fonttools 4.60.2: the sdist d29552e6… and the cp313 manylinux x86_64 wheel 6b9288fc… (PyPI), as the old pin listed 4.60.1's sdist and cp313 wheel.
- build_ost_sans.py with 4.60.2 (installed with --require-hashes, Python 3.14 from the sdist) rebuilt all five OSTSans-*.ttf byte-identical to tools/fonts/ost-sans.sha256 (git status clean apart from requirements.txt); test_ost_sans.py passes.
- build_ost_sans.py imports only fontTools.ttLib (no varLib), and reads only the repository's pinned upstream files, so 4.60.1 wasn't exploitable here.
- AC 3 (the alert closed) follows when this merges.

- (Dependabot closes alert 1 itself once this is on main.)
<!-- SECTION:NOTES:END -->
