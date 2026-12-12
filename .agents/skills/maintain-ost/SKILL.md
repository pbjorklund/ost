---
name: maintain-ost
description: Update, build, install or verify the personal OST fork on Omarchy. Use for upstream merges, coordinating OST test worktrees, and refreshing the native Arch package pin.
---

# Maintain the daily OST client

Use `~/Projects/ost` on `main` for the daily build. Keep issue and PR worktrees separate. One coordinator owns the build queue. Check `herdr-app ls`, `hc get` and `hc read` for active workers before starting. Run one build and one test session at a time. Never replace a running session or use its credentials for tests. Use a fresh `OST_PROFILE` for diagnostics, let the user handle sign-in, and report only sanitized results.

## Update main

Check `git status -sb` and `git remote -v`. Stop if unrelated edits or an unexpected branch would enter the build. When asked to sync, fetch `upstream` (RandyNorthrup/ost), merge `upstream/main` without rewriting published history and sign off the merge. Review the diff against upstream for lost personal changes. Run `cargo fmt --all --check`, `node --test desktop/tests/*.test.mjs` and relevant Rust tests. Do not publish without approval.

## Pin and install

From the committed fork root, record the revision, commit count and archive checksum:

```bash
set -o pipefail
rev=$(git rev-parse main)
printf '%s\n' "$rev"
git rev-list --count "$rev"
git archive --format=tar --prefix=ost-source/ "$rev" | sha256sum
```

In `~/omarchy-pbjorklund/packages/ost/PKGBUILD`, update `_commit`, `sha256sums` and `pkgver` (desktop Cargo version, `.r`, count, dot, short hash). Reset `pkgrel` to 1 for a new version. Increment it for recipe-only rebuilds. Compare dependencies and packaged files with `desktop/packaging/aur/ost/PKGBUILD`.

Run `~/omarchy-pbjorklund/install-scripts/install-ost.sh` as the regular user. It archives the pinned commit, ignores uncommitted changes and skips a matching installed package. Other machines need the commit on `pbjorklund/ost` or in their local clone. Never substitute upstream if the fetch or checksum fails.

Verify `pacman -Q ost`, `pacman -Qk ost`, `/usr/bin/ost-desktop --version`, `/usr/bin/teams-cli --version` and `/usr/bin/ost-desktop --print-policy`. Confirm Copilot is off and both Teams URI schemes resolve to `io.github.RandyNorthrup.ost.desktop` with `xdg-mime query default`. A running dev binary is not proof of the installed build. Check `/proc/<pid>/exe` after launch.
