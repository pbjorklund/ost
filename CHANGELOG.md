# Changelog

Notable changes to OST, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/). Releases up to 0.4.0 are
described on their [GitHub release pages](https://github.com/RandyNorthrup/ost/releases).

## [Unreleased]

### Added

- `ost-desktop --check-web` shows a local page in Qt WebEngine, runs script
  in it and exits 0 when that works: a quick check that a package's web
  engine (its helper process, resources and locales) is complete. Every
  package build runs it (TASK-0794).

- Calls: with a second call taken and the first on hold, Merge Calls brings
  the held person into the call ("Choose a call to merge", as Teams
  desktop), which becomes a group call (TASK-0631).

- Calls: Transfer and Consult open Teams' Transfer the call and Consult then
  transfer the call dialogs: suggestions, the person's chip, Transfer to an
  audio call or to their work voicemail, a call topic for the recipient
  (48 characters), Ring back when your organization allows it, and Start a
  call / Open chat for a consult; while a transfer goes through the call
  reads "Transferring to …" with the bar's controls disabled, and a
  refused one comes back held with "Couldn't reach …" (TASK-0622).

- Calls: an incoming call's notification says why it reached you, as Teams
  does: Forwarded by, Call for (a delegator or a call queue), Transferred
  by, On behalf of, with that person's picture; a private line's, a group's
  and a call topic's second line; and forwarded or delegated calls ring
  with the ringtone chosen for them. Ctrl+Shift+J joins from a Meeting
  started notification and Ctrl+Shift+R opens its chat (TASK-0606).
- Calls: History now comes from Teams' call history service, as many calls
  as your organization allows (up to 3,000), and a missed call with a
  voicemail is one entry with a voicemail icon; the Voicemail filter lists
  them (TASK-0606, TASK-0630).
- Calls: when the connection goes during a call, the call says "Hold on"
  and waits up to 90 seconds for it; if it doesn't come back, the call
  window says it dropped and offers Call back or Rejoin. A call you hang up
  within seconds of connecting asks why, as Teams does (for those who turned
  the call quality survey on). A queue's call someone else answered says
  who (TASK-0628).
- Quality: CI runs the QML unit tests (`desktop/tests/tst_*.qml`, Qt's
  qmltestrunner, offscreen) on every pull request, and fails when one fails
  or when there are none; the first tests the lists' keyboard
  (docs/testing/qml-tests.md, TASK-0771).

### Changed

- Calls: ending a call closes its window at once, as Teams does, instead of
  showing "Call ended" for two seconds (TASK-0628).
- Calls: holding and resuming a call is announced to screen readers;
  Transfer and Consult hold the call first and leave it held on Cancel; the
  dial pad is always usable (TASK-0622).
- Calls: Speed dial is kept in your account (your contacts' speed dial tag),
  so Teams and OST show the same list (TASK-0630).
- Calls: a group chat's call asks "Are you sure you want to call everyone
  in the group?" first when the chat has more than two people, and a call
  waiting over your call beeps every 5 seconds instead of ringing, as
  Teams does (TASK-0606).
- Calls: the dial box takes several people, as chips; Call rings them all
  in your group chat with exactly them (a new one when there's none), as
  Teams does (TASK-0630).

- Memory: OST holds far less while it sits idle. What isn't on screen is
  made the first time it's opened instead of at start: OneDrive, search
  results, Calls, Meet, Your teams, the create and join team pages, the
  meeting form and the personal event page in Calendar, the call and
  pre-join windows (no longer made ahead of a call), closed dialogs such
  as the profile card, app details and keyboard shortcuts, the Move to and
  Copy to picker, and the rows of closed menus, dropdown lists and hidden
  lists. Icons are drawn at the screen's own pixel size for the zoom
  instead of always twice it. The objects OST keeps at idle went from
  about 55,000 to 18,000 (TASK-0492).

### Fixed

- Calls: incoming call and meeting audio no longer crackles, stalls and
  then sounds sped up on uneven networks such as Wi-Fi (issue #284). OST
  now keeps an adaptive playout buffer, as Teams does: it starts with a
  small cushion that grows when frames come late and shrinks again, fades
  instead of cutting when audio runs out, and corrects extra delay or clock
  drift by playing at most 1 % faster or slower (or by skipping silence)
  instead of dropping 20 ms pieces of speech. Lost packets are concealed
  with Opus' in-band FEC and loss concealment instead of being left out
  (TASK-0587).

## [0.5.0] - 2026-12-07

### Added

- Admin policy: administrators can lock settings and turn features off for
  every user of a machine with `/etc/ost/policy.json` (the Flatpak reads it
  from its policy extension): the update check, Better Together, Teams
  Rooms proximity, apps by ID, Copilot and AI features, optional connected
  experiences, the log level, Extended diagnostics, feedback and diagnostic
  data, where files and links open, the download folder, auto-start,
  cameras and microphones by name, and which accounts may sign in
  (personal accounts, tenants). Locked settings show "Managed by your
  organization" with a lock; `ost-desktop --print-policy` shows the policy
  in force. See docs/security/hardening.md, "Admin policy" (TASK-0501).
- Calls: a call's People pane dials numbers, as Teams does. When you may
  call phone numbers, "Invite someone or dial a number" lists the number
  your typing reads as first (letters become their keypad digits and your
  dial plan applies), with the External badge; picking it rings that
  number into the call, and a 1:1 call becomes a group call (TASK-0347).
- Chat: a picked bot's command menu ends with Settings for a bot that has
  a configuration, as in Teams; picking it opens the bot's configuration
  page (TASK-0436).
- Calls: call waiting, as in Teams. A second call rings with Teams' call
  toast while you're in a call. Accept puts the first call on hold and
  turns the window to the second; Decline ends only the second call. When
  the second call ends, the window goes back to the first, still on hold
  (TASK-0502).
- Calls: Give control and Request control in 1:1 calls with Teams desktop,
  both ways, as in meetings. A share after a hold reaches the other side,
  and a hold ends your share, as Teams desktop's hold ends its own
  (TASK-0503, TASK-0504, TASK-0538). Remote control was checked live
  against Teams desktop on Windows 11, with OST controlling and being
  controlled; docs/qa/remote-control-certification.md has the results
  (TASK-0469).
- Meetings: Teams' recording notice ("Started by …") and its explicit
  recording consent. When a meeting's policy asks everyone to agree, your
  microphone, camera and Share wait for your Yes, and starting a recording
  first asks "First we'll need everyone to agree", as in Teams (TASK-0513).
- Releases attach the complete source of the libraries the AppImage, the
  tarball and AUR `ost-bin` bundle, as
  `ost-<version>-bundled-libraries-source.tar`: Ubuntu's source packages
  at the exact versions in BUNDLED-LIBRARIES.md. It replaces the written
  offer (TASK-0453).
- A benchmark suite against Teams desktop and Teams web
  (docs/perf/benchmarks.md, tools/perf), with a CI guard against large
  start-up regressions (TASK-0476). The 0.5.0 scoreboard is under
  Changed.
- Quality: OST has the OpenSSF Best Practices passing badge (TASK-0517).
  CI lints every language (QML, C++, JavaScript, shell and Python as well
  as Rust; TASK-0526), and the unit tests cover 87.92% of the Rust lines
  that can run in CI, with a local HTTPS test server for network code
  (TASK-0529 to TASK-0537).

### Security

- Releases (TASK-0585): the release job reads a package's payload only in
  the format RPM uses, so another archive format can't slip links past
  its check.
- Releases (TASK-0584): the release job unpacks a package only when its
  files are all plain files and folders inside its own tree.
- The pre-0.5.0 security re-audit (TASK-0567): an AI-assisted code review,
  checked by hand, in docs/security/audit-2026-12-05.md, linked from the
  assurance case; SECURITY.md, PRIVACY.md and hardening.md corrected where
  they no longer matched the code.
- Meetings (TASK-0582): Meeting info, the meeting form and Events' email
  templates show what the sanitizer leaves after OST's own adjustments,
  never text turned into markup; quotes in text are kept as text, and a
  message's cached pictures replace only the picture's own address.
- Meetings (TASK-0581): a file link in an event's body shows only its
  own icon, and only a picture kept inside the body; OST reads every
  HTML attribute by its whole name, so a `data-` marker never stands in
  for a link or picture address. Cached pictures and GIFs are readable by
  you only. The release job refuses a package file outside its own tree.
- Pictures and permissions (TASK-0580): a Loop component's icon is fetched
  by OST like a card's picture; inline message pictures are size capped
  and shown only as raster pictures; every web permission request is asked
  again, so turning an app's permission off takes effect.
- Chat (TASK-0577): a GIF, sticker or store icon loads only from the host
  OST checked, as it read it; an address written to mean another host to
  the picture loader isn't loaded.
- Releases (TASK-0579): the release signing key is kept in a protected
  `release` environment that only `v*` tag runs may use (as any future
  AUR deploy key will be); dry runs from a branch use no environment and
  never get it.
- Hardening, third batch of low findings (TASK-0578): a status note's
  mentions are escaped; app review pages, Loop component permissions and
  audio recap transcripts check their address before a token goes with
  it; the single-instance socket is owner-only in an owner-only runtime
  folder; saved backgrounds and the command line's caches are
  owner-only; frame sizes are worked out without wrapping; an app card
  that doesn't name its app isn't refreshed by itself while a policy
  limits apps; personal-chat video posters come only through OneDrive or
  SharePoint links and are size capped; video backgrounds and clip music
  download over https only with size caps.
- Meetings (TASK-0576): a presenter's background picture in presenter
  mode loads only from Teams' own static content, over https. An agent's
  meeting text, a file's version in Details, and words and links the
  compose box inserts are escaped.
- Plain text where it belongs (TASK-0573): calendar event details,
  OneDrive, channel files and People rows, and other wrapped labels show
  what others wrote as plain text, so markup in an event's place or preview
  can't load pictures; the QML text-format lint now covers wrapped labels.
  Mention links a bot's compose action or a quick reply builds are escaped.
- Web page hardening (TASK-0572): hosted apps' frames reached through
  `window[n]`, `frames[n]` or `window.open` are camera-gated like the
  others, and an app's Media permission opens the camera only in frames on
  the app's own domains; a page's own print request follows the same rules
  as OST's print hook; dialogs (task modules) load only from the app's
  valid domains, as Teams requires; the OneDrive Copilot pane's frames load
  only https, blank or blob: pages; custom emoji ids are checked before
  they reach an address; the video filter, Avatars and Cameo sockets take
  one connection, from OST's own page only, and the filter page keeps the
  socket's address out of its globals.
- Flatpak (TASK-0572): the PipeWire socket is shared read-only, and the
  manifest says what each system service grant allows (Flatpak grants a
  whole service) and what OST uses it for. `fluid-loader.js` has a
  provenance record (sources, toolchain, SHA-256) that CI checks.
- Release (TASK-0572): each release attaches its tagged source as
  `ost-<version>-source.tar.gz`, listed in SHA256SUMS and attested, and the
  AUR `ost` package builds from it; the AUR update refuses any source that
  isn't a release file and checks that SHA256SUMS was attested by
  release.yml for that tag. The bundled libraries' source for a version
  the Ubuntu archive has replaced now comes through apt from
  snapshot.ubuntu.com, checked against the archive's signed indexes,
  instead of unchecked from Launchpad. The release key's signing container
  is pinned by digest. The release job's license check unpacks the
  AppImage with unsquashfs instead of running it, and the hourly run
  pruning tells a pull request's runs by their event and repository before
  their branch name.
- App host hardening (TASK-0563): the meeting stage frames shared
  whiteboards, annotations and Excel Live only from those services' own
  hosts; the teams you're in and a chat's members go only to an app's own
  pages; and only apps Teams offers deeply nested sign-in to may add
  trusted origins for it.
- Open in desktop app (TASK-0564) checks the type of the file it actually
  downloads, not the name the message showed, before handing it to the
  desktop's app.
- Calls (TASK-0570): a call you're transferred to, or a call that
  replaces yours, keeps your mute; the microphone no longer comes on while
  the window shows Muted.
- Release verification (TASK-0562): `tools/verify-release.sh` checks every
  file in the folder, or the files you name, and fails on a file
  `SHA512SUMS` doesn't list, naming each file it verified. Only tagged
  releases are signed with the ML-DSA-87 release key (dry runs never get
  it), release builds restore no CI caches, and the AUR key is only in the
  step that pushes. `install-hfp-calls.sh` writes its system D-Bus policy
  straight into a root-owned file.
- Web pages and QML (TASK-0566): Copilot's meeting notes and recap
  previews never show a picture or raw HTML from the service's Markdown;
  the camera gate in web pages decides with browser built-ins it keeps
  before the page runs, so a page can't replace them; the video app's
  frames and PowerPoint Cameo's messages are taken only from their own
  origin; and the OneDrive Copilot pane parses its tool addresses as URLs.
- Rust and desktop hardening (TASK-0565): picture cache ids are checked
  before they name a file; the Trouter session's credential stays out of
  debug logs; an unmute you asked for waits while a meeting needs your
  recording consent; third-party card pictures need TLS 1.2 and a public
  address; Loop token scopes and IC3 token links are checked as URLs;
  event template descriptions and Copilot's streamed answers are
  sanitized; OneDrive previews and Open in app copies are owner-only; the
  single-instance socket is used only in an owner-only runtime folder;
  and a Teams Room stops pairing after too many wrong codes for a meeting.
- Q25 low findings, second batch (TASK-0571): signing out of the first
  account removes its queued messages, drafts and answered chat requests
  (`teams-cli logout` removes them and the kept timelines too); Allow on
  a screen control request grants control only to the person the alert
  named; a call asked to start muted or held is so from its first frame;
  DTLS is taken only from addresses ICE checked, at version 1.2 or later,
  and TURN answers only from the relay's address and signed with your
  credentials; tokens stay on the services they're for across redirects,
  service addresses from the account and the OneDrive zip service are
  checked, and pre-authorized downloads never fall back to plain http;
  message HTML nests to a bounded depth and line heights follow only
  formatting; card pictures decide on SVG at the address they came from;
  app icons reach the window only from https; the video background player
  refuses formats it can't crop exactly; logs hide HLS keys, PKCE
  verifiers, device codes and Wi-Fi names; and caches of the account
  (picture cookie, license, chat sync, app entitlements) are cleared with
  the sign-in. Also: event highlights downloads never replace a file you
  have; a parked or transferred call ends any control of your screen;
  `teams-cli trouter` answers calls only with `--auto-answer`; folder
  uploads don't follow symbolic links; and Better Together and the room
  remote take a phone's or controller's commands only from that device.
- Reproducible builds (TASK-0527): the Ubuntu .debs, the AppImage and the
  tarball build bit-for-bit the same from the same source, wherever and
  whenever they're built (`SOURCE_DATE_EPOCH` from the tagged commit, no
  build paths in the binaries, sorted archives with fixed times), and a
  weekly workflow rebuilds them twice and compares.
  docs/security/reproducible-builds.md says how to check a release
  against your own build.
- Thanks to `Serph91P` for seven private security reports. Two led to
  0.4.0's fixes for card links and the TeamsJS app host (issues #34 and
  #35); the other five led to this hardening (TASK-0525): `OST_NO_KEYRING`
  keeps tokens in a file only when set to `1`, `true`, `yes` or `on`
  (`OST_NO_KEYRING=0` or an empty value no longer leaves the keyring); a
  previous desktop log left by an older version is made owner-only too;
  after a sign-out, web storage that couldn't be deleted is retried at the
  next start instead of being forgotten; a release attaches nothing unless
  CI passes on the tag's exact commit and never replaces a published
  release's files; and the pinned AUR host key has a written rotation
  procedure.
- Post-quantum readiness (NSA advisory PP-26-4956, December 2026;
  TASK-0519 to TASK-0522):
  - A cryptography inventory (docs/security/cryptography.md), and a
    CycloneDX 1.6 CBOM attached to every release as
    `ost-<version>.cbom.cdx.json`.
  - A crypto-agility policy (docs/security/crypto-agility.md).
  - Releases add `SHA512SUMS`, and an ML-DSA-87 (FIPS 204) signature over
    it and over the CBOM. `tools/verify-release.sh` checks both
    (docs/security/release-signing.md).
  - OST's HTTPS and WebSocket connections enforce TLS 1.2 as the minimum
    in OST itself and offer the hybrid X25519MLKEM768 first (OpenSSL 3.5
    or later). Microsoft's endpoints still pick P-384 or P-521.
  - The startup log records the key exchange offered.
  - `teams-cli tls-check` shows what each Microsoft service negotiates.
  - Calls with Teams now use AEAD_AES_256_GCM SRTP (RFC 7714) with ECDSA
    P-384 DTLS certificates and P-384 ECDHE. Teams desktop and Teams'
    media servers accept all three. AES-128-CM remains the fallback.
  - Calls log their DTLS-SRTP parameters.
- OneDrive and SharePoint: **Open in app** handed a file of any type to the
  desktop's app for it, so a shared `.desktop` entry, script or web page
  could reach `xdg-open` from one click. It now opens only documents and
  viewers' kinds (Office files, PDF, pictures, text, sound and video), as a
  meeting attachment's Preview does; anything else can be downloaded
  (TASK-0528). docs/security/input-validation.md lists every input OST
  takes from outside and what validates it.
- Meetings: a participant could hide from OST's People pane and stage by
  marking their own endpoint hidden. Only bots can be hidden now, as in
  Teams (TASK-0501).
- Supply chain (TASK-0514): every release now carries CycloneDX SBOMs
  (`ost-desktop-<version>.cdx.json`, `teams-cli-<version>.cdx.json` and
  `ost-<version>-bundled-libraries.cdx.json` for the AppImage's bundled
  libraries), listed in `SHA256SUMS`, attested, and bound to each package by
  SBOM attestations; the signed attestation bundles are attached as
  `ost-<version>.intoto.jsonl` for offline verification. SECURITY.md
  documents the provenance's SLSA level (Build L2), the verification
  commands and the dependency policy. OpenSSF Scorecard runs weekly,
  Dependabot proposes weekly updates, and the dependency audit also runs
  daily on `main`.
- The Loop host's lock file moves `ws` to 8.23.0 (GHSA-37g9-w4hg-h9qr). It
  was never part of the bundled `fluid-loader.js`, which is unchanged.
- `serde_json` moves to 1.0.157, which fixes RUSTSEC-2026-0649 (a
  `RawValue` read from a map skipped JSON validation) and
  RUSTSEC-2026-0650 (parsing a value from untrusted input could overflow
  the stack).
- Fixes from an independent security, performance and code-quality
  review of 0.4.2, each checked by hand first:
  - Message text shows as plain text everywhere (about 1,850 labels), so
    markup someone types can't load pictures; rich text is escaped where
    OST builds it (TASK-0459). One HTML sanitizer, built on the HTML
    standard's tokenizer, cleans every remote HTML field outside chat
    messages: calendar and event bodies, meeting info, Copilot answers,
    status notes, app link and connector cards (TASK-0508).
  - Calls: a compressed SDP offer that is empty, truncated or huge can't
    hang or exhaust OST; SRTP has a replay window and handles sequence
    rollover; bandwidth feedback counts only authenticated packets
    (TASK-0454). Recording, transcription and Copilot commands go only to
    the meeting's own recorder, call links get a token only on Microsoft's
    call services, and remote control input is applied only while you've
    granted control (TASK-0460).
  - Network input: no panics on multi-byte text at slice edges in
    messages, percent-decoding, Retry-After or logs (TASK-0456).
  - Apps: nested app sign-in mints tokens only for trusted origins; the
    print hook, Immersive Reader and the OneDrive Copilot pane check where
    their content goes (TASK-0462). App sign-in windows match domains with
    a URL parser; session cookies are no longer written to disk; and
    release builds ignore Qt WebEngine's remote debugging and Chromium
    flag variables, except a few GPU workarounds (TASK-0483).
  - Teams Rooms remote sessions end with their meeting and limit wrong
    pairing codes; Better Together and `msteams:` links are checked
    (TASK-0464).
  - Sign-in: a refresh that finishes after Sign Out no longer signs you
    back in, and a personal account's rotated refresh token is kept
    (TASK-0471). SharePoint token audiences are checked with one URL
    parser; downloads that carry tokens use one shared client with size
    caps; logs redact more (TASK-0458, TASK-0500).
  - State files OST writes (outbox, settings, accounts, caches) are
    owner-only and written under a lock, so two saves can't tear a file
    (TASK-0479).
  - Native code: every `unsafe` block is documented and audited
    (docs/security/unsafe-audit.md); C++ exceptions can't unwind into
    Rust; FFmpeg and video frame sizes are checked; a weekly job runs the
    tests under ASan, UBSan and Miri (TASK-0472, TASK-0509).
  - 18 fuzz targets cover every parser of network and peer input (SDP,
    SRTP, STUN, RTP and RTCP, Trouter, HTML, cards and more), with a
    weekly fuzzing workflow (TASK-0466).
  - Release builds no longer contain the test harness's timers
    (TASK-0482).
  - docs/security has a STRIDE threat model, the personal data flows and
    a hardening guide for organizations (TASK-0465).

### Changed

- Faster than Teams desktop on every speed metric of the 0.5.0 scoreboard
  (docs/perf/benchmarks.md, measured 2026-12-05: OST on a 4-core laptop,
  Teams desktop on a 6-core Windows 11 PC, medians of 5 runs):
  - start to the chat list: 2.22 s against 6.16 s cold, 1.43 s against
    5.84 s warm;
  - opening a 1:1 chat 73 ms against 582 ms, a group chat 111 ms against
    589 ms, a channel 224 ms against 422 ms, a post's thread 221 ms
    against 398 ms;
  - a sent message delivered in 250 ms against 794 ms; people search 48 ms
    against 477 ms, message search 468 ms against 732 ms;
  - joining a meeting 483 ms against 1.24 s; a call connected in 2.21 s
    against 2.68 s; OneDrive in 148 ms against 445 ms;
  - CPU at idle 0.1% against 2.8%, and in a call 4.7% against 26.2%;
  - memory: Teams desktop's working set is smaller at idle (see Known
    limits); after 20 chats OST uses less in every measure.
- What made it faster:
  - Start-up: views, menus and pickers are made when first needed; the
    chat list and names are kept from the last run; the chat list no
    longer waits for the sign-in renewal; nothing polls at idle
    (TASK-0455, TASK-0484, TASK-0491, TASK-0505).
  - Conversations: one round of requests, kept messages shown first and a
    keyed message list; a message row is made in 2.1 ms instead of 5.8 ms;
    a pushed message is shown from the push without fetching the chat
    again; a thread makes hover bars and Loop components when they're
    needed (TASK-0457, TASK-0493 to TASK-0496, TASK-0515, TASK-0546,
    TASK-0561).
  - Network: one pooled HTTP client with timeouts, a kept configuration
    and kept tokens; failed answers aren't cached and downloads stream
    (TASK-0458, TASK-0468).
  - OneDrive and SharePoint: listings are kept across runs, thumbnails
    update one tile at a time, lookups are batched, uploads stream, and
    Copy link takes one request (TASK-0470, TASK-0499, TASK-0511).
  - Calls: a call connects when Teams says it was accepted; video is drawn
    on the GPU from YUV frames; the window never waits on a call's
    network request (TASK-0489, TASK-0490, TASK-0497, TASK-0498,
    TASK-0506, TASK-0512). Your voice no longer runs up to a second late
    after a call starts (TASK-0461).
- Less memory in chats with bots' messages (TASK-0575): a bot's picture
  no longer downloads and keeps the whole app catalog, and pictures asked
  at the same time share one download. Opening `OST group test` now
  leaves OST at 649 MB PSS instead of 829–900 MB, and RAM after 20 chats
  is 647 MB instead of 878 MB. GIFs and stickers play from the disk cache
  without keeping their decoded frames, and still loop.
- A smaller AppImage (TASK-0550): 245 MB, down from 277 MB, so it's now
  smaller than Teams desktop's 274 MB installer. It leaves out the Qt parts
  OST never loads: QtTest, the Material, Universal and Imagine control
  styles, five unused QML modules, the serial GPS position plugin and
  Chromium's DevTools front end. It's also compressed harder (zstd level
  22, 1 MiB blocks) and starts as quickly. The tarball shrinks the same
  way.
- Less memory at idle (TASK-0492). A start no longer runs Qt WebEngine: a
  browser sign-in's tokens are renewed over HTTPS with its refresh token,
  as Teams on the web does, and the web view only signs in again silently
  in the hour before that token's 24 hours end, or when Microsoft refuses
  it. Its helper processes start with the first web page you open.
  Illustrations and pictures in views you haven't opened are no longer
  decoded.
- Icons are Fluent UI System Icons, pinned to a Fluent release and checked
  one by one; the icons that were copied from Teams are replaced by
  Fluent's (TASK-0452).
- The app bar as in Teams desktop: pinned apps that don't fit a short
  window move to View more apps; an app opened from View more apps leaves
  the bar when you pick another; View more apps' search is full height
  with a clear button and "No results found"; Shifts has its colored
  tile, and Events and Shifts have filled icons when selected (TASK-0554,
  TASK-0555, TASK-0556, TASK-0558, TASK-0559).

### Fixed

- Calls with Teams desktop: a 1:1 call answered after its first 20 s
  connected without audio or Share, and Leave failed; it now connects when
  the other side accepts (TASK-0478). Sharing after a hold no longer ends
  the call (TASK-0480). With Teams desktop 26334 and later, both sides'
  shares work in 1:1 calls either side places, and Give control is offered
  (TASK-0523, TASK-0524).
- A second call that rang out while you were in a meeting replaced the
  meeting window with "Call ended" (TASK-0481).
- Calls: a failed resume no longer leaves a call stuck on hold, and a
  screen share's portal session closes when the share ends (TASK-0473).
- Loop (More apps > Loop) no longer stays blank (TASK-0551).
- Quitting OST, and the background preload of Calendar and the call
  window, no longer crash (TASK-0510, TASK-0518).
- Calendar: editing a whole series from an occurrence on the other side of
  a daylight saving change no longer moves the series by an hour; a week
  or month with more than 250 events shows them all (TASK-0463,
  TASK-0488).
- Search with a quoted phrase finds results again; a forward without a
  note of its own keeps its reactions and cards; a resent message shows
  once; team settings containing commas save correctly (TASK-0487).
- After a network blip, older chats no longer stay hidden, and emoji and
  card pictures no longer stay blank for the session; folders with more
  than 200 items list them all (TASK-0468).
- When the first push registration failed, no messages or calls arrived
  for up to an hour (TASK-0467).
- Two saves at once could empty the queue of messages waiting to send
  (TASK-0479).
- Reopening a chat after Mark as unread marks it read again, as in Teams
  (TASK-0485).
- The hover bar of a short message, post or reply stays inside the
  message list instead of being cut off at its edge (TASK-0475).
- The app store's checkout works again; two profile cards opened at once
  each show their own person; a late answer for a chat or folder you've
  left no longer replaces what the open one shows (TASK-0477).

### Known limits

These are blocked by things outside OST's control. Each stays tracked in
its task.

- **No AUR packages yet** (TASK-0282, TASK-0284). The `ost` and `ost-bin`
  PKGBUILDs build and install on current Arch, and the release workflow
  publishes them once an AUR account exists. The AUR has closed account
  registration, with no date to reopen. On Arch, use the AppImage or the
  tarball until then.
- **A 1:1 call to a phone number isn't proven** (TASK-0354). Calls' dial
  pad reaches Microsoft, but the test account's phone number is still
  waiting on Microsoft's identity check, so Microsoft answers "No viable
  path" (rechecked 2026-12-06). Ringing a number into a call from its
  People pane doesn't need that number and connects (TASK-0347).
- **Recording with a personal account** (TASK-0390). **Record** always
  opens Plans and upgrades, even with a Microsoft 365 subscription. Seeing
  what Teams does for a subscriber needs a subscribed test account.
- **Personal accounts, not checked against Teams** (TASK-0287; accepted).
  Two parts of Teams for personal use can't be shown with the test
  accounts:
  - the limit on calls from chats with more than 20 people, which needs 21
    accounts;
  - what Microsoft 365 subscribers get.
  OST follows Teams' code for both.
- **Starting a chat with a personal account by email** (TASK-0289).
  Microsoft's people search doesn't return the personal test accounts'
  addresses: their "find me by email" privacy setting doesn't stay on. So
  starting such a chat from a work account isn't checked end to end. Chats
  the personal account starts, and chat requests, work.
- **Standout and Reporter in Teams desktop** (TASK-0342; accepted). When
  you present with Standout or Reporter, Teams desktop draws your camera
  with a black box where the background was cut out. OST viewers draw it
  cut out. Teams desktop cuts a presenter out only when the camera comes
  from Teams' own native media format. Microsoft's media servers don't
  forward that format from OST. OST already sends the same picture as
  Teams' camera does.

One measured loss remains, and it's OST's own to fix:

- **Memory at idle** (TASK-0492). After ten idle minutes, OST keeps
  652 MB resident (549 MB private), against Teams desktop's working set
  of 398 MB (264 MB private). Teams has committed more, 1694 MB against
  OST's 655 MB, but Windows trims most of it out of its working set,
  while Linux leaves a running app's memory resident. After 20 chats OST
  is below Teams in every measure (docs/perf/benchmarks.md).

## [0.4.2] - 2026-12-02

### Security

- Privacy: the video clip recorder could record from the system's default
  microphone instead of the one you chose, and it opened a microphone even
  with the mic turned off (it was only muted). It now opens only the
  microphone you chose (in the recorder, else `OST_MIC_DEVICE`, else
  Settings > Devices) and nothing at all when the mic is off. If the chosen
  microphone is missing, the clip records silence instead of falling back
  to another device. The recorder's Mic menu lists the microphones from
  Settings > Devices and checks the one actually recording (TASK-0425).

### Added

- Licences and notices in every package: `THIRD-PARTY-NOTICES.md` (OST
  desktop) and `THIRD-PARTY-NOTICES-teams-cli.md` now carry every
  dependency's full licence text and copyright lines, the Loop host's npm
  packages, the background-effects model and the assets. The AppImage
  family (AppImage, tarball, AUR `ost-bin`) adds `BUNDLED-LIBRARIES.md` for
  the Qt, FFmpeg and other libraries it bundles, with their sources, the
  LGPL notice and how to replace a library; the Flatpak adds the LGPL-3.0
  and GPL-3.0 texts. The .deb, .rpm, Flatpak, AppImage, tarball and AUR
  packages all install LICENSE and the notices, and the release workflow
  checks each package for them before publishing. The README names the
  project's contributors (TASK-0438).
- A channel reply's compose has Teams' Loop components and its + menu's
  Schedule message, Set delivery options (Standard or Important), Record
  video clip and Meet Now, in the posts list, the post view, thread windows
  and a Threads channel's thread. A scheduled reply waits at the end of its
  thread with "Sending on …", Edit and Delete, also in the post view,
  thread windows and the channel window. An Important reply shows
  IMPORTANT and the red "!" (TASK-0420, TASK-0424).
- Record video clip in the channel window's new post box and reply boxes.
  Closing the window discards a recording under way and any clip not yet
  posted (TASK-0434).
- The posts list and the post view show a reply's Loop component and video
  clip cards, and a post's and a reply's file cards, with Teams' preview
  area (TASK-0421, TASK-0424, TASK-0433).
- Undo on your own deleted post or reply in a channel's posts and its post
  view, for a day after you delete it, as Teams offers it (TASK-0418).
- @ in a channel lists the team's channels (General first, then the
  others) after its people, also in a Threads channel's thread, then Teams'
  automatic Team Owners tag and the team's bots, including those Teams
  offers that aren't installed yet (TASK-0416, TASK-0422, TASK-0426).
- Picking a bot in @ opens its command menu, as in Teams. Typing filters
  the commands, and the menu stays open when you delete the mention
  (TASK-0427, TASK-0444, TASK-0445).
- @ in chats lists the chat's bots. A 1:1 chat offers Copilot and Add agent
  for a bare @, and a group chat lists Everyone whatever you type
  (TASK-0437, TASK-0440).
- @ in the status note lists Teams' suggested people for a bare @ and
  searches from the first letter, as Teams does (TASK-0439).

### Changed

- Mentions go out as Teams sends them: a picked person, team, channel or
  tag is one mention in Teams' read-only form, with nothing after it. A
  space you type after a pick is the only space, and Backspace removes a
  mention a word at a time (TASK-0428, TASK-0435, TASK-0446, TASK-0449).
- The @ list opens and closes by Teams' rule: an @ at the start of a word
  within the last four words opens it, and it follows your typing with no
  length limit, in the compose box and the status note (TASK-0430,
  TASK-0437).
- @ in a chat finds only the chat's members, as Teams, and leaves out Share
  and Add agent where Teams does (chats with a personal-account or SMS
  member, external chats) (TASK-0441).
- Dates read as in Teams: a message less than seven whole days old shows
  its weekday ("Wednesday 8:34 AM"), older ones the date, with the year as
  M/d/yy before this year. Call rows in the post view show their day
  ("Yesterday 9:23 AM Meeting started"). Day dividers, search results, Find
  in chat and Activity follow Teams' own format for each place (TASK-0450,
  TASK-0451).
