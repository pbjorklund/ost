---
id: TASK-0783
title: >-
  Sign-in: register the device with Entra ID for a PRT and in-page SSO on
  unmanaged Linux (#402)
status: To Do
assignee: []
created_date: '2026-12-13T20:30:00Z'
labels:
  - sign-in
  - security
dependencies: []
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After a device-code sign-in (the browser passkey path, issue #402), embedded web pages that sign themselves in via MSAL (an ESTS session cookie) still show Microsoft sign-in inside OST, because OST has no Microsoft web session and, on an unmanaged Linux machine, no identity broker (TASK-0773 covers the Intune-broker case). The real fix on unmanaged Linux is for OST to register the device with Azure AD itself, get a Primary Refresh Token, and feed the x-ms-RefreshTokenCredential SSO cookie into the web profile, as Microsoft Edge and Siemens linux-entra-sso do through the broker. Opt-in only, approved by Randy 2026-12-13. Clean-room Rust against the documented protocols ([MS-OAPXBC], [MS-DVRE], [MS-KPP]); no libhimmelblau code copied. Creates one Microsoft Entra registered device object per install (does not make the host compliant; CA that requires a compliant device still needs Intune). Builds on TASK-0773 (the lazily loaded interceptor/cookie plugin) and TASK-0774 (the device-code sign-in). Design: scratch device-registration-design.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A Settings option Register this device for single sign-on registers the device with Azure DRS (JoinType 4, Microsoft Entra registered) using a DRS-scoped token from the existing device-code session; never silently, only when the user chooses it
- [ ] #2 A locally generated RSA-2048 device key and transport key; the device key sealed in the Secret Service keyring (0600 file fallback), TPM 2.0 sealing optional; the PRT and session key stored sealed, never in cleartext at rest, never logged
- [ ] #3 OST acquires a PRT (and renews it within its 4h/90-day life) and mints the x-ms-RefreshTokenCredential cookie itself (JWT signed HS256 with a key derived from the session key), fed into TASK-0773 interceptor so embedded pages that use the Microsoft web session sign in with no prompt and no page script
- [ ] #4 Unregister on sign-out (and a Settings control) deletes the Entra device object and the local keys
- [ ] #5 docs/desktop.md and docs/security/hardening.md state plainly what registration creates in the tenant (one Microsoft Entra registered device object per install, visible to the admin, counts against the per-user device cap), that it is not compliance, and that compliance-mandating tenants still need Intune
- [ ] #6 Clean-room: no code copied from libhimmelblau or other LGPL sources; unit tests for the DRS request/response shapes, the PRT assertion, and the cookie-mint KDF/signing against vectors
- [ ] #7 Proven on the test tenant (a test user): the device object it creates is logged, and deleted after the test unless kept for ongoing tests
<!-- AC:END -->
