# Add a tab, and a meeting chat's tabs — Teams desktop behaviour (spec)

Measured on the Windows Teams desktop app on winpc, signed in as ost-test1,
on 2026-11-16, through the WebView2 debugger (CSS px, the window at 1280 x
680, devicePixelRatio 1.5). Requests were captured from the page and its
web worker while adding and removing a website tab in **OST group test**
and in **OST Test Team › General**. Module ids are from build 26276.513's
bundles (454179 tab list, 62752 platform-modal in-context Store, 811630 /
143369 the in-context Store's data, chat-app `Zv` / `ny` the chat tabs).
OST: `api::tab_add`, `api::store_content::{IcKind, ic_collections}`,
`AgentStore.qml` (tab mode), `TabConfigDialog.qml`, `BreakoutTab.qml`,
Conversation.qml's "+".

## The "+" (add-tab-button, module 454179 `$t`)
- After the tabs and "+N": a transparent Fluent button, 32 x 60.3, padding
  5, `role=tab`, aria label and tooltip **"Add a tab"**
  (`add_tab_aria_label`, tooltip below, 2 away).
- The 20 px AddSquare: regular, #424242; hovered (and while its menu is
  open) the filled glyph in brand #5B5FC7.
- It shows in group chats, 1:1 chats, meeting chats and channels.
- **Chats and meeting chats**: it opens the Add a tab picker at once.
- **Channels** (`extraAddTabActions`): a menu first (`add-tab-menu-item-*`),
  1 below the button, 128.7 wide (items 32 tall, a 20 px icon at 6, the
  label at 30, 14/20 #424242):
  1. New page (`addChannelPage`, the Loop glyph);
  2. Existing page (`linkChannelPage`, Link);
  3. New list (`addNewList`, the Lists glyph);
  4. Existing list (`linkExistingList`, the table-link glyph);
  5. Apps (`defaultAddTabAction`, `add_app_label`, Apps) — the picker.

## The picker (in-context Store, Tab capability; `ic-store-content`)
The same dialog as "Add agent" (store.md §3), with Tab's own content:
- **Dialog**: "Add an app", 901.3 x 647.3, radius 8, white, shadow 64.
- **Search**: "Search for apps", 802.7 x 30.7 input at (33.3, 33.3), the
  20 px search icon at 838.
- **Grid** (`in-context-grid`, `InContextStoreGridAppsRenderer`): your apps
  that have a tab here, as 104 x 100 cells (100 x 96 buttons, radius 6; a
  48 px round icon on #FAFAFA 8 down, the name 12/16 #242424, one line at
  70 or two at 62), centred in the 834 px area (margin 2rem 1.6rem 2rem 0).
  - With more than 5 apps it shows 4 and **See all** (a 49.3 px box,
    0.67 px #D1D1D1, radius 4, white, the 16 px grid icon), which shows
    them all (8 a row, the last row centred) and **See less**
    (`inContextStoreAppsMinCount` 7, less 3 off the desktop view).
  - **Which apps**: the conversation's apps with a state there — the
    worker reads `GET {mt}/beta/chats/{thread}/apps/definitionsv2` (also for
    a channel's thread; six pages of 600 with `x-ms-continuation`, each
    app with its `state`: Website and PDF are InstalledAndPermanent there
    though not among your entitlements, Viva Learning, yours only, has
    none) plus, in a channel, the team's apps — in states other than NotInstalled,
    InstalledAndHidden, InstalledAndDeprecated, Featured; Pages
    `5ae80e49-…` filtered out) with a configurable (gallery) or static tab
    whose `scopes` hold the install scope (GroupChat for chats, Team for
    channels) and whose `context`, when it has one, holds the place's
    (`privateChatTab`, `meetingChatTab`, `channelTab`) (module 143369 `V`/`ie`).
  - **Order**: most recently used first (`GET {mt}/beta/users/apps/usage`
    → `appsMru`, `enableAppUsageRecordingWithTimeStamp`; module 143369
    `v8`), the rest in their own order. Using an app moves it first: after
    adding a website tab Website led both grids.
  - Seen for ost-test1. OST group test: OneNote, Whiteboard, Website, PDF,
    Visio, Word, Excel, PowerPoint, Power Apps, Power BI. General:
    OneNote, Whiteboard, Planner, PDF, Website, Visio, Word, Excel,
    PowerPoint, Loop, SharePoint Pages, SharePoint, Forms for Microsoft
    Teams, Power BI, Lists, Power Apps, Workflows.
- **"Add a new app"** (16/16 semibold #424242) on a centred rule, 20 under
  the grid.
- **Collections**: `inContextStoreCollectionIdsOverwrite.Tab` (tenantapps,
  suggestedapps, abctab4, popularapps, abctab1, productivity, abctab2,
  abctab3, microsoft, education), each with the apps that have a tab here
  (not the grid's), shown with at least 6 such apps; cards as Add agent's.
  - OST group test: Popular on Teams, Productivity tools, Idea boosting
    tools, Education.
  - General: Agents we love, Popular on Teams, Productivity tools, Manage
    tickets effectively, Idea boosting tools, Built by Microsoft, Education.
- **Footer** under a 0.67 px rule at 574.7: Manage your apps
  (`in-context-store-manage-apps-btn`, 32 x 31.3) 32 in, then Close (96,
  outline) and Get more apps (118.8, brand) right-aligned 32 in, at 595.3.
- A grid app opens its **tab configuration**; a collection's app opens its
  details (Add, then its configuration).

## Tab configuration (platform-modal app-configuration dialog)
- 600 wide (593.3 tall for Website, 595.3 for PDF), padding 24, radius 8,
  shadow 64.
- **Header** (`platform-app-config-header`) at (24.7, 32.7), 43.2 tall: the
  app's 36 px round icon on #FAFAFA; its name (h2, 14/20 semibold) at 72.7;
  **About** (96 x 31.3, transparent, 14 #4F52B2) at 447.3 and Close
  (`platform-app-configuration-header-close-button`, 32 x 31.3, dismiss 20
  #424242) at 543.3.
- **Footer** (`platform-app-config-footer`) at 526.7: a checked checkbox
  and **"Post to the chat about this tab"** ("…to the channel…" in a
  channel; 14/20, label padding 8 8 8 4), **Back** (96 x 32, outline, back
  to the picker) and **Save** (96 x 32, brand; off: #F0F0F0 with #BDBDBD).
- **Website** (`com.microsoft.teamspace.tab.web`) is drawn by Teams:
  - a message bar (`app-configuration-message-bar`) at 91.9: 550.7 x 32.7,
    #F0F0F0, 0.67 #D1D1D1, radius 4; the filled 14 px info icon, "This site
    will be added as a tab and open in a browser window." (12/16
    semibold), and a close button;
  - **Tab name** (14/20) at 140.6 over a filled field at 160.6 (550.7 x 32,
    #F5F5F5, radius 4, text at 12, brand focus line), "Website" at first,
    with a 20 px validity icon 10.7 from its end: CheckmarkCircle filled in
    #5B5FC7, or ErrorCircle filled in #BC2F32;
  - **URL\*** at 222.6 over its field at 242.6 (no icon while empty); an
    invalid URL puts **"That isn't a valid URL."** (14/20 #D13438) at the
    label row's end and turns Save off. Tried: `https://example`,
    `https://x`, `https://localhost`, `https://example.com/x?y=1` pass;
    `http://…`, `example.com`, `www.example.com`, `HTTPS://example.com`,
    `https://`, a space anywhere, `<` or `%` in the host fail;
  - the hint (12/16, weight 200) at 284.6: "*Make sure you're only linking
    to sites that start with 'https://' and contain trustworthy web
    content. That way, you and your team can stay secure."
- **Other apps** (OneNote, PDF, …): the app's configuration page in an
  iframe at (24.7, 75.9), 550.7 x 452.8 (PDF: the OneDrive file picker);
  the page turns Save on through TeamsJS.

## What Save sends (captured)
Both a chat's and a channel's tabs live in the conversation thread's
properties (`tab::{guid}`), set through the chat service:
1. `PUT {chatsvc}/v1/threads/{thread}/properties?name=tab::{guid}` with
   `{"tab::{guid}": "<tab JSON>"}`. The tab JSON, in this key order:
   `{"id":"tab::{guid}","order":110000,"definitionId":"com.microsoft.teamspace.tab.web","directive":"webpage-tab","type":"tab:","settings":{"url":"https://example.com","websiteUrl":"https://example.com","dateAdded":"2026-11-16T07:55:18.702Z"},"name":"Website"}`.
   The order is the worker's (`last > 100000 ? last + 10000 : 110000`):
   110000 in both (General's Page is 10, Notes 10000).
2. With "Post to … about this tab": `POST
   {chatsvc}/v1/users/ME/conversations/{thread}/messages`, Text **"I added a
   tab at the top of this chat. Check it out!"** ("…of this channel…"),
   `properties.files` holding the tab as a `deeplink` file (as Start
   conversation's post, channel-tabs.md).
3. The same PUT with `"replyChainId":"<the post's id>"` added at the end.
- **Remove** (Want to remove this tab? › Remove), chats and channels alike:
  `PUT …/properties?name=tab::{guid}` with `{"tab::{guid}": null}`.
- The chat then shows the post: "I added a tab at the top of this chat.
  Check it out!" with the tab's card (`deep-link-chiclet-{name}`: #FAFAFA,
  0.67 #F0F0F0, radius 4, padding 7 3 7 11, the 38 px icon, the name 14/20
  semibold at 60.7).

## Another app's tab (measured in Teams on the web, 2026-11-16)
OneNote in OST group test (its notebook "OST Notebook"), the requests
read in Teams' page and worker (createPlatformTab, worker module 707328):
1. Save → the page's `settings.setSettings` and `settings.save.success`
   (app-host.md).
2. `PUT {chatsvc}/v1/threads/{thread}/properties?name=tab::{guid}`, the
   property in this key order:
   `{"id":"tab::{guid}","order":110000,"definitionId":"0d820ecd-…","directive":"extension-tab","name":"OST%20Notebook","type":"tab:","settings":{"subtype":"extension","url":"<contentUrl>","websiteUrl":"https://m365.cloud.microsoft/launch/onenote?auth=2","entityId":"3604df1d-…","dateAdded":"2026-11-16T15:10:41.974Z"}}`.
   The settings are `{subtype: "extension", url: contentUrl, removeUrl,
   websiteUrl, entityId, dateAdded}`; what the page didn't give is left
   out (OneNote gave no removeUrl). The order as Website's.
3. **The name** (module 850195 `l`) is the page's suggestedDisplayName,
   stored URI-encoded (`encodeURIComponent`, "OST%20Notebook") and shown
   decoded; when another tab here has that name (case-insensitive), "
   (n)" goes after it, one more than the highest taken ("OST%20test%20list
   (1)").
4. With "Post to the chat about this tab": the same post as Website's, its
   `fileName`/`title` the stored (encoded) name, then the PUT again with
   `replyChainId`.
5. The dialog closes and the new tab opens (its contentUrl framed,
   frameContext `content`); `POST {mt}/beta/users/apps/activity/{app}/`
   `{instanceId, channelId, lastViewTimestamp}` records its use.

## A channel's New page, Existing page, New list, Existing list
Measured in OST Test Team › OST test channel (Teams' module 987977
useChannelPagesTabActions / useChannelSpListsTabActions, the worker's
createPlatformTab):
- **New list** / **Existing list**: no dialog; Teams adds a Lists tab
  (`26bc2873-6023-480c-a11b-76b66605ce8c`, displayName "Untitled list")
  at once, no post:
  `{"id","order","definitionId":"26bc2873-…","directive":"extension-tab","name":"Untitled%20list","type":"tab:","settings":{"subtype":"extension","url":"https://{teamSiteDomain}{teamSitePath}/_layouts/15/teamsappstartup.aspx?launch=create&theme={theme}&locale={locale}&app=teamslist&teamId={teamId}&channelId={channelId}&ringId={ringId}&sid={sessionId}&asid={appSessionId}&userTeamRole={userTeamRole}","dateAdded"}}`
  (`launch=existing` for Existing list; ECS channelSpListNewListUrl /
  channelSpListExistingListUrl), and opens it. SharePoint's page ("How
  would you like to start?": List, Form, Gallery, Calendar, Board,
  Import from…; Existing: "Add an existing list", Paste a list link, Or
  select a list from the team) makes or picks the list and calls
  `settings.setSettings [{entityId: "", contentUrl: "…/_layouts/15/
  FileBrowser.aspx?…&scenario=Lists…", suggestedDisplayName}]`. Teams
  rewrites the property in place (updatePlatformTab, worker module 548096
  `C`): keys kept in their order, `settings.url` and `entityId` set
  (`entityId` added at the end), the name stored as above ("Untitled
  list" → "OST%20test%20list"; the same list picked again became "OST
  test list (1)"); then beforeUnload / readyToUnload / load to the cached
  frame. Lists' runtime: no deeply nested NAA.
- **Existing page**: Teams' "Add an existing page" (paste-loop-modal), 600
  wide, radius 8, padding 16 24: "Add an existing page" (h2 20/28
  semibold) at 17, "When you add a page, everyone in the channel can
  access it." (12/16 #424242) at 48, a 550 x 32 "Paste a link" field at
  81; New Page (outline) left, Cancel and Add page (brand; off until
  there's a link) right, 96 x 32, at 137 (186 tall). Add page looks the
  link up (`GET graph/v1.0/shares/u!{link}`, the channel group's access
  checked) and shows the page's card (550 x 64 at 137: the Loop icon, the
  name 14/20 semibold, "Last edited by {name}" 12/20 semibold #424242,
  "Open in Loop" 32 x 32), the button now Confirm (274 tall). Confirm:
  `POST {site}/_api/v2.1/drives/{drive}/items/{item}/createLink
  {"type":"edit","scope":"organization"}`, then
  `{"id","order","definitionId":"5ae80e49-…","directive":"channel-page-tab","type":"tab:","settings":{"componentUrl":"<the new link>?nav=<the pasted link's nav>","isLieChannelPageTab":false,"isTabNameSynced":true,"dateAdded"},"name":"Loop%20paragraph"}`
  (the name last), and the tab opens.
- **New page**: Teams adds the Page tab first,
  `{"id","order","definitionId":"5ae80e49-…","directive":"channel-page-tab","type":"tab:","settings":{"isLieChannelPageTab":false,"isTabNameSynced":false,"creatorUserMri":"8:orgid:{me}","dateAdded"},"name":"Untitled%20page"}`,
  opens it, and Loop's page container (chat-tabs.md, the same host as a
  chat's Notes) makes the page: `POST {site}/_api/v2.1/drives/{drive}/
  items/root:/{channel folder}/Loop paragraph.loop:/opStream/snapshots/
  snapshot?createLinkScope=default&createLinkRole=edit` with the new
  container's summary; Teams then sets the tab's `componentUrl` (the
  property without `creatorUserMri`).

## A chat's own tabs
- They follow the built-in ones; in OST group test the website tab went
  under "+1" (the "+" keeps its 32 px).
- The "+N" menu shows such a tab as `tab-item-with-submenu`: its name, a
  0.67 px divider and a 32 x 28 chevron (`tab-item-chevron`, "Has context
  menu") that opens its menu.
- A website tab's menu in a chat: Copy link to tab, divider, Rename, About
  this tab, divider, Remove — no Move left / Move right (a channel's has
  them). In a channel too there is no "Open in browser" for a website tab.

## A meeting chat's tabs (chat-app `Zv`, `ny`)
- Chat, Shared, Recap, then:
  - **Attendance** (`chattabs.attendancereport`): `hasAttendanceReport`;
  - **Breakout Rooms** (`chattabs.breakoutrooms`): for the meeting's
    organizer, not cancelled, not a room's own chat (`scenario`), not a
    town hall template or broadcast;
  - **Q&A** (`chattabs.qna`, the Viva Engage Q&A app
    `5db56dd0-534d-467b-aeda-d622bee2574a`): a scheduled meeting
    (`isScheduledMeeting`: its `meeting` thread property has an `iCalUid`;
    "Meeting with OST Test 1" chats are Meet now, `iCalUid: null`, and have
    none) with `enableMeetingChatYammerQnATab`;
  - **Meeting Whiteboard** (`chattabs.whiteboard`): every meeting.
- Whatever doesn't fit goes under "+N"; an opened one moves out of it.
- Seen: the six "Meeting with OST Test 1" chats: Chat, Shared, Recap,
  Attendance, "+2" (Breakout Rooms, Meeting Whiteboard). "OST calendar
  test: created from OST": Chat, Shared, Recap, "+4" (Attendance, Breakout
  Rooms, Q&A, Meeting Whiteboard).
- **Breakout Rooms** is native (pre-meeting assignment), 892 x 571 under
  the header, no fill of its own (the window's #EBEBEB), padding 14 0 0 21:
  - "Assign participants" (174 x 31.3, its people icon, 14/600; off and
    #F0F0F0 / #BDBDBD, border #E0E0E0, until there are rooms) at (21, 14);
  - the room actions toolbar ("Room action buttons"), 32 x 32 each, 5 apart,
    20 from the right: Add room and Remove (off until there are rooms),
    Room settings;
  - no rooms: centred right of the padding, the picture 220 x 142.3 at
    138.1; "Create breakout rooms" (24/32 bold) at 312.4; "See your rooms
    and set them up the way you want, all right here." (16/22.86) at
    360.4; Create rooms (`create-breakout-rooms-button-main`, brand, 110.3 x
    31.3) at 415.3; Import from CSV (outline, 132.9 x 31.3) at 462.6;
  - Create rooms opens "Create rooms" (600 x 176.7, 20/28 semibold), "How
    many rooms do you need?" with a number field (2), Cancel and Add rooms.
  - Its requests are the breakout room service's without `?newVersion`
    (services-breakout-rooms `g`: none without a version), on the meeting's
    coordinates `{tenant}/{organizer}/19_meeting_…/0`.
- **Q&A** and **Meeting Whiteboard** embed Microsoft's pages in the tab
  (`hwc-iframe`, the tab's full size):
  - Q&A: `https://web.yammer.com/teamsmeeting/teams-meeting/{base64 of
    {"_type":"TeamsMeeting","id":"<base64 of 0#{thread}#0>"}}?client=teams&qnaAppType=native&meetingTenantId={tenant}&entryPoint=chatTab&appSessionId={uuid}`;
  - Whiteboard (app `95de633a-…`): `https://app.whiteboard.microsoft.com/meeting?embed=1&meetingTitle={title}&tabStartTime={ms}&correlationId={uuid}&culture=en-us&enableReactApp=1&isInitiator=1&isEduUser=0&meetingId={base64 of 0#{thread}#0}&teamsEnvV2=prod&client=TeamsModern&userRole=Member&isEU=false&userId={oid}&userTenantId={tenant}&isNAAEnabled=true`
    (it goes on to the board's own address).

## A channel meeting's tabs (its page's "+", measured 2026-11-29)
On winpc as ost-test1, on the organizer's page of "Design review" (OST
Test Team > General), with the WebView2 debugger:
- The page's "+" follows the meeting tabs (Chat, Details, Scheduling
  Assistant, Recap, Attendance, Meeting Whiteboard, Breakout rooms, Q&A)
  and "+N": "Add a tab", 32 wide.
- It opens the Add an app picker at once, launched as Teams'
  ChannelMeetingSchedulingForm entry (bundle 539083 `T`): installationScope
  Team, the team's id, `storeItemFeatures` the team-scope tabs with no
  context or a meeting context (MeetingChat/MeetingDetails/
  MeetingSidePanel/MeetingStage), `tabConfigurationData {messageId,
  scope: "team"}` and `hoistMeetingOptimizedApps`: the grid in the
  recently-used order, then (stable) the meeting apps first (module 828658
  `v8`, 266405 `Uu`: a gallery tab in scope with a meeting context or the
  side panel among its `meetingSurfaces`, or a static tab in scope with a
  meeting context including meetingChatTab). Seen: Word, Whiteboard, Polly,
  Polls, See all (OneNote, PowerPoint, Excel, Visio, Forms, SharePoint,
  Workflows, Planner, Power BI, PDF, Website (Link), SharePoint Pages,
  Power Apps).
- The Website dialog is the chat's, named "Website (Link)", with no "Post
  to …" checkbox (only Back and Save).
- **Where the tab lives: the meeting's channel post.** Save sent
  `PUT {chatsvc}/v1/users/ME/conversations/{channel}/messages/{post}/properties?name=tab::{guid}`
  with `{"tab::{guid}": "<tab JSON>"}`, the JSON as a chat's website tab
  (order 110000 for the first) with the name URI-encoded
  (`"Website%20(Link)"`). The tab then came after Q&A ("+2": Q&A,
  Website (Link)); a website tab opens in the browser, the page staying on
  its tab.
- Its chevron (beside its row under "+N") or right-click menu: Rename,
  About this tab, Remove. Remove asks "Want to remove this tab?" / "The
  Website (Link) tab will be permanently removed." and sends the same PUT
  with `""`.
- OST: `api::tab_add::meeting_post` (`<channel>;messageid=<post>`, the
  tab home), `IcKind::TabChannelMeeting`, MeetingForm's "+" and added
  tabs, MeetingTabDialog (Rename, Remove).
- **Which apps (TASK-0395, Teams 26304 on winpc, its picker read through
  React's props):** the conversation queried is the **team** (`teamId ??
  threadId`, bundle 811630), with `includeUnconsentedApps`
  (`enableUnconsentedMRUApps`, on by default). The worker merges the
  user's *contextless* apps into the team's apps (worker module 37924
  `C`): every app in the usage MRU that isn't a custom app (an
  `externalId` without a `tenantId`) or only personal, and has a bot,
  connector, tab or message extension in the scope, added as
  RequireConsent/PreConsented. The chat, team and channel managers merge
  them only when the conversation's apps come from their cache; a first
  fetch from the network returns the conversation's own apps alone (Teams
  26334's worker). A chat's apps are cached once fetched when it has app
  entitlements of its own (`{mt}/beta/chats/{thread}/apps/chatentitlements`
  with entitlements and definitions; a chat with none never is, though its
  definitionsv2 lists Teams' Website, PDF…); a team's are kept cached by
  the background sync of your favourite teams' apps. Live on testpc1's
  Teams desktop as ost-test1 (2026-12-10): "OST group test" (cached)
  offers Polly and Viva Learning in its grid; "OST perf chat 18" (no apps
  of its own) offers neither, opened twice. OST: `chat_apps_cached` (chats
  whose apps it had before with entitlements, kept across runs in
  `chat-apps-seen.json`); a team always. The picker keeps PreConsented and
  RequireConsent apps in a team only when you may add apps there (Teams'
  useIsUserAllowedToInstall: the team's owner, or a member when
  `teamSettings.installAndUninstallApps`; a guest by
  `teamGuestSettings`), anywhere else always. That is where **Polly** and
  **Workflows** come from (both PreConsented: ost-test1 used them; neither
  is installed in the team).
- **Which tabs:** `storeItemFeatures` names the chat, details, side panel
  and stage contexts, but the filter (module 143369 `me` for gallery
  tabs, `R` for static tabs) maps only MeetingChat and MeetingDetails to a
  tab context, so a team tab with a context must list meetingChatTab or
  meetingDetailsTab (a side-panel-only tab isn't offered).
- **Order:** module 143369 `v8`: by place in the usage MRU
  (`appsMru` when `enableAppUsageRecordingWithTimeStamp`), the rest after
  in the list's order; then the meeting apps first (module 671688 `Uu`: a
  gallery tab in scope with any meeting context or the side panel among
  its `meetingSurfaces`, or with `enableStaticTabsPhase1` a static tab in
  scope with a meeting context that includes MeetingChatTab). Teams reads
  the MRU from its own usage store (IndexedDB apps-usage-manager), which
  it merges with the middle tier's `GET /beta/users/apps/usage` by latest
  time when it syncs, and the picker reads it cache-first for the session:
  winpc's Teams, running since 2026-11-27, lacked uses other clients had
  recorded (Visio, Viva Learning and others), so its order and its
  recently used apps lagged the middle tier's; after a restart it listed
  exactly what OST lists (Visio, Excel, PowerPoint, OneNote, Polly,
  Whiteboard, Word, Polls, Forms, SharePoint, Website (Link), Viva
  Learning, Power BI, Workflows, Planner, PDF, SharePoint Pages, Power
  Apps). Captured: Word, Whiteboard, Polly,
  Polls, OneNote, PowerPoint, Excel, Visio, Forms, Website (Link),
  SharePoint, Workflows, Planner, Power BI, PDF, SharePoint Pages, Power
  Apps (before the restart); after adding a SharePoint tab, SharePoint
  moved before Website.
- **An app tab (SharePoint "Home", added in Teams):** Teams opens it at
  once, pulled into the row before "+N", with a chevron (14 px, 4 after
  the name; tab 72.5 wide). Its chevron menu: Reload tab, Open in
  browser, —, Rename, Settings, About this tab, Move left, Move right
  (off when last), —, Remove. Under "+N" its submenu: Open in browser, —,
  Rename, Settings, About this tab, —, Remove. Rename: "Rename Home",
  About, Close, "Tab name" with the check icon, Save. Settings: the app's
  dialog ("SharePoint", About, Close) with its configuration page and only
  Save. Move left/right reorder it among the meeting's own tabs (Move left
  put Home before Meeting Whiteboard).
- **Move left / Move right (TASK-0396, Teams 26304 on winpc, 2026-11-29;
  the tab list's React props read and every request captured, page and
  workers):**
  - The tab list (module 454179) gets the meeting's own tabs (Chat,
    Details, Scheduling assistant, Recap, Attendance, Whiteboard, Breakout
    rooms, Q&A) with no `isNotDraggable` and no `additionalData`, then the
    post's tabs (`isNotDraggable: false`, `additionalData: {order}`), in
    their stored order.
  - Move shows in the open tab's chevron menu and in the right-click menu
    of a tab in the row (its `moveTabAccessibility` section, after About
    this tab); under "+N" it is left out (no index there).
  - **Move left** is off for the first tab and for the first one shown
    after it, so a tab reaches the second place (after Chat) and no
    further: Home went Meeting Whiteboard, Attendance, Recap, Scheduling
    Assistant, Details, then Move left was off.
  - **Move right** is off for the last tab, for the open tab when it only
    shows because it's open (tabs before it under "+N"), and, from the
    open tab on, for the last tab shown before "+N". With Home and News
    both in the row and Home open, Move right put Home after News (then
    off: last).
  - The tab goes to its place in the row less (more) one, counted in the
    whole list (module 454179 `Ht`: `moveTab(index, visualIndex ± 1)`):
    Home pulled into the row after Meeting Whiteboard, with Breakout rooms
    and Q&A under "+2", went before Meeting Whiteboard.
  - **Nothing is stored.** The list keeps the new order in its own state;
    its reorder hook (module 937313 `usePlatformTabReorder`) computes an
    order from the neighbours' `additionalData` (none for the meeting's
    own tabs, so NaN there; 130000 for Home after News) and asks the
    worker to `updatePlatformTab {threadId, tab: {id, order,
    appInstallScope}}` without the post, so the worker (FEt) looks the tab
    up in the channel's own thread properties, doesn't find it and sends
    nothing. No request went out for any move; the post's properties kept
    `order` 110000 (Home) and 120000 (News).
  - Reopened (Close, then the event's Edit), the page shows the stored
    order again: the meeting's tabs, then Home, then News. The list takes
    its tabs afresh when they change (one added, renamed, removed), which
    also drops the moves.

## OST status
- [x] "+" in chats, meeting chats and channels; its look, tooltip and the
  channel's menu (Apps opens the picker).
- [x] The picker: grid (your tab apps, most recently used first, See all /
  See less), Tab collections, search, footer.
- [x] Website's configuration, validation and Save exactly as captured (the
  property, the post, the reply chain); the tab shows for everyone (it is
  the thread's).
- [x] A chat's own tabs from its thread properties, under "+N" with their
  menus; Remove (thread property to null) for chats and channels;
  Rename for chats (the property with the new name).
- [x] Meeting chats: Attendance, Breakout Rooms, Q&A, Meeting Whiteboard
  as Teams lists them; Breakout Rooms native (empty state, Create rooms).
- [x] Meeting Whiteboard runs in OST's TeamsJS host (frameContext
  meetingStage, no deeply nested NAA): it initializes, gets its tokens
  (client 95de633a for whiteboard.microsoft.com, Graph, api.office.net)
  and opens a board (seen 2026-11-16 in a "Meeting with OST Test 1" chat).
- [x] Meeting Whiteboard opens the meeting's own board: Teams'
  fluidboard address with Teams' parameters; Whiteboard's
  `changeWhiteboardUrl` is kept for the meeting (`POST …/meetings/v2/
  whiteboard`, without the proof token) and `loadingCallback` answered
  (checked 2026-11-16 in a "Meeting with OST Test 1" chat: the same board
  Teams on the web opened, the same parameter list, saved twice as in
  Teams).
- [x] Q&A in a scheduled meeting chat ("OST calendar test: created from
  OST"): Engage's page on OST's host shows what Teams shows there, "Q&A is
  not available for this event." (Q&A isn't on in that meeting's options,
  which were left as they are).
- [x] Another app's configuration page: Save asks the page
  (`settings.save`), then adds the tab exactly as Teams'
  createPlatformTab (property, name rule, post, reply chain), opens it
  and hosts its content page (checked: OneNote's "OST Notebook" in OST
  group test, saved as "OST Notebook (1)" next to the one Teams had made,
  opened, removed).
- [x] New list and Existing list add the Lists tab as Teams and host
  SharePoint's page; the page's setSettings renames and re-points the tab
  in place (checked in OST test channel: "Untitled list (2)" became "OST
  test list (2)" after picking the list in OST).
- [x] Existing page: Teams' dialog, the link looked up (card with the
  page's name and last editor), Confirm adds the Page tab as Teams
  (createLink, property); checked with the channel's "Loop paragraph".
- [x] New page: the "Untitled page" tab as Teams adds it, opened; Loop's
  page container in OST's Loop page host (loop-host.md) makes "Loop
  paragraph" in the channel's folder, and the tab gets its link as Teams
  rewrites it (creator dropped, componentUrl last). Page tabs show in the
  same host (Teams' header, Loop's page).
- [x] The Add an existing page dialog's New Page button: the same New page.
- [x] A channel meeting's added tab: Move left / Move right in its chevron
  and row right-click menus (not under "+N"), on and off and placed as
  Teams (`api::tab_add::meeting_tab_moves`), kept for as long as the page
  is open and never stored, as Teams; the tabs read again (a tab added,
  renamed or removed) come back in the stored order.
- [ ] The channel-group access check and its warnings in Add an existing
  page (paste_loop_modal_permission_*), and Teams' success notification.
- [ ] Breakout Rooms with rooms (the room list's layout), Assign
  participants, Room settings and Import from CSV in the tab.
