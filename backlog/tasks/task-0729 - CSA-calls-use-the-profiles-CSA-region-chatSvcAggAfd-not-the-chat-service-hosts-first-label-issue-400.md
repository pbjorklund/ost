---
id: TASK-0729
title: >-
  CSA calls use the profile's CSA region (chatSvcAggAfd), not the chat service
  host's first label (issue #400)
status: Done
assignee: []
created_date: '2026-12-12T03:39:00Z'
updated_date: '2026-12-12T06:26:00Z'
labels:
  - desktop
  - bug
dependencies: []
priority: high
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Issue #400 (an outside reporter): the sidebar's teams list gets 401. OST builds Teams' CSA base as `https://teams.microsoft.com/api/csa/{region}`, taking the region from the first label of the chat service host. On the reporter's tenant the chat service is `se.…`, so OST calls `/api/csa/se`, but the profile advertises `/api/csa/emea` (region_gtms `chatSvcAggAfd`).

The same derivation is copied six times:
- teams.rs: list_teams_csa, team_tags and csa();
- folders.rs and discover.rs: base;
- chat.rs: call_history_service.

Fix: one CSA base helper that uses region_endpoint("chatSvcAggAfd") when the profile has it and falls back to today's derivation, with all six copies replaced.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Every CSA call (teams list, tags, CSA base, folders, Discover, call history) uses one CSA base: the profile's chatSvcAggAfd when it has one, else the region from the chat service host as before
- [x] #2 A test where the two differ (chat service se, chatSvcAggAfd emea) shows the CSA calls going to /api/csa/emea
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- 2026-12-12: TeamsClient::csa_base (src/api/client.rs) is the one CSA base: region_endpoint("chatSvcAggAfd") when it names /api/csa/, else https://teams.microsoft.com/api/csa/{first label of the chat service host, amer by default}. Every caller uses it: teams.rs (list_teams_csa, teams_order and the Discover preferences, team_tags, csa()), folders.rs and discover.rs (base), chat.rs (call_history_service). No other /api/csa/ derivation is left in src/ or desktop/src/.
- Tests: client_net_tests the_csa_base_is_the_profiles_when_it_names_one (chat service se with chatSvcAggAfd emea gives /api/csa/emea; without it /api/csa/se; no profile /api/csa/amer) and folders_net_tests the_sections_come_from_the_profiles_csa_region (the section read goes to /api/csa/emea).
- Not checked live: none of our test accounts sits where the two differ; the reporter of #400 is asked to confirm after the merge.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
CSA calls take the profile's CSA region (chatSvcAggAfd) when it names one, through one helper, TeamsClient::csa_base, instead of six copies deriving it from the chat service host (issue #400: a tenant on se.… chat service with an emea CSA got 401 for its teams list). Tests cover a profile where the two differ.
<!-- SECTION:FINAL_SUMMARY:END -->
