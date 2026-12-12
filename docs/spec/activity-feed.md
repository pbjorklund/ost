# Activity feed items — Teams desktop behaviour (spec)

Source: Teams 26304's shared worker (`precompiled-shared-worker-*`, its
activity processors), its activity renderer (`262631-*`), the apps'
manifests (`/beta/users/apps/batchedDefinitions`), and ost-test1's and
OST Test 2's feeds, compared item by item with Teams on winpc
(2026-11-22, TASK-0245).

## Apps' activities (`activityType: msGraph`, GraphActivityProcessor)

- **Shown only when Teams can word it** (isMessageValid): the app's
  definition is there; its `activities.activityItems` has an entry whose
  `type` equals the activity's `activitySubtype` (ignoring case, e.g. Audio
  Recap's `RecapPodcastReady`); every `{name}` in its `templateText` but
  `{actor}` is in `activityContext.templateParameters` (JSON text); the
  activity's `customTapAction` is a URL; and its `sourceThreadId`, if any,
  can be read. Apps in ECS's appsDisallowedForActivities are left out.
- **Who**: `activityContext.attributedToActor` ({Id, DisplayName}) stands
  for the sender when it is there.
- **Headline**: the templateText with each `{name}` replaced (first
  occurrence) by that parameter, then `{actor}` by who did it. ost-test1's
  and OST Test 2's feeds hold:
  | app | type | templateText | shown |
  |---|---|---|---|
  | Q&A (5db56dd0) | teamsQnAEnabledForMeeting | Q&A is enabled for this event. Ask your questions! | as is |
  | Meeting Recaps (981bbfd0) | recapIsReadyV2 | Recap ready: {subject} | Recap ready: OST TEST 73 agenda |
  | Audio Recap (d4288b02) | RecapPodcastReady | {title} | Audio recap ready: OST TEST 212 recap long |
  | Teams (2a84919f) | invitationAccepted / invitationSent | {actor} accepted an invite that needs approval / {actor} invited your team to a shared channel | OST Test 2 accepted an invite that needs approval |
  | Calendar (ef56c0de) | privateMeetingUpdated | {actor} updated | OST Test 1 updated |