- The channel window and the post window use Teams' wide layout from 720 px
  wide: cards at most 910 px wide and centred, names and times on one line
  (TASK-0423). File cards are 242 px wide in a window under 1024 px, 320
  from 1024 px.
- The post view lists the "Meeting started" rows of a reply's Meet Now
  where they came, as Teams (TASK-0431).
- Cancelling a scheduled channel reply leaves Teams' "This message has been
  deleted." row in its thread, and the scheduled row has Teams' lines above
  and below it (TASK-0442, TASK-0448).

### Fixed

- A file from this device sent in a channel (a post, a reply, a Threads
  channel or the channel's window) now goes to the channel's folder in the
  team's SharePoint library, as Teams sends it, instead of the sender's
  OneDrive (TASK-0421).
- Ending a reply's Meet Now now leaves Teams' "Meeting ended" row in the
  post's thread.
- When the sandbox that runs OneDrive's agent code stops unexpectedly, the
  error says how it stopped (TASK-0419).
- No more binding-loop warnings from the post view, Settings and the chat
  list at start-up (TASK-0432, TASK-0443).

## [0.4.1] - 2026-12-01

### Added

- A .deb for Ubuntu 26.10 (`ost-desktop_<version>-1.ubuntu26.10_amd64.deb`
  and `teams-cli_<version>-1.ubuntu26.10_amd64.deb`), built in Ubuntu 26.10
  against its Qt 6.11, in `SHA256SUMS` and with a build-provenance
  attestation like every release file. The Ubuntu 26.04 .deb doesn't
  install on 26.10: it needs Qt 6.10's private ABI. CI builds the 26.10
  package, installs it with apt and starts the app headless on every change.
- Join on this device, as in Teams: when your account is already in a
  meeting on another device, joining it in OST asks "How would you like to
  join on this device?". Add this device joins with no audio and the camera
  off and leaves the other device in; Transfer to this device moves the
  meeting here and the other device leaves. A device the meeting moves away
  from shows "This device is no longer in the meeting." and closes its
  window, in OST and in Teams.
- "You're in … on another device. Want to join on this one?": Teams'
  banner, with Join call and Close, in the main window, every pop-out, the
  pre-join and the meeting window.
- The pre-join and the meeting window have Teams' title row and menu: Pin
  window on top (Ctrl+Shift+T), a Zoom row (Zoom out, Zoom in, Reset zoom)
  and Report a problem. Every pop-out's menu has the Zoom row too, and zoom
  is one level for every window, as in Teams.
- Open in new window for OneDrive and Calendar in the app bar's menu. Each
  window keeps its own folder or week, and its actions answer in that
  window.
- Communities in the chat list: your Viva Engage communities, which open
  their community page beside the list as in Teams.
- See more in the chat list (20 chats, then 25 more each time, with the
  count of unread chats below; communities 10 at a time), and Teams'
  tooltips on chat, channel, team and community rows.
- Find in Settings searches every setting, not just page names, as Teams
  does: "Category > setting" results that open the page at that setting, a
  clear button, keyboard navigation and Teams' empty state.
- An Activity channel item (reply, mention, reaction) opens its post beside
  the feed, with its replies, Reply in thread, Go to channel, Open in new
  window, Copilot and Find in post, and scrolls to the item's message. A
  message that's gone shows "This message has been deleted." or "Unable to
  find the message".
- Reply in thread in a channel's posts opens Teams' full reply box in
  place, with @ mentions, formatting, attachments and emoji. Several can be
  open at once, and each keeps its draft while the channel updates or you
  switch channels. Esc closes an empty box, and Discard asks first.
- @ in a channel suggests the channel's people: its members for a bare "@",
  then Teams' people search as you type a name, followed by the team, the
  channel and tags.
- Profile cards show when someone is next free ("Free at 8:00 AM", "Free
  on 11/30", out of office), their work hours and local time, and "Last
  seen" for Away and Be right back as well as Offline. The Profile tab has
  Teams' two-column contact information with Copy.
- Presence on the pictures of channel posts and replies.
- A channel with no posts shows Teams' welcome picture and text.
- Phone-number calls in the Calls history: named by the number, with Teams'
  picture and External badge, Call back, Add to speed dial, Add contact,
  Block / Unblock and Report call. Report a concern offers to block the
  number.
- Loop components in a meeting's chat pane and in a chat's pop-out window.

### Changed

- Meeting chats read as in Teams: "Meeting started" while the meeting
  runs, "joined the conversation." for someone who joins by themselves, the
  meeting's chat settings ("Chat has been turned on for this meeting."), and
  the Attendance card only where Teams shows it (organizers, five minutes
  after the end, not in a chat of one or two people). The meeting pane's
  compose box is compact, as Teams'.
- More ▸ Facilitator turns Facilitator on and off; its chevron holds Enable
  voice. The Meet now name box is Teams' input box.
- Calendar: on a Sunday, Work week shows the coming week. Tiles show the
  organizer and location as Outlook does, and all-day bars show them too.
  In a narrow window, Today, Meet now and New become icons below 1000 px,
  the side pane folds into an overlay, and toolbar items go into "…" in
  Teams' order. Today's icon points toward today when it's out of view.
- Menus open where Teams opens them: below their button, or above it when
  there's no room, and never off the window. A channel row's menu has
  Teams' items. Settings and more, Feedback and the profile flyout close
  with Esc or a click outside, and switching apps moves the keyboard into
  the new app.
- OneDrive at narrow widths: the side pane hides below 1024 px, the filter
  pills fold to icons or one "All ▾" menu, and the dropped columns'
  activity, people and dates move into the Name cell, as in Teams. Agent in
  the file type menus has the colour Copilot icon, and View more apps has
  Teams' app tiles.
- Activity opens its newest item when you open it, and reply items read
  "replied to message" or "… in a thread" as in Teams, with "This message
  has been deleted." for a deleted message.
- Mentions comes from Teams' own mentions list, with Teams' rows, Save,
  Mark as read / unread and Go to conversation. Quick views show times as
  Teams does (the time today, else the date), and Saved and Followed
  threads have their chat's picture.
- A message's ··· menu lists its secondary items by how often you use
  them, the same order Teams shows.
- Building from source: an unchanged desktop build no longer reruns its
  build script and rebuilds all the QML each time, and adding a QML or
  JavaScript file rebuilds as it should.

### Fixed

- The chat list's filter pills keep Teams' order (Meeting chats and
  Communities could come first).
- The Chat badge no longer counts hidden breakout room chats.
- Any kind of new message makes a chat unread, as in Teams, and a group
  chat you left stays in the list with its unread state.
- "Seen" no longer shows when some members have read receipts off, and Read
  by counts the chat's members. Mentions no longer shows an unread mention
  as read, or mentions from a deleted team's channels.
- Clicking a channel's or team's ··· no longer opens the channel or folds
  the team as well, so Esc closes its menu. Calendar event cards take the
  keyboard, and Esc puts it back on the event.
- App bar tooltips are no longer hidden behind the panes.
- An org-wide team's General no longer shows "Unknown user added … to the
  chat." for every member change.
- Other people's deleted posts and replies in a channel show Teams'
  "This message has been deleted." instead of disappearing, in the channel
  and in its post view. A reply that was sent twice shows once.
- Go to today in the calendar's "…" menu has its icon.

### Security

Follow-ups to a public review of 0.2.1 (TASK-0412):

- Signing out of your first account while other accounts stay signed in
  now deletes its web profile (cookies, local storage, IndexedDB, cache,
  service workers) as its window closes, instead of at its next start.
  Other accounts' web profiles are untouched.
- Release builds no longer contain the test harness's QML: the script
  runners that evaluated JavaScript from harness launch flags
  (`--cal-page-steps`, `--loop-steps`) and the QtTest-driven checks are
  compiled only with the `test-harness` feature, and CI checks that the
  release build leaves them out. The engine's traffic-dump and endpoint
  override variables (`OST_TROUTER_DUMP_DIR`, `OST_DUMP_RTP`,
  `OST_DUMP_MIC`, `OST_PICKER_DEBUG`, `TEAMS_EPCONV_URL`) only work in
  test-harness builds.
- The Flatpak no longer has access to the session's Secret Service
  (`--talk-name=org.freedesktop.secrets` is gone). It keeps the sign-in
  sealed with a secret of its own from the desktop's Secret portal
  (GNOME Keyring, KWallet). After updating, sign in to the Flatpak once
  more, then delete the old keyring entry, which the sandbox can no longer
  reach: `secret-tool clear service ost username
  teams-tokens@io.github.RandyNorthrup.ost` (the log names it too).
- Logs redact JSON fields by name (any `…token`, `…secret` or `…password`
  key, `Authorization`, `sig`, `client_secret`…, also in JSON inside a
  string or in a body cut short), meeting passcodes, sharing links
  (`/:w:/…`, `1drv.ms`, `?e=`, `?share=`) and `authkey`. The log file also
  masks e-mail addresses, phone numbers, names and message text, and is
  created owner-only (0600). Qt's and QML's own messages (which went to
  stderr unredacted) now pass through the same redaction; stderr of a
  release build started from the desktop (kept by the session's journal)
  masks people as the log file does. A calendar test hook no longer prints
  calendar replies (people's addresses) outside `--cal-test`.
- The Bluetooth headset call setup's documentation says that nothing runs
  it for you and how to undo it by hand; the PipeWire notes no longer say
  `--yes` skips the ModemManager question (it never did).
