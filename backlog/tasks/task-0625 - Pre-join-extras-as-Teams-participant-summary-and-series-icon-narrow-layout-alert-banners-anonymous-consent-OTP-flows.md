---
id: TASK-0625
title: >-
  Pre-join extras as Teams: participant summary and series icon, narrow layout,
  alert banners, anonymous/consent/OTP flows
status: Done
assignee:
  - '@claude-people-pane'
created_date: '2026-12-09T01:04:00Z'
updated_date: '2026-12-14T04:11:00Z'
labels:
  - parity
  - desktop
  - meetings
dependencies: []
priority: medium
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Teams (docs/spec/call-and-meeting-window.md §2, L348-L363, L407-L410, L421, L440): the header shows the H1 title ("Microsoft Teams meeting" without one), and for Scheduled/Recurring meetings after 5000 ms the date, "start – end TZ", a participant summary ("Organizer joined" / "n others joined" with an "In this meeting" popover) and the recurring-series icon. Below 720 px the pre-join shows only the selected audio option plus a "More audio options" chevron and popover. Alert banners: watermark, audio-only, screen-capture protection; overflow / view-only notices. Rare flows: anonymous name box and validation, consent / CAPTCHA, email OTP verification, early-leave drop survey.
Gap items: docs/parity/gaps-calls-meetings.md §14 (4 items: narrow layout, header, account/anonymous/consent flows, alert banners).
Built so far: desktop/qml/PreJoin.qml header with title and times (L600-L604), account card with Change (L380), town hall Join as split button (L137, L1172); minimumWidth is still 1000 (L221).

Priority from the gap list: P2. Created by the 2026-12-08 parity audit of docs/parity/gaps-calls-meetings.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The pre-join header shows the participant summary with its popover and the recurring-series icon for scheduled meetings, after Teams' delay, checked side by side with Teams desktop
- [x] #2 Below 720 px the pre-join switches to Teams' narrow layout with "More audio options"
- [x] #3 Watermark, audio-only and screen-capture-protection banners and the view-only notice show when the meeting has them
- [x] #4 Each rare flow (consent/CAPTCHA, email OTP, drop survey) is either built as Teams or recorded as not reachable for signed-in desktop users with evidence
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
- Header: date line, then after prejoinMeetingContextDetailsDelayInMs (5000) the participant summary (calling-app hW: the organizer counted apart) with its "In this meeting" popover, and the recurring-series icon; measured on testpc2 (no summary with nobody in).
- Narrow (< 720): logo and title on one row, a single audio card with "More audio options" (popover options 48 tall with Teams' subtitles), Cancel and Join now sharing the width, the page scrolling; measured on Teams desktop 26304 at 700 wide (its minimum 374). OST captured at 700.
- Alerts (calling-app fO, tenant ECS enableAlertForPreJoin on): prevent screen capture first ("This Teams platform doesn't have protection against screenshots, so video will be turned off." + Learn more), then a watermark ("You won't see meeting video. ..."), as on a platform that can neither (meeting_options::prejoin_alert, unit-tested). The View-only notice and WatermarkStreamingJoinAudioOnly need ECS enablePreJoinUxForStreamingAttendees off; it's on in prod, so they don't show for anyone. Not seen live (no Premium meetings in the test tenant).
- AC4 (rare flows): open. Teams' pre-join dialog manager stops Join now while preMeetingConsent.isRequired (enforceConsentToJoinResult) or isCaptchaRequired; the drop survey is Microsoft's SSFC feedback. Evidence for reachability by signed-in desktop users still to be gathered.

- AC4 code reading (2026-12-09): CAPTCHA and pre-meeting consent are decided by the service per participant, not by the client for anonymous users only: Teams reads them from our own roster entry (calling-pluginless: self participant enableCaptcha, enforceConsentToJoin, preMeetingConsentInfo, otpIdentity, set from the roster and by setEnableCaptcha / setEnforceConsentToJoin), and calling-app's pre-join stops Join now while preMeetingConsent.isRequired or isCaptchaRequired (useGetEnableCaptchaFromObservable: observableCall.enableCaptcha; useGetEnableCaptchaFromRetry: joinOptions.isCaptchaEnabledOnRetry after a CAPTCHA-verification denial). So a signed-in desktop user can be sent them; they are not built yet (the consent and CAPTCHA dialogs and their replies). The drop survey (enablePreJoinDropSurveyTriggers, SSFC) is Microsoft's own feedback form: not applicable to OST.

- Built so far: AC1-3. AC4's CAPTCHA, pre-meeting consent and email code (otpIdentity) flows follow in their own PR.

Email-code (otpIdentity) path: N/A for OST (coordinator agreed 2026-12-09). Evidence, Teams 26304 calling-app: the roster's details.otpIdentity and the 403/5861 refusal (email not in the invite list) drive isEotpUser and _showAuthDialogOnDisconnect("eotp"), which re-opens the email one-time-passcode sign-in that only anonymous guests use when the meeting requires verified email; a signed-in user never gets that dialog. OST always joins signed in, so it shows 5861 as a plain refusal (RetryScreen emailNotInvited, Dismiss only) and never asks for a code.

CAPTCHA, live (2026-12-10): can't be produced any more. Tried: (1) Teams PowerShell (Set-CsTeamsMeetingPolicy -CaptchaVerificationForMeetingJoin): the MicrosoftTeams module isn't installed on testpc1/testpc2 and its device sign-in needs Randy's Authenticator approval, so not used. (2) Teams admin center (scnetsolutions, the organizer ost-test3's tenant), Meetings > Meeting policies > Add, Meeting join & lobby: there is no 'Require a verification check from' setting any more; the section has 'Anonymous users can join a meeting after verifying' (By email code / No) and 'Manage external bots and their access to meetings' in its place. (3) Microsoft Learn's join-verification-check page (the CAPTCHA setting's documentation) now redirects to manage-external-bots (updated 2026-11-24), and a Message Center summary (handsontek, 'Retirement of CAPTCHA for meeting join') gives the setting locked from May 2026 and removed from PowerShell in July 2026. Nothing was changed for this attempt. Teams 26304 still carries the CAPTCHA dialog and its strings, so OST keeps its port for a service that still sends enableCaptcha; the strings stay matched by content with the calling_captcha_* locale keys (not seen live).

