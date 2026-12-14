---
id: TASK-0737
title: >-
  Packaging noise from CI: .deb pulls systemd-resolved, dpkg-shlibdeps
  diversions, pip cache, 'Run teams-cli login' in the desktop app
status: Done
assignee:
  - '@claude'
created_date: '2026-12-12T06:46:00Z'
updated_date: '2026-12-12T07:06:00Z'
labels:
  - packaging
  - ci
dependencies: []
references:
  - .github/workflows/ci.yml
  - desktop/packaging/build-deb.sh
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Main's CI run 48933917559 (d0ba4608) is green but its logs show four packaging problems: installing OST's .debs on Ubuntu 26.10 set up systemd-resolved (which tried to make /etc/resolv.conf a symlink); dpkg-shlibdeps warned 'diversions involved - output may be incorrect' four times while building the .debs; the lint job's pip couldn't use its cache (/github/home/.cache/pip not owned); and the packaged app's headless start, with no token at all, logged 'contacts: Token expired and no refresh token. Run teams-cli login.'
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Installing OST's .deb doesn't pull in systemd-resolved (or anything else that changes the machine's DNS setup); the dependency chain that did is found and OST's Depends/Recommends name only what OST uses
- [x] #2 dpkg-shlibdeps' 'diversions involved' warning is explained (which library lookup) and either gone or the computed Depends shown correct
- [x] #3 The lint job's pip uses its cache (HOME/PIP_CACHE_DIR owned by the job), with the same checks run
- [x] #4 The desktop app with no token says it isn't signed in (no 'expired', no 'Run teams-cli login'); with an expired one it says so without naming teams-cli; the TUI's and teams-cli's wording is unchanged
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- systemd-resolved: not from OST's Depends (an ubuntu:26.10 simulation of Depends alone installs no systemd). OST Recommends PipeWire, which depends on systemd (or systemd-standalone-sysusers), and gnome-keyring's D-Bus session (dbus-user-session -> libpam-systemd -> systemd); installing systemd fresh brings its own Recommends, systemd-resolved among them. With systemd already installed (any Debian/Ubuntu desktop), installing OST pulls no systemd-resolved (simulated, scratch run 48943645121). test-deb-install.sh now installs systemd first without its recommends, as a desktop has it, and fails if installing OST brings systemd-resolved.
- shlibdeps: both binaries need ld-linux-x86-64.so.2 beside libc.so.6; /lib64/ld-linux-x86-64.so.2 is diverted by libc6 itself (/usr-merge, *.usr-is-merged), and libc6 owns the loader; Depends already carry libc6 (>= 2.43) from libc.so.6. Explained in debian/rules.
- pip: the container's HOME isn't root's, and a fresh container has nothing cached (one wheel, about a second): pip runs with --no-cache-dir.
- Wording: teams_cli::api::client::use_desktop_wording(), set at the desktop app's start: no token -> "Not signed in.", expired without refresh -> "The sign-in has expired and can't be renewed. Sign in to OST again.", other hints "Sign in to OST again/first."; the TUI's and teams-cli's words unchanged (their tests pass on the same strings).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Removes four kinds of noise from the packaging CI logs, or explains them.

- The .deb install test models a desktop: systemd is installed first, without its recommendations. A fresh systemd install had brought systemd-resolved, which tried to take over the container's resolv.conf. The test now fails if installing OST pulls in systemd-resolved. OST's own Depends never did: the chain is OST Recommends PipeWire, which depends on systemd, and systemd recommends systemd-resolved. A machine that already runs systemd gets nothing more.
- dpkg-shlibdeps' "diversions involved" warning is libc6's own /usr-merge diversion of the dynamic loader. The Depends are right (libc6). This is documented in debian/rules.
- The lint job's pip runs with --no-cache-dir, so no warning; the cache could only ever have held one wheel.
- The desktop app words sign-in errors itself: "Not signed in." with no token at all, and an expired sign-in tells the user to sign in to OST again. teams-cli is never named. The TUI and teams-cli keep their wording.

Tests: a unit test of the wording; CI's .deb install on Ubuntu 26.10 with the new systemd-resolved check.
<!-- SECTION:FINAL_SUMMARY:END -->
