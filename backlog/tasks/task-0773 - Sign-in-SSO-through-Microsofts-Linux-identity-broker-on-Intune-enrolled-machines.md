---
id: TASK-0773
title: >-
  Sign-in: SSO through Microsoft's Linux identity broker on Intune-enrolled
  machines
status: To Do
assignee: []
created_date: '2026-12-13T17:05:00Z'
updated_date: '2026-12-13T17:06:00Z'
labels:
  - sign-in
  - security
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On an Intune-enrolled Linux device, Microsoft's identity broker (D-Bus com.microsoft.identity.broker1, /com/microsoft/identity/broker1, interface com.microsoft.identity.Broker1; methods getAccounts, acquirePrtSsoCookie, acquireTokenSilently, acquireTokenInteractively, getLinuxBrokerVersion, each taking ("0.0", correlation id, JSON)) holds the device's PRT. Edge, Siemens' linux-entra-sso and teams-for-linux (its ADR 012) use it: acquirePrtSsoCookie (ssoUrl with ESTS's sso_nonce) returns {cookieName: x-ms-RefreshTokenCredential, cookieContent} (cookieItems[0] on broker 2.0.2+, which also dropped D-Bus introspection). The browser sends it as a request header on main- and sub-frame requests to login.microsoftonline.com, so Microsoft signs the web profile in silently. For OST that would give the embedded web pages the Microsoft session a device-code sign-in lacks (issue #402), satisfy compliant-device Conditional Access (docs/security/hardening.md notes OST has no broker code today), and allow a silent sign-in with the PRT (acquireTokenSilently), as Edge does.

Built so far: nothing. Constraints: QML can't add request headers, so this needs a QWebEngineUrlRequestInterceptor in C++, in a plugin loaded only with the web views (OST doesn't link Qt WebEngine at start-up, TASK-0492). The broker's interface is undocumented by Microsoft and changed shape in 2.0.2. Testability gap: none of our machines has the broker (testpc2 WSL checked 2026-12-13); it needs an Intune-enrolled Linux test device, a tenant decision for Randy.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With the broker present and an account registered, OST's embedded web pages are signed in to Microsoft without a prompt (PRT SSO header on login.microsoftonline.com requests, following sso_nonce)
- [ ] #2 With the broker present, OST signs in silently with the device's account (no embedded sign-in, no device code)
- [ ] #3 Without the broker, nothing changes (no D-Bus errors surfaced, no start-up cost; Qt WebEngine still loads lazily)
- [ ] #4 Both broker response shapes (2.0.1 and 2.0.2+) are handled; tested with a D-Bus mock
- [ ] #5 Checked live on an Intune-enrolled Linux device (needs Randy's decision on enrolment)
<!-- AC:END -->