Pre-meeting consent, live (2026-12-10): the test tenant couldn't produce it. What I tried, in scnetsolutions (the organizer ost-test3's tenant), using the Teams admin center (PowerShell isn't available: the MicrosoftTeams module isn't on testpc1/testpc2, and its device sign-in needs Randy's Authenticator):
- I created the meeting policy 'OST TEST 0625 pre-meeting consent' with 'Allow pre-meeting consent' On and a custom title and Markdown message (en-US), and assigned it to ost-test3 only. The first assignment (00:2x UTC) never saved, because its 'Assignment will take time to take effect' Confirm was missed; it was redone and confirmed at about 06:02 UTC.
- From then until about 09:00 UTC, OST (test2 on testpc2, --prejoin-review=consent) joined a meeting scheduled by ost-test3 after the assignment ('OST TEST 0625 consent') every 20 minutes. Every join answer had no enforceConsentToJoin or preMeetingConsentInfo (checks consent:false), and the join went through.
- Teams desktop 26304 on testpc2 (OST Test 2) joined both the older meeting and the new one straight from Join now, with no consent dialog (checked before the policy was really assigned).
- Undone at about 09:35 UTC and confirmed in the admin center: the assignment was removed (ost-test3's Meeting policy is back to Global (Org-wide default), Default assignment), the policy was deleted (0 custom meeting policies, as before), and both test meetings were deleted.
The roadmap item (RM561914 / MC1454114, 'Mandatory pre-meeting consent', GA September 2026) may not have reached this tenant yet, or the policy takes longer than 3 hours to apply. OST's consent dialog therefore stays matched to Teams 26304's calling-app strings by content, not seen live.
CAPTCHA: as noted above, not live-verifiable (the setting is retired). OST keeps the port because Teams 26304 still ships the dialog and its requests, so it matches if the service ever sends enableCaptcha.
AC #4: consent and CAPTCHA are built as Teams builds them (join checks, dialogs, answers, retries and refusals, with unit tests); email OTP and the drop survey are recorded as not reachable for signed-in desktop users. Neither of the first two could be seen live in this tenant, for the reasons above.

- AC #4 evidence, CAPTCHA (meetx, 2026-12-14):
  - The test-infra agent granted the test-only meeting policy "OST-TEST testinfra captcha" (CaptchaVerificationForMeetingJoin = AnonymousUsersAndUntrustedOrganizations) to the new account ost-test5 only, at 2026-12-13 21:55 UTC.
  - At 2026-12-14 03:09:30 UTC (5 h 14 min later), an anonymous joiner joined a Meet now organized by ost-test5 through Teams web (/_#/l/meetup-join/…&anon=true, "OST anon check test"). The joiner was a real, non-headless Chrome 158 on winpc, signed out, with fake camera and mic.
  - After Join now, Teams went straight to its lobby screen (data-tid calling-lobby-screen: "Hi, OST anon check test. Someone will let you in when the meeting starts."). There was no CAPTCHA dialog, HIP challenge or verification step.
  - Microsoft has announced this setting retired (locked since May 2026, per the test-infra agent). So it is recorded as retired by Microsoft, not as an OST gap. OST's CaptchaDialog stays for any service that still sends enableCaptcha.
  - Headless Chromium is not a usable anonymous client: Teams web's Join now fails there ("store not initialized", 401s). Use a real browser for such checks.
- AC #4, pre-meeting consent: not producible. New-CsTeamsMeetingPolicy needs a consent content id, and its help says "This feature has not been fully released yet, so the setting will have no effect." (test-infra agent, 2026-12-13).
- AC #4, email code: Teams Premium's meeting option "Require unverified participants to verify their info before joining" now shows for a Premium organizer (ost-test2, 2026-12-14 01:12 UTC). The live check of the flow (and whether OST's Meeting options lists it) is still to do; ost-test5 has a Premium seat for it.

- AC #4 evidence, email code (meetx, 2026-12-14 04:05-04:09 UTC):
  - ost-test5 (Teams Premium) organized a Meet now from OST: testpc2 WSL, integration harness build, connected.
  - OST's Meeting options lists Teams' "Require unverified participants to verify their info before joining" (service option AllowAnonymousUsersToJoinMeeting, label from Teams' meetingsOptions strings). It was turned on through the dialog's apply path (callWindow.applyMeetingOptions), read back true.
  - An anonymous joiner then joined that meeting through Teams web (real Chrome on winpc, signed out) and pressed Join now. Teams showed its verification dialog instead of the lobby:
    - 480 x 392 at 274,122.5 in a 1028 x 637 window;
    - "We need to verify your info before you can join";
    - "We'll check to see if you have an account or email you a code to join. Your email will be visible to people in the meeting organizer's org.";
    - an "Enter your email" field, Next (disabled until filled), "Privacy and cookies" and Close.
  - The option was set back to off afterwards.
  - The flow applies only to unverified (anonymous) joiners. OST always joins signed in, so it can't reach this flow as a joiner. As organizer, OST offers and saves the option as Teams does. No OST gap.
<!-- SECTION:NOTES:END -->
