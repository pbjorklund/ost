---
id: TASK-0778
title: >-
  Decorate (AI backgrounds) and organization meeting backgrounds with Teams
  Premium, as Teams 26334
status: To Do
assignee: []
created_date: '2026-12-13T19:04:00Z'
updated_date: '2026-12-14T02:43:00Z'
labels:
  - calls
  - video-effects
  - parity
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up to TASK-0641, whose live checks ran on a tenant without Teams Premium: Decorate was documented as not available (styleMyRoomEnabled needs Teams Premium; Teams desktop showed no Decorate tile on testpc1, 2026-12-11) and organization backgrounds were checked only with no branding policy. test1/test2/test3 now have Teams Premium (trial until 2027-01-12). Re-read Teams 26334's background effects pane once the licence shows: the Decorate tile's place, its flow (Start with the camera off while choosing, themes Clean up / Fancy / Greenhouse / Celebration / Surprise me, Generate, results, apply), strings and geometry; and, once the coordinator applies a meeting branding policy with background images (a tenant policy change goes through the coordinator), the organization images' order, banners and the 'required' case. Match OST (desktop video effects pane, src/api/meeting_branding.rs, video_backgrounds.mjs).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Decorate is offered in OST where Teams 26334 offers it to a Premium-licensed user, in Teams' place, with Teams' flow, strings and geometry, checked side by side
- [ ] #2 Decorate's generated backgrounds apply to the outgoing video as in Teams (or the generation service OST can't reach is documented with Teams' own request)
- [ ] #3 With a tenant branding policy (through the coordinator), organization backgrounds show in Teams' order with Teams' banners, checked side by side
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-14 01:06-01:12 UTC, Teams 26334 on testpc2 as ost-test2, with Teams Premium active (Meeting options shows its Advanced protection group). Camera: "OBS Virtual Camera" (testinfra test pattern), listed and selected.
  - The pre-join quick picker (button-prejoin-avatar) shows None, Standard blur, two animated backgrounds, and Snap filters.
  - In the meeting: video options flyout, then "More video effects and settings" ("Video effects and settings" pane: Backgrounds None / Standard blur / Add new, 16 images), then "Show all background effects" (77).
  - No Decorate tile or text anywhere, and no data-tid with decorat/style/generat.
  - So, with the licence live, Teams still doesn't offer Decorate to test2 on testpc2. The likely gates (TASK-0641's reading: styleMyRoomEnabled, ECS, a capable device) are still to be read before the next try.
- The meeting branding policy (organization backgrounds) is not live: the admin centre's image upload returns 403 (licensing agent; retry 2026-12-14 about 16:00 UTC).

- Decorate's gate, from Teams 26334's calling-custom-video-backgrounds-panel chunk on Microsoft's CDN (read 2026-12-14 01:30 UTC). styleMyRoomEnabled is true when all of these hold:
  1. ECS Calling.enableDecorateMeetingBackground is on (Microsoft's rollout setting).
  2. Work accounts: if ECS Host.enableLicenseCheckForTeamsPremium is on, the licence details' isTPManagement must be true (the Teams Premium seat; OST reads it in backend.rs premium_view). Personal (life) accounts use consumerLicenseDetails.decorateMeetingBackgroundEnabled instead.
  3. If ECS Ai.enableDecorateMeetingBackgroundAiAccessPolicyCheck is on, Teams' GraphQL aiAccessPolicy (mandatoryDecision and per-policy status, decided by the service) must allow feature "decorate_meeting_background".
- The panel then shows Decorate's buttons only while the video-filters policy is AllFilters or unset (_shouldShowStyleMyRoomButtons). There is no device or GPU check on this path.
- The upsell (decorateMeetingBackgroundUpsellEnabled) is for personal accounts only.
- Next: read the three ECS values through OST's backend.ecsSetting, and isTPManagement, for a Premium user.

- ECS as OST reads it for ost-test5 (same tenant; backend.ecsSetting, 2026-12-14 02:34 UTC):
  - host.enableLicenseCheckForTeamsPremium "true";
  - calling.enableDecorateMeetingBackground not set by ECS (Teams' built-in default applies);
  - ai.enableDecorateMeetingBackgroundAiAccessPolicyCheck not set.
  So with test2's Premium seat (isTPManagement) in place, Decorate hinges on the calling switch's default and Microsoft's rollout for this tenant. The tenant can't change that. The default's value isn't in the entry bundle; still to find.
<!-- SECTION:NOTES:END -->
