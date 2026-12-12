---
id: TASK-0641
title: >-
  Video effects as Teams: organization background images and Decorate (AI
  backgrounds)
status: Done
assignee:
  - '@claude'
created_date: '2026-12-09T01:05:00Z'
updated_date: '2026-12-11T22:04:00Z'
labels:
  - parity
  - desktop
  - calls
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams' background effects pane (docs/spec/call-and-meeting-window.md, Background effects pane): images list the selected/recent one first, then the organization's images (Teams Premium custom meeting backgrounds), then Microsoft's CDN images, then uploads; policy banners "Your org sets background to Blur unless something else is selected." / "Some settings are managed by your organization."; Decorate (AI-generated backgrounds, Premium) in the Backgrounds picker (docs/parity/calls.md §18, meetings.md §4).
Gap items: docs/parity/gaps-calls-meetings.md §5 (1 item: avatars/Decorate/org backgrounds/filters).
Built so far: TASK-0064 (blur, images, brightness), TASK-0138 (custom backgrounds), TASK-0139 (filters, super resolution), TASK-0140 (avatars); desktop/qml/VideoEffectsPane.qml, desktop/src/video_effects.rs.

Priority from the gap list: P2 (raised in the 2026-12-08 recheck: it now covers P2 items reopened from Done). Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Organization background images appear in Teams' position when the tenant sets them, with Teams' policy banners
- [x] #2 Decorate is offered where Teams offers it (licence/flag) and generates/apply backgrounds as Teams does, or is documented as not available for the test tenant
- [x] #3 Checked side by side with Teams desktop
- [x] #4 These gaps, reopened from Done in the 2026-12-08 recheck, are closed and checked against Teams desktop: organization (tenant) background images (only Teams' catalog and uploads, desktop/src/video_effects.rs:17, 133)
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read Teams 26304's effects pane (calling-custom-video-backgrounds bundle) and getTenantPolicyImages (527114): tile order per video filters policy, banners, tenant image source, licence and ECS gates, Decorate gating.
2. src/api/meeting_branding.rs: the branding policy from effectivePolicies, AMS URLs, order, required, licence check; unit tests.
3. desktop: load_tenant/download_tenant (Skype-token AMS fetch, cached files), tenant: choice, invokables video_tenant_backgrounds and video_background_policy.
4. QML: video_backgrounds.mjs (tiles, banner, offeredTenant; node tests), VideoEffectsState/Pane wiring, banner strings in ids.json.
5. Spec, gap list; live check against Teams desktop on testpc1 (test tenant: no branding policy, no Decorate).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Teams source (26304, 2026-12-11): tiles from `_getGridContentMetaDataBasedOnPolicy` (ECS calling customVideoBackgroundsFilterByPolicy, default AllFilters); banners from `_getManagedBackgroundMessageKey` (calling:kcpqb3565 / calling:karp1m647); org images from teamsMeetingBrandingPolicy (effectivePolicies: it is in Teams' effective-policy namespace list; PoliciesService posts beta/users/effectivePolicies) with AMS imgo/imgpsh_fullsize views; licence check only with ECS host enableLicenseCheckForTeamsPremium (off by default).
- Decorate: styleMyRoomEnabled needs Teams Premium; the upsell needs ECS enableDecorateMeetingBackground and the consumer (life) environment. Teams desktop on the test tenant shows no Decorate tile (testpc1 screenshot 2026-12-11), so it is documented as not available for the test tenant.
- Built: src/api/meeting_branding.rs (2 unit tests), desktop/src/video_effects.rs load_tenant/download_tenant, backend_calling.rs videoTenantBackgrounds/videoBackgroundPolicy, desktop/qml/video_backgrounds.mjs (5 node tests), VideoEffectsState/VideoEffectsPane, spec and gap list.

- Teams' useGetBackgroundEffect (cc90d37f bundle): required image applies whatever was chosen, mandatory blur turns None into Blur, an org image no longer offered falls back to Blur. Built as video_effects::enforce (Rust, unit test) and video_backgrounds.applied (QML selection). The org list loads once 20 s after start, then again on demand if that load failed; it's forgotten on sign-out.
- The pre-join and video flyout quick pickers follow the same policy and order.
- Live 2026-12-11 19:59–20:04 UTC, testpc1 WSL, OST test3 (acct-ost-test3 lock): ECS host enableLicenseCheckForTeamsPremium = true and no Premium licence, so no org backgrounds (log: organization backgrounds count=0), the same as Teams desktop. Policy AllFilters, no banner. OST's pre-join effects pane shows None, Standard blur, Add new, then Microsoft's images in Teams' order (matches the Teams desktop screenshot from 17:06 UTC). The UI was also driven with injected state: BlurOnly + 1 org image gives the banner, None, Blur and the org image, with no Add new or Microsoft images. A required image is the only tile, selected, with the banner. Mandatory blur gives the Blur banner, hides None and applies Blur.
- PR #410; qmllint_pr_check testpc2 against main e37ded68 PASS.

- Codex on 34f9f152 (3 findings, fixed): mandatory blur now re-applies once ECS loads (the startup load waits for ECS and compares against the background actually applied); failed loads back off for 2 min, so the ready signal can't loop; a failed thumbnail no longer drops its background (the entry stays, the thumbnail is fetched again later). ghbuild clippy clean.

- Codex on 7462a15a (4 findings, fixed): while a required org image loads, Blur applies, and Blur stays if the load fails (bounded retry; a failed image is not recorded as applied). Once ECS loads it re-applies the enforcement and tells an open picker to re-read the policy. Temporary download files are now unique per file and writer. Missing licence details are an error, so the load is retried, instead of being read as no Premium. ghbuild clippy clean.

- Codex on 2d1fd775 (fixed): after a fresh sign-in, the ECS load now starts the org background load (start_tenant_load: one load at a time, backed off after a failure), so a required background is found without opening a picker. ghbuild clippy clean.

- Codex on 3f6f004a (fixed): the org list waits up to 30 s for ECS before reading. A list read before ECS loaded (with Teams' default gates) is read again once ECS loads, including when that load was already running. ghbuild clippy clean.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Your organization's meeting backgrounds and the video effects policy now work as in Teams (from Teams 26304 source; live-checked against Teams desktop).

Changes:
- src/api/meeting_branding.rs: the meeting branding policy via effectivePolicies (enableMeetingBackgroundImages; meetingBackgroundImages by order; AMS imgpsh_fullsize and imgo URLs; the required flag). The Premium licence matters only when ECS host enableLicenseCheckForTeamsPremium is on.
- desktop/src/video_effects.rs: load_tenant/download_tenant (Skype-token AMS fetch, cached files), tenant:<id> backgrounds, and enforce(), which applies a required image, mandatory blur, and Blur when an org image is no longer offered.
- backend_calling.rs: videoTenantBackgrounds() and videoTenantBackgroundsReady; videoBackgroundPolicy() returns the ECS policy and flags.
- QML: video_backgrounds.mjs (tiles per video filters policy, banners, offered and applied images, quick pickers). VideoEffectsPane shows org tiles before Microsoft's, the banners, and None/Blur/Add new per policy. PreJoin and VideoFlyout quick pickers follow the same rules.
- Decorate needs Teams Premium (its upsell is consumer only). It isn't offered on the test tenant; documented in the spec.

Tests: meeting_branding (2) and enforce (1) Rust unit tests; node video_backgrounds tests (7, 364 total pass); qmllint 0 above the baseline.

Live (testpc1): with the test tenant's licence check on and no Premium licence, there are no org backgrounds and no banner, the same as Teams desktop. Tiles and order match. Injected policy states rendered the banner, the org-only and required layouts.
<!-- SECTION:FINAL_SUMMARY:END -->