- **Second line** (`activityContext.location`, JSON): `Custom` as is, with
  Teams' date markup worded (renderer module 542284): `<DateTimeRange>`
  → "Nov 20, 8:23 PM - 9:02 PM" (the end's date left out on the same
  day, the year only when not this year's), `<DateRange>`, `<DateTime>`,
  `<Date>`; `GroupChatId` → the chat's topic ("Event Group Chat: {topic}"
  for an event's backroom chat, "Planning Group: {topic}" for a
  meeting's); `TeamId` → Team › Channel.
- **Preview**: `messagePreview` (14 px NeutralForeground3).
- **Picture**: the app's icon (`activityContext.iconUrl`, else the
  definition's `largeImageUrl`), 32 px in Teams' app-icon squircle on
  #FAFAFA, with no kind badge.
- The other-accounts hub lists them with the actor's initials picture and
  the Apps glyph (16, brand) on its white disc.

## Channels

- A mention or reaction in a threads-layout channel
  (`activityContext.chatModalityType` "Conversational") on a reply
  (`sourceReplyChainId` ≠ `sourceMessageId`) reads "{name} mentioned you in
  a thread" / "{name} reacted to your message in a thread".
- A bot's activity names its app (`sourceAppDisplayName`, e.g. "OST TEST
  channel Agent") and shows the app's icon.
- The place is "Team › Channel" (Teams' MM): the conversation's
  `spaceThreadTopic`, then the channel's topic — a team's first channel's
  `topicThreadTopic`, else "General"; "Unavailable conversation" when the
  thread can't be read.
- teamMembershipChange / teamShareTeamOwnerNotify: "{name} shared a channel
  with your team".

## Replies and deleted messages (TASK-0401; Teams 26304, winpc 2026-11-29)

- A reply in a channel (activityType reply / replyToReply,
  ChannelActivityProcessor `Pd`) reads "{name} replied to message"
  (activity_feed_title_reply), or "{name} replied to message in a thread"
  (activity_feed_title_reply_thread) when the channel is threads-layout and
  the message isn't the thread's first (`mo`: chatModalityType
  "Conversational", sourceReplyChainId ≠ sourceMessageId). A reply in a
  threaded chat (replyInChat, ChatActivityProcessor) always reads "… in a
  thread". Teams has no "replied to your message".
- An activity whose `messagePreviewTemplateOption` is "deleted" shows
  "This message has been deleted." (activity_feed_message_deleted) as its
  preview, in italics (the slice's messagePreviewStyle ITALIC). OST uses
  only that template option: Teams also tags app and membership items
  "previewUnavailable" while they carry a preview of their own.

## Opening Activity (TASK-0401; winpc 2026-11-29)

- Each time Activity opens (the main window's app bar, the Activity
  window), its newest item is selected and opened beside the feed — also
  after another item was open and you came back from another app. A feed
  still loading opens its newest item when it arrives.

## A channel item opens its post (TASK-0409; Teams 26304, winpc 2026-11-30)

- A channel's reply, mention or reaction opens beside the feed as Teams'
  post view (the channel L2 on `sourceReplyChainId`, or the message itself
  when it is the post), not the channel: the entity header (61 tall,
  #FAFAFA) with the team's picture (32) at 20, the channel's name (14/20
  semibold; "General" translated) 9.7 down — Teams' channel title button:
  a pointer over it, a click goes to the channel — and under it the
  post's subject or meeting title (12/16 #616161), else "Post by
  {author}". At the end, in the main window: Go to channel and Open
  conversation in new window, a divider, Open Copilot, Find in post and
  More (Follow / Unfollow thread, View Copilot history), as from a
  channel's "See details". The Activity window (a secondary window) has
  no Go to channel or Open in new window.
- The post and its replies, then "Reply in thread". Teams' runway pads the
  card 30 in and 7 down, or 88 in and 20 down where the view (its
  slot-container) is at least 720 wide (at 1280 the view is 832 wide:
  card 656). Wide, the post's time sits on its name's line (name 21.8
  down, the time 10 after it, 25.1 down); narrow, under it (13.4 and
  33.4).
- A deleted reply is only the tombstone: "This message has been deleted."
  (14/20 italic) 48 in and 9 down, 38 tall, with no picture, name or time.
- The item's message is the view's deep link (MessagePane
  `_handleDeepLinking`): loaded, it is scrolled to the middle of the view;
  deleted, a banner over the thread says "This message has been deleted."
  (messages_deleteSingleMessage); missing, "Unable to find the message"
  (messaging_deep_link_failure). The banner is 39.3 tall on #F0F0F0
  between 0.67 #E0E0E0 lines, its text 12/17.14 #424242 16 in, with Close
  notification (28 square, dismiss 16) at the end.
- A threads-layout channel's item shows its thread as a chat under the
  same header (its subtitle the thread's first message) with the "Send
  to: thread only" compose, as Followed threads does.
- Go to channel opens Chat on the channel, scrolled to the post.
- The thread's data: a posts channel's reply chain keeps everyone's
  deleted messages (the chat service gives them with `deletetime` and no
  content) for those tombstones; a threads channel's thread, shown as a
  chat, drops them as a chat does. A message stored twice with the same
  sender and `clientmessageid` (a retried send) shows once, as Teams keys
  messages by clientmessageid.

## The feed's header, filter and calls (Teams web as ost-test1, 2026-11-27)

- **··· (More options)** opens below its end: Mark all as read (glasses
  icon, its shortcut Shift+Esc at the end: Teams' MarkAllAsReadInActivity,
  the same action with no confirmation) and Notification settings (gear;
  Settings ▸ Notifications and activity).
- **Filter** (magnifier; "Show filter text box (Ctrl+Shift+F)" / "Close
  filter text box (Ctrl+Shift+F)", filled brand while open; Ctrl+Shift+F in
  Activity is Teams' OpenLeftRailFilter and toggles it): a 32 px box 16 in
  and 72 down over the pills, which stay and move down 47; Fluent's
  filled-lighter shadow box, no icon, "Filter by name or group name" 13 in,
  a 2 px brand line under it while focused, Clear filter text (24 px, 6
  from its end) once there's text. It matches any line of a row
  (headline, preview, where), case-insensitively, and marks each match
  (`feeditem_search_highlight`: colorPaletteMarigoldBorder1 — #F9E2AE,
  dark #EAA300 — in NeutralForeground1 at regular weight); none: "We
  didn't find any matches."
- **A missed call or voicemail** (activityType call, subtype missedCall /
  voicemail; navigation target `calls`) opens the Calls app beside the
  feed — its header and History without the dial pane — with History's
  filter set to Missed (Voicemail for a voicemail): Teams' calls list
  entity command with `defaultFilter` MissedCalls / Voicemail. Call and
  Chat on the row still call back and open the chat.

## OST

`src/api/activity.rs`: `parse_feed` words what it can and marks the rest;
`feed` then asks the apps' definitions and the threads (once per session
each) and drops what Teams would. ActivityView draws the app icon and
Team › Channel; Theme.qml's `activityPlace` words the date markup.
A channel item's post view is Main.qml's `activityPostView` (PostThread in
the pane, with `deeplinkId`) and, for a threads-layout channel,
`activityChat`; the item's `reply_chain` and `threaded` come from
activity.rs. Harness: `--activity-post-test`.

## Banners for new Activity items (TASK-0634; Teams 26304 shared worker)

Teams decides a banner for each new feed item in its toast resolvers
(`X1t` maps a channel item's type and subtype, `JUt`/`vTe` filter it,
`Ext`/`GJ` for chats, `r1t`/`HUt` for apps). OST's
`api::activity::banner_wanted` follows them:

- Read items, deleted ones, items older than five minutes and items while
  notifications are paused (`temporarilyPauseUntil`) don't banner.
- A channel item's `activityContext.displayBannerV2` ("true"/"false") and
  then `displayBanner` decide first; "GNS" or none falls to the settings.
- Settings (userPersonalSettings.toastSettings, Teams' defaults when
  unsaved): reaction `Like`, reply `Reply`, replyToReply `ReplyToReply`,
  @team `Mention_Team`, @channel `Visible_ChannelMention_v2`, tag
  `Mention_Tag`, a followed channel's new post `Visible_ChannelNewMessage_v2`
  (always in a threads-layout channel), its replies
  `Visible_ChannelReplyMessage_v2`, shared-channel changes
  `TeamMembershipChange_<Subtype>` (added to a team: no banner), DLP
  `DLP_NotifySender` / `DLP_Warning`; a chat's reaction `LikeInChat_v2`.
- An app's item (msGraph) banners unless userGraphSettings[app] turns its
  subtype's toast off or the app's notifications off.
- Personal @mentions and chat messages banner from the message itself (as
  Teams' chat path), so their feed items don't banner twice.

The banner reads the item's headline over its place ("Team > Channel")
and the preview; clicking it opens the item in Activity. Mute all, calls,
presence (Do not disturb) and the desktop's Do not disturb (when opted in)
hold it as they hold chat banners.
