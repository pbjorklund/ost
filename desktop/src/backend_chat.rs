//! The Chat domain (docs/desktop-backend.md): search (the top box's
//! suggestions, the results page, find in a chat), people (pickers, the
//! new chat's suggestions, Go to, contacts). QML: `chatBackend` (Main.qml).

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// Find in chat's results: {key, loading, error, total, more,
        /// terms, hits: [{id, parent_id, sender_mri, sender_name,
        /// sender_mail, time, text, file_name, file_type, url}]}.
        #[qproperty(QString, find_json)]
        /// The search results page: {key, tab, loading, error, page:
        /// {order, terms, messages, files, images, chats, channels, people,
        /// events, …}} (api::search::Page).
        #[qproperty(QString, search_page_json)]
        /// The search page's In ▾ suggestions: {keyword, groups: [{type,
        /// items: [{name, thread, group, team, kind}]}]}.
        #[qproperty(QString, search_in_json)]
        /// Find in channel's From filter matches: {keyword, people: [{mri,
        /// name, mail}]}.
        #[qproperty(QString, find_people_json)]
        #[qproperty(QString, contacts_json)]
        #[qproperty(bool, contacts_busy)]
        /// People search results for the new-chat picker, as JSON.
        #[qproperty(QString, people_json)]
        /// The new chat form's suggestions, as Teams' people picker lists
        /// them: {query, items: [{id, name, sub, guest, upn}]} (Teams' top-N
        /// people before anything is typed, else its search).
        #[qproperty(QString, new_chat_people_json)]
        /// The title bar search's suggestions (Teams' powerbar): {query,
        /// groups: [{id, title, items}]} (teams_cli::api::autosuggest).
        #[qproperty(QString, suggest_json)]
        /// Your affinity with your chats, channels and teams, for Teams'
        /// go-to ranking: {scores: {thread: 0…1}, means: {UCMean, UGCMean,
        /// UTMean}} (api::autosuggest::affinity_scores).
        #[qproperty(QString, goto_affinity_json)]
        /// Go-to's top people: Teams' stored top-N in ItemRank order
        /// (api::search::goto_people), [{kind, oid, mri, name, sub, upn, rank}].
        #[qproperty(QString, goto_people_json)]
        /// Chat ▸ Reminders: your reminders (quick_views::ReminderItem
        /// rows, open ones first), "" until read.
        #[qproperty(QString, reminders_json)]
        /// The Activity feed (ActivityItem list, newest first).
        #[qproperty(QString, activity_json)]
        /// Unread Activity items, for the rail badge.
        #[qproperty(i32, activity_unread)]
        /// Older Activity is there to load (within Teams' 30 days).
        #[qproperty(bool, activity_more)]
        #[qproperty(QString, chats_json)]
        #[qproperty(QString, messages_json)]
        /// Where you had read the open chat or channel to when it opened
        /// (its consumption horizon's arrival time, ms; "" if never read):
        /// a channel's replies line is bold from it (Teams' L1 horizon).
        #[qproperty(QString, chat_read_to)]
        #[qproperty(QString, current_chat_id)]
        #[qproperty(QString, current_chat_name)]
        /// The chat list's sections from the server (Teams' conversation
        /// folders): {version, folders: [{id, kind, title, sort, expanded, items}]}.
        #[qproperty(QString, folders_json)]
        /// The Viva Engage communities you belong to, for the chat list's
        /// Communities section (newest activity first): [{id, community_id,
        /// name, group_id, official, admin, all_company, picture, last,
        /// last_ms, unread}].
        #[qproperty(QString, communities_json)]
        /// Group chats' member counts: {chatId: n}.
        #[qproperty(QString, chat_member_counts_json)]
        /// Each team's tags by its General thread id:
        /// {threadId: [{id, name, count, mine}]}.
        #[qproperty(QString, team_tags_json)]
        /// Share form: "" (idle), "sharing", "shared", or "error".
        #[qproperty(QString, share_state)]
        /// The open chat's scheduled messages, soonest first:
        /// [{id, conversation, send_at_ms, message}].
        #[qproperty(QString, scheduled_json)]
        /// Your scheduled messages in the channels shown in windows of
        /// their own (thread windows and channel pop-outs), as
        /// scheduled_json (TASK-0424).
        #[qproperty(QString, window_scheduled_json)]
        /// Teams' Write with Copilot in compose: {"allowed": a Microsoft 365
        /// Copilot licence and Teams' compose Copilot settings,
        /// "proofread": Proofread offered}.
        #[qproperty(QString, compose_copilot_json)]
        /// The channel threads open in windows of their own:
        /// {"<channel>;messageid=<post>": [messages, oldest first]}.
        #[qproperty(QString, thread_windows_json)]
        /// A channel menu action's outcome: {op, channel, ok, error?, data?}.
        #[qproperty(QString, channel_action_result)]
        /// New channel posts show at the top (Teams' See new posts at top;
        /// off by default).
        #[qproperty(bool, channel_posts_at_top)]
        /// The open chat has older messages to load (scroll up).
        #[qproperty(bool, messages_has_older)]
        /// Older messages are being fetched.
        #[qproperty(bool, messages_loading_older)]
        /// The open chat shows the messages loaded on its last visit while
        /// they load again (TASK-0457).
        #[qproperty(bool, messages_cached)]
        /// Presence of people asked for by MRI ({mri: availability}),
        /// fetched on request (load_presences).
        #[qproperty(QString, people_presence_json)]
        /// `{message_id, total, readers: [{mri, name}]}` for Read by N of M.
        #[qproperty(QString, message_readers_json)]
        /// The message actions you used, most recent first (Teams' usage
        /// keys from the apps usage's appActions): a JSON array, "" until
        /// read. The message menus sort their secondary items by it.
        #[qproperty(QString, message_action_usage_json)]
        /// The open chat's newest pinned message for Teams' pinned banner:
        /// `{id, sender, sender_mri, text, time, count}`, or "".
        #[qproperty(QString, pinned_json)]
        /// The last report's outcome: "", "sending", "ok" or "error".
        #[qproperty(QString, report_result)]
        #[qproperty(QString, typing_text)]
        /// The typer whose avatar the typing indicator shows (the latest).
        #[qproperty(QString, typing_avatar)]
        /// That typer's user id (object id), for their photo.
        #[qproperty(QString, typing_avatar_id)]
        /// The chats someone is typing in (a JSON array of chat ids), for
        /// the chat list's rows (Teams' enableSimpleCollabLeftRailTypingIndicator).
        #[qproperty(QString, typing_chats_json)]
        /// The chat list's last reload failed with nothing to show (Teams:
        /// "We ran into a problem getting your chats and channels." with
        /// Retry).
        #[qproperty(bool, chats_failed)]
        /// A section change the service refused for a limit, "{n}|{code}"
        /// (n counts up so the same code toasts again): MaxFolderThreshold
        /// or MaxItemsPerFolderThreshold.
        #[qproperty(QString, folder_limit)]
        /// Unsent drafts, newest first: [{id, name, text, time, peerMri}].
        #[qproperty(QString, drafts_json)]
        /// Bumped when Teams pushes a change to your followed threads
        /// (48:threads), saved messages (48:saved) or mentions (48:mentions):
        /// the chat list's Quick views count them again.
        #[qproperty(i32, quick_views_version)]
        /// The open chat's members (Teams' roster): [{mri, name, mail, me}].
        #[qproperty(QString, chat_members_json)]
        /// The open meeting chat's meeting: {subject, join_url, ical_uid,
        /// cancelled, start, end, organizer_id, co_organizer_ids,
        /// meeting_type}, or "" for other chats.
        #[qproperty(QString, chat_meeting_json)]
        /// A chat's Notes tab (docs/spec/chat-tabs.md): {chat, state:
        /// "ready" (with url, the Loop file), "preparing", "deleted",
        /// "failed" or "error", busy} ("" before any).
        #[qproperty(QString, chat_notes_json)]
        /// The fun picker's GIF results: {query, items: [{url, preview,
        /// width, height, title}], error}.
        #[qproperty(QString, fun_results_json)]
        /// The org's custom emoji: [{id, shortcut, document_id, creator,
        /// created_on, creator_name}], newest first.
        #[qproperty(QString, custom_emoji_json)]
        /// The Add emoji dialog's outcome: "" | "adding" | "ok" |
        /// "duplicate" | "limit:{n}" | "error".
        #[qproperty(QString, custom_emoji_result)]
        /// Your messaging policy lets you add / delete custom emoji
        /// (createCustomEmojis / deleteCustomEmojis).
        #[qproperty(bool, custom_emoji_can_add)]
        #[qproperty(bool, custom_emoji_can_delete)]
        /// Joined teams and their channels, as JSON.
        #[qproperty(QString, teams_json)]
        type ChatBackend = super::ChatRust;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        /// Search a chat or channel as Teams' Find in chat: `filters_json`
        /// is {files, start, end, attachment, mentions, from_mail,
        /// from_oid}; `from` the first result (25 a page, appended).
        /// Results land in find_json under `key`.
        #[qinvokable]
        fn find_in_chat(
            self: Pin<&mut ChatBackend>,
            key: &QString,
            thread: &QString,
            keywords: &QString,
            filters_json: &QString,
            from: i32,
        );
        /// Search as Teams' results page: `tab` (api::search::TABS),
        /// `filters_json` (api::search::Filters); `from` pages Messages and
        /// Files (appended). Results land in search_page_json under `key`.
        #[qinvokable]
        fn search_page(
            self: Pin<&mut ChatBackend>,
            key: &QString,
            tab: &QString,
            keywords: &QString,
            filters_json: &QString,
            from: i32,
        );
        /// In ▾'s suggestions (chats, channels, teams) for `keyword`.
        #[qinvokable]
        fn search_in_suggest(self: Pin<&mut ChatBackend>, keyword: &QString);
        /// Find in channel's From filter: the channel's people matching
        /// `keyword`, into find_people_json ([{mri, name, mail}]).
        #[qinvokable]
        fn find_people(self: Pin<&mut ChatBackend>, channel: &QString, keyword: &QString);
        /// Search the directory for the new-chat picker.
        #[qinvokable]
        fn search_people(self: Pin<&mut ChatBackend>, query: &QString);
        /// The title bar search's suggestions for `query` ("" when the box
        /// is focused with nothing typed) into suggest_json.
        #[qinvokable]
        fn search_suggest(self: Pin<&mut ChatBackend>, query: &QString);
        /// The suggestions for a scoped or KQL box, or go-to mode
        /// (api::autosuggest::kql_request's spec as JSON, with `key`, the
        /// answer's `query`) into suggest_json.
        #[qinvokable]
        fn search_suggest_kql(self: Pin<&mut ChatBackend>, spec: &QString);
        /// Read your affinity scores into goto_affinity_json (go-to mode;
        /// once a day, as Teams keeps them).
        #[qinvokable]
        fn load_goto_affinity(self: Pin<&mut ChatBackend>);
        /// Read Teams' stored top-N people into goto_people_json (go-to
        /// mode; the store is read again once it is a day old).
        #[qinvokable]
        fn load_goto_people(self: Pin<&mut ChatBackend>);
        /// As search_people, with you among the results (the status
        /// message picker).
        #[qinvokable]
        fn search_people_with_me(self: Pin<&mut ChatBackend>, query: &QString);
        /// The new chat form's suggestions for `query` ("" before anything
        /// is typed) into new_chat_people_json.
        #[qinvokable]
        fn new_chat_people(self: Pin<&mut ChatBackend>, query: &QString);
        /// People: load your contacts and categories into contacts_json.
        #[qinvokable]
        fn contacts_load(self: Pin<&mut ChatBackend>);
        /// People: add a contact (NewContact as JSON).
        #[qinvokable]
        fn contacts_add(self: Pin<&mut ChatBackend>, contact_json: &QString);
        /// People: mark a contact as a favorite, or not (the contact as
        /// JSON: its id, mri and email).
        #[qinvokable]
        fn contacts_favorite(self: Pin<&mut ChatBackend>, contact_json: &QString, on: bool);
        /// People: delete a contact.
        #[qinvokable]
        fn contacts_delete(self: Pin<&mut ChatBackend>, id: &QString);
        /// People: one of the People app's changes, as Teams makes them
        /// ("add" a picked person or number, "edit", "favorite",
        /// "speedDial", "category"); the list reloads with Teams' notice.
        #[qinvokable]
        fn contacts_op(self: Pin<&mut ChatBackend>, op: &QString, json: &QString);
        /// People (a personal account): copy your Invite to Teams link.
        #[qinvokable]
        fn people_invite_link(self: Pin<&mut ChatBackend>);
        /// Set (or move) your reminder on a message, due at `due_ms` (Teams'
        /// Remind me); `reply_chain` is a channel reply's post ("" else).
        #[qinvokable]
        fn set_message_reminder(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            reply_chain: &QString,
            due_ms: f64,
        );
        /// Remove your reminder on a message (Teams' Remove reminder).
        #[qinvokable]
        fn remove_message_reminder(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            reply_chain: &QString,
        );
        /// Load the Activity feed.
        #[qinvokable]
        fn load_activity(self: Pin<&mut ChatBackend>);
        /// Read your reminders (Chat ▸ Reminders) into remindersJson; a
        /// reminder that has come due since shows Teams' "Reminder due"
        /// banner.
        #[qinvokable]
        fn load_reminders(self: Pin<&mut ChatBackend>);
        /// A Reminders row's actions, by its message: set (or move) the
        /// due time, mark it completed, or remove it.
        #[qinvokable]
        fn set_reminder_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
            due_ms: f64,
        );
        #[qinvokable]
        fn complete_reminder(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
        );
        #[qinvokable]
        fn remove_reminder_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
        );
        /// A Reminders row's Save / Unsave this message (by its message,
        /// which need not be loaded): the row and any shown copy flip at
        /// once and go back if the save fails.
        #[qinvokable]
        fn set_saved_at(
            self: Pin<&mut ChatBackend>,
            thread_id: &QString,
            message_id: &QString,
            reply_chain: &QString,
            save: bool,
        );
        /// The Activity view is showing: mark the feed read, as Teams does.
        #[qinvokable]
        fn mark_activity_read(self: Pin<&mut ChatBackend>);
        /// An Activity item was opened: it stops being bold.
        #[qinvokable]
        fn mark_activity_item_read(self: Pin<&mut ChatBackend>, id: &QString);
        /// The feed scrolled to its end: its next older page (Teams pages
        /// back through 30 days).
        #[qinvokable]
        fn load_older_activity(self: Pin<&mut ChatBackend>);
        /// An Activity item's ··· Mark as unread / Mark as read.
        #[qinvokable]
        fn set_activity_item_unread(self: Pin<&mut ChatBackend>, id: &QString, unread: bool);
        /// An Activity item's ··· Remove: gone from the feed.
        #[qinvokable]
        fn remove_activity_item(self: Pin<&mut ChatBackend>, id: &QString);
        /// A Reminder due notification was clicked: open Chat ▸ Reminders.
        #[qsignal]
        fn reminders_requested(self: Pin<&mut ChatBackend>);
        /// An Activity notification was clicked (no banner window): open
        /// that item in Activity.
        #[qsignal]
        fn activity_item_requested(self: Pin<&mut ChatBackend>, id: QString);
        /// Open a chat and load its messages.
        #[qinvokable]
        fn select_chat(self: Pin<&mut ChatBackend>, chat_id: &QString, chat_name: &QString);
        /// Teams' Ctrl+Shift+J / Ctrl+Shift+R for a meeting-started
        /// notification shown by the system (no in-app banner): join it
        /// (`kind` "join") or open its chat, while it's on screen (20 s).
        /// False when there is none.
        #[qinvokable]
        fn meeting_toast_action(self: Pin<&mut ChatBackend>, kind: &QString) -> bool;
        /// Send a message to the open chat, then reload it.
        #[qinvokable]
        fn send_message(self: Pin<&mut ChatBackend>, text: &QString);
        /// Quote a message in the next send (Teams' Reply with quote):
        /// `{message_id, sender_mri, sender_name, preview}`, or "" to drop it.
        #[qinvokable]
        fn set_reply_quote(self: Pin<&mut ChatBackend>, quote_json: &QString);
        /// The next message's delivery option: "", "high" or "urgent".
        #[qinvokable]
        fn set_next_importance(self: Pin<&mut ChatBackend>, importance: &QString);
        /// The next channel post's fields from Teams' post composer:
        /// {"subject", "title", "theme"} (theme "0".."11" for an
        /// announcement, "" otherwise); "" clears them.
        #[qinvokable]
        fn set_next_post(self: Pin<&mut ChatBackend>, post_json: &QString);
        /// The next message sent from the compose is scheduled for `ms`
        /// (epoch ms; "" for none), as Teams' Schedule message.
        #[qinvokable]
        fn set_next_schedule(self: Pin<&mut ChatBackend>, ms: &QString);
        /// Cancel a scheduled message (Teams' Delete on it).
        #[qinvokable]
        fn cancel_scheduled(self: Pin<&mut ChatBackend>, id: &QString);
        /// A Find in chat file result's ··· action: "download" or
        /// "favorite" (Teams' Download and Favorite), by its address.
        #[qinvokable]
        fn find_file_action(self: Pin<&mut ChatBackend>, op: &QString, url: &QString);
        /// Paste the clipboard's picture into `dir`; its path, or "".
        #[qinvokable]
        fn paste_clipboard_image(self: &ChatBackend, dir: &QString) -> QString;
        /// A picture pasted into the compose box (Ctrl+V with a picture and
        /// no text on the clipboard): `{path, width, height}`, `{failed}`
        /// when it can't be read, or "" when there's no picture to paste.
        #[qinvokable]
        fn paste_compose_picture(self: &ChatBackend) -> QString;
        /// A picture picked with Teams free's Attach media, copied where
        /// pasted pictures go (the upload removes its copy, never the
        /// picked file): `{path}`, or "" when it can't be read.
        #[qinvokable]
        fn compose_picture_copy(self: &ChatBackend, path: &QString) -> QString;
        /// Save an edited scheduled message (its text, media and time).
        #[qinvokable]
        fn edit_scheduled(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            client_message_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            send_at_ms: &QString,
            quote_json: &QString,
            extras_json: &QString,
        );
        /// Copy a message's link as Teams does (text: the URL; HTML: Teams'
        /// copy-link anchor). `message_json`: {id, sender, text, root_id};
        /// `place_json`: {team_id, team_name, channel_name} for a channel.
        #[qinvokable]
        fn copy_message_link(self: &ChatBackend, message_json: &QString, place_json: &QString);
        /// Copy the open chat's link as Teams does (rich text named after
        /// the chat), with Teams' toast.
        #[qinvokable]
        fn copy_chat_link(self: Pin<&mut ChatBackend>);
        /// Rename the open group chat (Teams' Name group chat).
        #[qinvokable]
        fn rename_chat(self: Pin<&mut ChatBackend>, topic: &QString);
        /// Name a Meet now you started (its pre-join's title field, as
        /// Teams: "<you> named the meeting <title>.").
        #[qinvokable]
        fn set_meeting_topic(self: Pin<&mut ChatBackend>, thread_id: &QString, topic: &QString);
        /// The chat list's Mark as read / Mark as unread for any chat.
        #[qinvokable]
        fn set_chat_unread(self: Pin<&mut ChatBackend>, chat_id: &QString, unread: bool);
        /// Copy a chat's link (Teams' Copy link), from its menu in the list.
        #[qinvokable]
        fn copy_link_of_chat(self: Pin<&mut ChatBackend>, chat_id: &QString, chat_name: &QString);
        /// A custom emoji's picture URL as messages carry it (the asyncgw
        /// imgt2_anim view).
        #[qinvokable]
        fn custom_emoji_send_url(self: &ChatBackend, document_id: &QString) -> QString;
        /// Load the org's custom emoji into customEmojiJson.
        #[qinvokable]
        fn load_custom_emoji(self: Pin<&mut ChatBackend>);
        /// Add a custom emoji for the org from a picture file (Teams' Add
        /// emoji); the outcome lands in customEmojiResult.
        #[qinvokable]
        fn add_custom_emoji(self: Pin<&mut ChatBackend>, name: &QString, path: &QString);
        /// Delete a custom emoji for the org (by its "{name};{documentId}").
        #[qinvokable]
        fn delete_custom_emoji(self: Pin<&mut ChatBackend>, id: &QString);
        /// Search GIFs for the fun picker; an empty query is GIPHY's
        /// trending list. The result lands in funResultsJson.
        #[qinvokable]
        fn search_gifs(self: Pin<&mut ChatBackend>, query: &QString);
        /// Mute or unmute a chat (Teams' Mute / Unmute).
        #[qinvokable]
        fn set_chat_muted(self: Pin<&mut ChatBackend>, chat_id: &QString, muted: bool);
        /// Answer a chat request from `mri` (someone on Teams free):
        /// `action` "accept" or "block" (Teams' Accept / Block).
        /// chat_request_answered tells how it went.
        #[qinvokable]
        fn answer_chat_request(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            mri: &QString,
            action: &QString,
        );
        /// Add people (`mris_json`, a JSON array of MRIs) to the open group
        /// chat with Teams' history choice: `days` < 0 none, 0 all, else
        /// the past `days` days. The roster reloads after.
        #[qinvokable]
        fn add_chat_members(self: Pin<&mut ChatBackend>, mris_json: &QString, days: i32);
        /// Remove someone from the open group chat; the roster reloads after.
        #[qinvokable]
        fn remove_chat_member(self: Pin<&mut ChatBackend>, mri: &QString);
        /// Save or unsave a message (Teams' Save this message).
        #[qinvokable]
        fn set_message_saved(self: Pin<&mut ChatBackend>, message_id: &QString, save: bool);
        /// Mark a message unread (Teams' bookmark behind the horizon).
        #[qinvokable]
        fn mark_message_unread(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            client_message_id: &QString,
        );
        /// Pin or unpin a message for everyone.
        #[qinvokable]
        fn set_message_pinned(self: Pin<&mut ChatBackend>, message_id: &QString, pin: bool);
        /// Load who has read one of your messages into messageReadersJson.
        #[qinvokable]
        fn load_message_readers(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// Forward a message of the open chat (Teams' Forward): `targets_json`
        /// `[{kind: "person", oid, name} | {kind: "chat", id}]`, an optional
        /// note. The outcome lands in toastJson.
        #[qinvokable]
        fn forward_message(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            targets_json: &QString,
            note: &QString,
        );
        /// Forward several messages of the open chat together (Teams'
        /// Forward ▸ Multiple messages): `ids_json` a JSON list of ids.
        #[qinvokable]
        fn forward_messages(
            self: Pin<&mut ChatBackend>,
            ids_json: &QString,
            targets_json: &QString,
            note: &QString,
        );
        /// Report someone's message as a security concern (Teams' Report this
        /// message); the outcome lands in reportResult ("ok" or "error").
        #[qinvokable]
        fn report_message(self: Pin<&mut ChatBackend>, message_id: &QString, comment: &QString);
        /// A meeting chat's Report a concern (its thread and meeting, no
        /// call).
        #[qinvokable]
        fn report_meeting_chat(
            self: Pin<&mut ChatBackend>,
            thread: &QString,
            ical_uid: &QString,
            comment: &QString,
            reported_json: &QString,
        );
        /// Translate a message (Teams' Translate) or show its original.
        #[qinvokable]
        fn translate_message(self: Pin<&mut ChatBackend>, message_id: &QString, on: bool);
        /// Teams' Editor: the compose box `doc` now reads `text` (its
        /// spelling is checked; editor_critiques follows).
        #[qinvokable]
        fn editor_set_text(self: Pin<&mut ChatBackend>, doc: &QString, text: &QString);
        /// The compose box is gone.
        #[qinvokable]
        fn editor_close(self: Pin<&mut ChatBackend>, doc: &QString);
        /// Teams' Add to Dictionary and Ignore all.
        #[qinvokable]
        fn editor_add_word(self: Pin<&mut ChatBackend>, word: &QString);
        #[qinvokable]
        fn editor_ignore_word(self: Pin<&mut ChatBackend>, word: &QString);
        /// Write with Copilot: ask Copilot to rewrite a draft ({user_text,
        /// tone, length, thread_id, context_type}); compose_copilot_update
        /// follows with `request`.
        #[qinvokable]
        fn compose_copilot_rewrite(
            self: Pin<&mut ChatBackend>,
            request: &QString,
            rewrite_json: &QString,
        );
        /// Retry a failed message, by its clientmessageid.
        #[qinvokable]
        fn retry_failed_message(self: Pin<&mut ChatBackend>, client_message_id: &QString);
        /// Delete a failed message (local only, as Teams).
        #[qinvokable]
        fn delete_failed_message(self: Pin<&mut ChatBackend>, client_message_id: &QString);
        /// Fetch these MRIs' presence (a JSON list) into
        /// people_presence_json.
        #[qinvokable]
        fn load_presences(self: Pin<&mut ChatBackend>, mris_json: &QString);
        /// A chat's Notes, as opening Teams' Notes tab: makes them when the
        /// chat has none (`create`), or again after they were deleted
        /// (`recreate`); without `create` only reads them (to follow a file
        /// being made). The answer comes in chat_notes_json.
        #[qinvokable]
        fn chat_notes_load(
            self: Pin<&mut ChatBackend>,
            chat: &QString,
            create: bool,
            recreate: bool,
        );
        /// A bot card's action as Teams sends it (api::bot_invoke): the
        /// message ({thread_id, server_message_id, client_message_id,
        /// bot_mri, app_id, message_type}), the action (an invoke
        /// Action.Submit, an Action.Execute or a card's refresh action) and
        /// the card's inputs; `automatic` for a refresh. The outcome
        /// ({kind: sent | card | message | error, card?, message?}) comes
        /// back in card_invoke_done.
        /// Teams' suggested replies for a chat (api::smart_replies): the
        /// newest set, or null, in smart_replies_ready.
        #[qinvokable]
        fn load_smart_replies(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// A message's video clip as Teams' player plays it
        /// (api::video_clips): `quality` "" for Auto (Teams' MP4) or a
        /// rendition id ("video_480p"). The cached file and the clip's
        /// qualities come back in video_clip_ready.
        #[qinvokable]
        fn video_clip_load(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            url: &QString,
            quality: &QString,
        );
        /// A video shared in a personal account's chat (Teams free plays
        /// it in OneDrive's player): downloaded through its link and
        /// cached; the file comes back in video_clip_ready under `id`.
        #[qinvokable]
        fn personal_video_load(
            self: Pin<&mut ChatBackend>,
            id: &QString,
            share_url: &QString,
            name: &QString,
        );
        /// The clip's ··· ▸ Download video: Teams' MP4 saved as
        /// "MicrosoftTeams-video.mp4".
        #[qinvokable]
        fn video_clip_download(self: Pin<&mut ChatBackend>, url: &QString);
        /// The picture viewer's Download: a message's picture (its cached
        /// copy, `file://…`) saved in the download folder under `name`.
        #[qinvokable]
        fn image_download(self: Pin<&mut ChatBackend>, local_path: &QString, name: &QString);
        /// Store a recorded clip (`path`, its poster `thumb`) in the media
        /// store for `chat_id`'s members, as Teams does once the recorder
        /// is done; video_clip_uploaded(path, {id, error}) follows.
        #[qinvokable]
        fn video_clip_upload(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            path: &QString,
            thumb: &QString,
        );
        /// Send the compose box with a recorded clip before its text
        /// (`clip_json`: {id, duration (ms), width, height}), as Teams'
        /// message carries it.
        #[qinvokable]
        fn send_with_clip(
            self: Pin<&mut ChatBackend>,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
        );
        #[qinvokable]
        fn card_invoke(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            target_json: &QString,
            action_json: &QString,
            inputs_json: &QString,
            automatic: bool,
        );
        /// A bot message's Action.Submit suggested action: Teams' invoke
        /// (its name, the value's JSON as the invoke value) for the message.
        #[qinvokable]
        fn suggested_invoke(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            target_json: &QString,
            name: &QString,
            value: &QString,
        );
        /// The window gained focus: mark the open chat read.
        #[qinvokable]
        fn mark_current_read(self: Pin<&mut ChatBackend>);
        /// Re-check how far the other person has read the open chat, and
        /// update the Seen marks.
        #[qinvokable]
        fn refresh_receipts(self: Pin<&mut ChatBackend>);
        /// Open (or start) the 1:1 chat with a person by object id.
        #[qinvokable]
        fn open_chat_with(self: Pin<&mut ChatBackend>, oid: &QString, name: &QString);
        /// Your 1:1 chat's id with this person (object id), without
        /// opening it (Teams' meeting chat tabs).
        #[qinvokable]
        fn one_on_one_chat_id(self: &ChatBackend, oid: &QString) -> QString;
        /// A group chat with these people (comma-separated object ids) for
        /// a meeting chat tab (Teams' Add a chat as a tab with several
        /// people), made without opening it: meeting_private_chat_created.
        #[qinvokable]
        fn create_meeting_private_chat(self: Pin<&mut ChatBackend>, oids: &QString);
        /// Start the 1:1 chat with someone on Teams free (`mri`, found by
        /// their address in the new chat form), as Teams does with the
        /// first message: the chat is made, opened, and group_chat_created
        /// says so (the form's message then goes into it).
        #[qinvokable]
        fn start_external_chat(self: Pin<&mut ChatBackend>, mri: &QString, name: &QString);
        /// Send a quick message (a call's Details, a profile card) to a
        /// person (MRI) or a chat (thread id), leaving the compose box and
        /// its draft alone.
        #[qinvokable]
        fn send_quick_message(self: Pin<&mut ChatBackend>, target: &QString, text: &QString);
        /// Add or remove our reaction on a message in the open chat.
        #[qinvokable]
        fn toggle_reaction(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            key: &QString,
            on: bool,
        );
        /// Everyone who reacted with `key` to a message whose pill counts
        /// more than its message lists (Teams' Unlimited Reactions):
        /// answered with `reaction_users_loaded`.
        #[qinvokable]
        fn load_reaction_users(self: Pin<&mut ChatBackend>, message_id: &QString, key: &QString);
        /// Replace the text of one of our messages in the open chat.
        #[qinvokable]
        fn edit_message(self: Pin<&mut ChatBackend>, message_id: &QString, text: &QString);
        /// Follow or unfollow a channel thread (Teams' Follow thread).
        #[qinvokable]
        fn set_thread_following(self: Pin<&mut ChatBackend>, root_id: &QString, follow: bool);
        /// A Threads-layout thread's read state in the open channel, as
        /// Teams changes it: `change` "read" (to `newest_reply`), "clear"
        /// (the Mark as unread bookmark) or "unread" (from `newest_reply`).
        #[qinvokable]
        fn set_thread_read(
            self: Pin<&mut ChatBackend>,
            root_id: &QString,
            change: &QString,
            newest_reply: &QString,
        );
        /// Edit one of our messages in place, as Teams does: the editor's
        /// rich text (formatting kept) and the quote it keeps (JSON, or
        /// empty for none).
        #[qinvokable]
        fn edit_message_rich(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            editor_html: &QString,
            quote_json: &QString,
            media_json: &QString,
        );
        /// As edit_message_rich, with what Teams' edit box adds (TASK-0263):
        /// `extras_json` {importance ("high", "urgent", "" or absent to
        /// keep), removedFiles [objectUrl], files (send_files' lines: local
        /// paths and "cloud:" files), loop {component_url,
        /// card_client_id}, clip {id, url, duration, width, height}}.
        #[qinvokable]
        fn edit_message_with(
            self: Pin<&mut ChatBackend>,
            message_id: &QString,
            editor_html: &QString,
            quote_json: &QString,
            media_json: &QString,
            extras_json: &QString,
        );
        /// Delete one of our messages in the open chat.
        #[qinvokable]
        fn delete_message(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// Undo a delete made in this session.
        #[qinvokable]
        fn undo_delete_message(self: Pin<&mut ChatBackend>, message_id: &QString);
        /// The user is typing in the open chat; tells the others (at most
        /// every few seconds).
        #[qinvokable]
        fn user_typing(self: Pin<&mut ChatBackend>);
        /// Keep (or, when empty, drop) the unsent text for a chat.
        #[qinvokable]
        fn set_draft(self: Pin<&mut ChatBackend>, chat_id: &QString, text: &QString);
        /// Keep (or, when `text` is empty, drop) a chat's unsent draft with
        /// its formatting: the compose box's text, its RichText HTML and
        /// the fun picker's pictures in it (JSON).
        #[qinvokable]
        fn save_draft(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            text: &QString,
            html: &QString,
            media_json: &QString,
        );
        /// The unsent text kept for a chat, or "".
        #[qinvokable]
        fn draft_for(self: Pin<&mut ChatBackend>, chat_id: &QString) -> QString;
        /// The draft kept for a chat as JSON {text, html, media, editHtml,
        /// editMedia, conflict}, or "" for none (a draft from before
        /// formatting was kept has no html; one taken from another device
        /// has its edit form; conflict is another device's different draft:
        /// {text, editHtml, editMedia, time}).
        #[qinvokable]
        fn draft_json(self: Pin<&mut ChatBackend>, chat_id: &QString) -> QString;
        /// Another device's draft for this chat (Teams' "Saved draft"):
        /// `use_it` puts it in place of this one, else it is discarded.
        #[qinvokable]
        fn resolve_draft_conflict(self: Pin<&mut ChatBackend>, chat_id: &QString, use_it: bool);
        /// Teams' size check before sending: whether the compose box's HTML
        /// (with its pictures, JSON) is past maxMessageContentSize once in
        /// Teams' form.
        #[qinvokable]
        fn compose_too_large(
            self: &ChatBackend,
            editor_html: &QString,
            media_json: &QString,
        ) -> bool;
        /// Read which message actions you used (messageActionUsageJson).
        #[qinvokable]
        fn load_message_action_usage(self: Pin<&mut ChatBackend>);
        /// A message menu item was picked: record it where Teams does
        /// (Teams' own action id, such as "share-to-outlook"), so both
        /// order the menus' secondary items alike.
        #[qinvokable]
        fn record_message_action(self: Pin<&mut ChatBackend>, action_id: &QString);
        /// Reply to a post in the open channel (`root_id` is the post's id).
        #[qinvokable]
        fn send_reply(self: Pin<&mut ChatBackend>, root_id: &QString, text: &QString);
        /// Open a channel post's thread in a window of its own (Teams' Open
        /// conversation in new window): its messages load into
        /// thread_windows_json and stay live until it closes.
        #[qinvokable]
        fn open_thread_window(self: Pin<&mut ChatBackend>, channel_id: &QString, root_id: &QString);
        #[qinvokable]
        fn close_thread_window(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
        );
        /// A whole channel in a window of its own (Teams' channel Open in
        /// new window): its posts load into thread_windows_json under the
        /// channel's id and stay live until it closes.
        #[qinvokable]
        fn open_channel_window(self: Pin<&mut ChatBackend>, channel_id: &QString);
        #[qinvokable]
        fn close_channel_window(self: Pin<&mut ChatBackend>, channel_id: &QString);
        /// A chat in a window of its own (its menu's Open in new window):
        /// its messages load into thread_windows_json under "win:<chat>"
        /// and stay live until it closes.
        #[qinvokable]
        fn open_chat_window(self: Pin<&mut ChatBackend>, chat_id: &QString);
        #[qinvokable]
        fn close_chat_window(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// A message from a chat window (its compose's rich text, media and
        /// quote), to that chat.
        #[qinvokable]
        fn send_chat_window_message(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        );
        /// Files from a chat window, to that chat.
        #[qinvokable]
        fn send_chat_window_files(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            paths: &QString,
            text: &QString,
        );
        /// A new post from a channel window (its compose's rich text,
        /// media and quote).
        #[qinvokable]
        fn send_channel_post(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        );
        /// A new post with a recorded video clip from a channel window
        /// (`clip_json`: the recorder's stored clip, {id, url, duration
        /// (ms), width, height}): the clip's card, then the compose's rich
        /// text, as the main window's post carries it.
        #[qinvokable]
        fn send_channel_clip_post(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        );
        /// Files sent as a reply in a thread window.
        #[qinvokable]
        fn send_thread_files(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            paths: &QString,
            text: &QString,
        );
        /// Files sent as a reply with the reply box's formatted text (a
        /// channel post's Reply in thread).
        #[qinvokable]
        fn send_thread_files_html(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            paths: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
        );
        /// Reply in a thread window: the compose's rich text, media and
        /// quote, sent to "<channel>;messageid=<post>".
        #[qinvokable]
        fn send_thread_reply(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
            also_channel: bool,
        );
        /// A post's reply with a recorded video clip (the recorder's
        /// stored clip), in the post's thread.
        #[qinvokable]
        fn send_thread_clip(
            self: Pin<&mut ChatBackend>,
            channel_id: &QString,
            root_id: &QString,
            clip_json: &QString,
            editor_html: &QString,
            media_json: &QString,
            quote_json: &QString,
            also_channel: bool,
        );
        /// Start a group chat with these people (comma-separated object
        /// ids), optionally named, and send its first message.
        #[qinvokable]
        fn create_group_chat(
            self: Pin<&mut ChatBackend>,
            oids: &QString,
            topic: &QString,
            first_message: &QString,
        );
        /// Load the page of messages before the oldest shown.
        #[qinvokable]
        fn load_older_messages(self: Pin<&mut ChatBackend>);
        /// Hide a chat from the list until something newer is said, or show
        /// it again (Teams' Hide / Unhide).
        #[qinvokable]
        fn set_chat_hidden(self: Pin<&mut ChatBackend>, chat_id: &QString, hidden: bool);
        /// Teams' Remove chat history: the chat leaves your list and its
        /// messages so far are gone for you only; an open one moves to the
        /// next chat.
        #[qinvokable]
        fn remove_chat_history(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Leave a group chat (Teams' Leave).
        #[qinvokable]
        fn leave_chat(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Count a group chat's members into chat_member_counts_json
        /// (Teams' Leave needs at least 3).
        #[qinvokable]
        fn chat_member_counts_load(self: Pin<&mut ChatBackend>, chat_id: &QString);
        /// Load the chat list's sections.
        #[qinvokable]
        fn folders_load(self: Pin<&mut ChatBackend>);
        /// Load the Viva Engage communities you belong to into
        /// communities_json (from Teams' chat sync, at most every ten
        /// minutes).
        #[qinvokable]
        fn communities_load(self: Pin<&mut ChatBackend>);
        /// Mark a community (its 19:…@EngageCommunity id) read, as Teams
        /// does when it's picked: read in the list at once, then on the
        /// server.
        #[qinvokable]
        fn community_mark_read(self: Pin<&mut ChatBackend>, id: &QString);
        /// A community's ··· menu (Teams desktop 26304): "link" copies its
        /// link, as Teams' Copy link; "hide" (Teams' unfollow) and "leave"
        /// take it out of the list once the service has done it.
        #[qinvokable]
        fn community_action(self: Pin<&mut ChatBackend>, action: &QString, id: &QString);
        /// Change the chat list's sections as Teams does: `action` is
        /// "expand"/"collapse" (folder id), "expandAll"/"collapseAll",
        /// "create" (name, optional item and from), "rename" (folder id,
        /// name), "delete" (folder id), "move" (item, to, optional from and
        /// index), "add" (item, to, optional from: at the end) or "remove"
        /// (item, from) or "reorder" (folder id, order:
        /// the section's conversation ids in their new order), "update"
        /// (folder id, any of sort, view, hierarchical) or "slice" (Quick
        /// views' folder id, item: the slice, gesture). `args` is a JSON
        /// object.
        #[qinvokable]
        fn folder_action(self: Pin<&mut ChatBackend>, action: &QString, args: &QString);
        /// Load the chat list again (its error's Retry).
        #[qinvokable]
        fn retry_chats(self: Pin<&mut ChatBackend>);
        /// Put the teams in this order (a JSON array of team thread ids), as
        /// Teams' drag and drop and Start reordering save it.
        #[qinvokable]
        fn reorder_teams(self: Pin<&mut ChatBackend>, thread_ids: &QString);
        /// Share an app (Teams' Share form): `targets_json` as the Forward
        /// dialog's picks.
        #[qinvokable]
        fn share_app(
            self: Pin<&mut ChatBackend>,
            app_id: &QString,
            targets_json: &QString,
            note: &QString,
            card: bool,
        );
        /// The conversation the last share went to (the "shared" dialog's
        /// View opens it).
        #[qinvokable]
        fn shared_conversation(self: &ChatBackend) -> QString;
        /// A channel tab's menu: "rename" (to `arg`), "left", "right" or
        /// "remove" tab `tab_id`, or "converse" (Start conversation in its
        /// Conversation pane; the outcome carries the new root post); the
        /// outcome goes to channelTabResult and the tabs reload.
        /// A channel's menu (More channel options, or its row in the list):
        /// "notify" (arg all|mentions|mute), "customize" (arg JSON {mode,
        /// tag, channel_team, dsk, follow_all, newest}), "notify-load",
        /// "hide", "show", "edit" (arg JSON {displayName?, description?,
        /// chatModalityType?}), "email" (get or create), "email-senders"
        /// (arg JSON {allowed, domains}), "email-remove", "copy-link" (arg
        /// the channel's name), "posts-at-top" / "posts-at-bottom". The
        /// outcome goes to channelActionResult; the team list reloads.
        #[qinvokable]
        fn channel_action(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            team_id: &QString,
            channel_id: &QString,
            arg: &QString,
        );
        /// Mark all as read (chat pane > More list options, Shift+Esc) for
        /// Teams' app type: "unified", "chat", "channel", "split_channel"
        /// or "engage_community".
        #[qinvokable]
        fn mark_all_read(self: Pin<&mut ChatBackend>, app_type: &QString);
        /// Load the team list again (after creating or joining a team).
        #[qinvokable]
        fn reload_teams(self: Pin<&mut ChatBackend>);
        /// A banner's quick reply: send `text` to `chat_id`.
        #[qinvokable]
        fn banner_reply(self: Pin<&mut ChatBackend>, chat_id: &QString, text: &QString);
        /// A banner's quick reaction: react with `key` to the message.
        #[qinvokable]
        fn banner_react(
            self: Pin<&mut ChatBackend>,
            chat_id: &QString,
            message_id: &QString,
            key: &QString,
        );
        /// A link's preview from Teams' URL preview service, for compose:
        /// url_preview_fetched(url, json) ("" when there is none).
        #[qinvokable]
        fn fetch_url_preview(self: Pin<&mut ChatBackend>, url: &QString);
        /// The next message's link preview (compose's, shown or removed),
        /// "fetch" to get it as the message goes, or "".
        #[qinvokable]
        fn set_next_url_preview(self: Pin<&mut ChatBackend>, json: &QString);
        /// Remove the preview from your sent message (Teams' X).
        #[qinvokable]
        fn remove_url_preview(self: Pin<&mut ChatBackend>, message_json: &QString);
        /// A link's preview for compose as Teams makes it: the card of the
        /// app that unfurls the link (app_link_card_fetched), else Teams'
        /// URL preview (url_preview_fetched). `chat_id` is the
        /// conversation the app is asked from.
        #[qinvokable]
        fn fetch_link_preview(self: Pin<&mut ChatBackend>, url: &QString, chat_id: &QString);
        /// An app link card's permission card: "install" (Show Preview:
        /// install the app for you, then ask it; arg = the app id) or
        /// "requery" (after signing in; arg = the sign-in result). The card
        /// comes back as app_link_card_fetched.
        #[qinvokable]
        fn app_link_action(
            self: Pin<&mut ChatBackend>,
            op: &QString,
            url: &QString,
            chat_id: &QString,
            arg: &QString,
        );
        /// The next message's app link card (compose's, maybe collapsed),
        /// or "".
        #[qinvokable]
        fn set_next_app_card(self: Pin<&mut ChatBackend>, json: &QString);
        /// The next message's compose Loop component ({component_url,
        /// card_client_id}), or "".
        #[qinvokable]
        fn set_next_loop(self: Pin<&mut ChatBackend>, json: &QString);
        /// Send files (newline-separated paths or file:// URLs) to the open
        /// chat, with optional text, the way Teams does.
        #[qinvokable]
        fn send_files(self: Pin<&mut ChatBackend>, paths: &QString, text: &QString);
        /// As send_files, with the compose box's formatted text (its HTML)
        /// and the next message's delivery option.
        #[qinvokable]
        fn send_files_html(self: Pin<&mut ChatBackend>, paths: &QString, editor_html: &QString);
        /// Send a formatted message (the compose editor's rich text).
        #[qinvokable]
        fn send_rich(self: Pin<&mut ChatBackend>, editor_html: &QString);
        /// As send_rich, with the fun picker's emoticons, GIFs and stickers
        /// in the compose box (`media_json`: [{src, kind, id, title,
        /// unicode, url, width, height}]) sent in Teams' form.
        #[qinvokable]
        fn send_rich_media(
            self: Pin<&mut ChatBackend>,
            editor_html: &QString,
            media_json: &QString,
        );
        /// A chat or channel was opened (select_chat), the same one again
        /// included: whatever stood in the conversation's place gives way
        /// (a community's page).
        #[qsignal]
        fn chat_opened(self: Pin<&mut ChatBackend>, id: QString);
        /// Deleting this message failed (Teams' "Delete failed", 436560;
        /// TASK-0616).
        #[qsignal]
        fn delete_failed(self: Pin<&mut ChatBackend>, message_id: QString);
        /// Who reacted with `key` to a message (`load_reaction_users`): a
        /// JSON list of {mri, name, key, me}, in the service's order.
        #[qsignal]
        fn reaction_users_loaded(
            self: Pin<&mut ChatBackend>,
            message_id: QString,
            key: QString,
            users_json: QString,
        );
        /// A chat's draft changed from another device (Teams' roamed
        /// drafts): its compose box loads it again if untouched.
        #[qsignal]
        fn draft_arrived(self: Pin<&mut ChatBackend>, chat_id: QString);
        /// A chat's suggested replies arrived (JSON SuggestionSet or "null").
        #[qsignal]
        fn smart_replies_ready(self: Pin<&mut ChatBackend>, chat_id: QString, json: QString);
        /// A video_clip_load finished: {id, quality, path (file URL),
        /// qualities: [{id, height}], error}.
        #[qsignal]
        fn video_clip_ready(self: Pin<&mut ChatBackend>, id: QString, json: QString);
        /// Teams' Editor: a compose box's critiques (JSON [{id, start,
        /// length, category, word, suggestions}]).
        #[qsignal]
        fn editor_critiques(self: Pin<&mut ChatBackend>, doc: QString, critiques_json: QString);
        /// A Write with Copilot answer: the HTML so far (or whole, once
        /// `done`), its text, or an error.
        #[qsignal]
        fn compose_copilot_update(
            self: Pin<&mut ChatBackend>,
            request: QString,
            html: QString,
            text: QString,
            done: bool,
            error: QString,
        );
        /// A video_clip_upload finished: the recording's path and {id,
        /// url, error}.
        #[qsignal]
        fn video_clip_uploaded(self: Pin<&mut ChatBackend>, path: QString, json: QString);
        /// create_group_chat made the chat and opened it.
        #[qsignal]
        fn group_chat_created(self: Pin<&mut ChatBackend>, id: QString);
        /// Teams free's groups service refused a new chat (a personal
        /// account's start_external_chat or create_group_chat): its first
        /// message shows as "Failed to send." in the new chat form.
        #[qsignal]
        fn new_chat_refused(self: Pin<&mut ChatBackend>);
        /// create_meeting_private_chat made the group chat for a meeting
        /// chat tab (`oids` as asked; `chat_id` empty when it failed).
        #[qsignal]
        fn meeting_private_chat_created(
            self: Pin<&mut ChatBackend>,
            oids: QString,
            chat_id: QString,
        );
        /// answer_chat_request finished (`ok` false: it failed, the status
        /// bar says why).
        #[qsignal]
        fn chat_request_answered(
            self: Pin<&mut ChatBackend>,
            chat_id: QString,
            action: QString,
            ok: bool,
        );
        /// A card_invoke finished: its op, the outcome (JSON) and an error.
        #[qsignal]
        fn card_invoke_done(
            self: Pin<&mut ChatBackend>,
            op: QString,
            result: QString,
            error: QString,
        );
        /// A suggested_invoke finished (its message; an error or "").
        #[qsignal]
        fn suggested_invoke_done(self: Pin<&mut ChatBackend>, message_id: QString, error: QString);
        /// A chat message in the call's chat from someone else (Teams'
        /// chat bubble): their MRI, name and the message's text.
        #[qsignal]
        fn chat_bubble(self: Pin<&mut ChatBackend>, mri: QString, name: QString, text: QString);
        #[qsignal]
        fn url_preview_fetched(self: Pin<&mut ChatBackend>, url: QString, json: QString);
        #[qsignal]
        fn app_link_card_fetched(self: Pin<&mut ChatBackend>, url: QString, json: QString);

    }

    impl cxx_qt::Threading for ChatBackend {}
    impl cxx_qt::Constructor<()> for ChatBackend {}
}

use super::*;

#[path = "backend_open_timeline.rs"]
mod open_timeline;

domain::domain_slot!(CHAT, qobject::ChatBackend);

/// Your teams' tag cards for the To: line, kept 10 minutes (Teams keeps
/// them in its people-targeting cache).
static TAG_CARDS: std::sync::Mutex<Option<(std::time::Instant, Vec<serde_json::Value>)>> =
    std::sync::Mutex::new(None);

async fn my_tag_cards_cached(client: &TeamsClient) -> Vec<serde_json::Value> {
    if let Ok(g) = TAG_CARDS.lock()
        && let Some((at, cards)) = g.as_ref()
        && at.elapsed() < std::time::Duration::from_secs(600)
    {
        return cards.clone();
    }
    match api::teams::my_tag_cards(client).await {
        Ok(cards) => {
            if let Ok(mut g) = TAG_CARDS.lock() {
                *g = Some((std::time::Instant::now(), cards.clone()));
            }
            cards
        }
        Err(e) => {
            tracing::debug!("tag cards: {}", short_error(&e));
            Vec::new()
        }
    }
}
pub(crate) fn chats_json() -> QString {
    CHAT.with(|o| o.chats_json().clone()).unwrap_or_default()
}
pub(crate) fn set_chats_json(v: QString) {
    CHAT.with(|o| o.set_chats_json(v));
}
/// The list's load failed with nothing to show (Teams' load error and
/// Retry), or loaded again.
pub(crate) fn set_chats_failed(v: bool) {
    CHAT.with(|o| o.set_chats_failed(v));
}
pub(crate) fn set_messages_json(v: QString) {
    CHAT.with(|o| o.set_messages_json(v));
}
pub(crate) fn current_chat_id() -> QString {
    CHAT.with(|o| o.current_chat_id().clone())
        .unwrap_or_default()
}
pub(crate) fn set_current_chat_id(v: QString) {
    CHAT.with(|o| o.set_current_chat_id(v));
}
pub(crate) fn current_chat_name() -> QString {
    CHAT.with(|o| o.current_chat_name().clone())
        .unwrap_or_default()
}
pub(crate) fn set_current_chat_name(v: QString) {
    CHAT.with(|o| o.set_current_chat_name(v));
}
pub(crate) fn set_compose_copilot_json(v: QString) {
    CHAT.with(|o| o.set_compose_copilot_json(v));
}
pub(crate) fn set_channel_posts_at_top(v: bool) {
    CHAT.with(|o| o.set_channel_posts_at_top(v));
}
pub(crate) fn set_messages_cached(v: bool) {
    CHAT.with(|o| o.set_messages_cached(v));
}
pub(crate) fn set_report_result(v: QString) {
    CHAT.with(|o| o.set_report_result(v));
}
pub(crate) fn teams_json() -> QString {
    CHAT.with(|o| o.teams_json().clone()).unwrap_or_default()
}
pub(crate) fn editor_critiques(doc: QString, critiques_json: QString) {
    CHAT.with(|o| o.editor_critiques(doc, critiques_json));
}
pub(crate) fn compose_copilot_update(
    request: QString,
    html: QString,
    text: QString,
    done: bool,
    error: QString,
) {
    CHAT.with(|o| o.compose_copilot_update(request, html, text, done, error));
}

/// A chat's name in the chat list, if it's there (for the call code).
pub(crate) fn chat_name(id: &str) -> Option<String> {
    CHAT.with(|c| {
        c.rust()
            .chats
            .iter()
            .find(|c| c.get("id").and_then(|i| i.as_str()) == Some(id))
            .and_then(|c| c.get("name").or_else(|| c.get("title")))
            .and_then(|n| n.as_str())
            .map(str::to_string)
    })
    .flatten()
}

// Plain accessors for code outside the domain (Qt thread).
pub(crate) fn activity_json() -> QString {
    CHAT.with(|o| o.activity_json().clone()).unwrap_or_default()
}

#[derive(Default)]
pub struct ChatRust {
    find_json: QString,
    search_page_json: QString,
    search_in_json: QString,
    search_page_key: String,
    find_people_json: QString,
    /// The search Find in chat shows (newer searches drop older replies).
    find_key: String,
    contacts_json: QString,
    contacts_busy: bool,
    people_json: QString,
    new_chat_people_json: QString,
    new_chat_people_generation: u64,
    suggest_json: QString,
    suggest_generation: u64,
    goto_affinity_json: QString,
    goto_people_json: QString,
    /// When goto_affinity_json was last asked for.
    goto_affinity_at: Option<std::time::Instant>,
    people_query_generation: u64,
    reminders_json: QString,
    /// Reminders already due at the last read (no second banner), and
    /// when each was last set here (Teams skips a banner within 60 s).
    reminders_due_seen: HashSet<String>,
    /// Reminders rows' saves still on their way (message id → saved), so
    /// a read of the reminders meanwhile doesn't put the old mark back.
    reminders_saving: HashMap<String, bool>,
    activity_json: QString,
    activity_unread: i32,
    activity_more: bool,
    /// The older feed page's token (the chat service's syncState), and
    /// whether it is being read.
    pub(super) activity_older: Option<String>,
    pub(super) activity_paging: bool,
    /// An older page was read (a reload keeps what it brought).
    pub(super) activity_paged: bool,
    /// Activity items already seen (no banner for them again), once the
    /// first read set them: api::activity::banner_key, so a second reply
    /// or reaction folded into an item banners as Teams' does.
    activity_bannered: HashSet<String>,
    activity_read_once: bool,
    reminders_set_at: HashMap<String, i64>,
    chats_json: QString,
    messages_json: QString,
    chat_read_to: QString,
    current_chat_id: QString,
    current_chat_name: QString,
    folders_json: QString,
    communities_json: QString,
    chat_member_counts_json: QString,
    team_tags_json: QString,
    pub(super) folders: teams_cli::api::folders::Folders,
    share_state: QString,
    /// Where the last share went (the "View" button opens it).
    pub(super) shared_to: String,
    scheduled_json: QString,
    window_scheduled_json: QString,
    /// The next message from the compose goes at this time (Schedule
    /// message), epoch ms.
    pub(super) next_schedule_ms: Option<i64>,
    compose_copilot_json: QString,
    thread_windows_json: QString,
    channel_action_result: QString,
    channel_posts_at_top: bool,
    /// The threads open in windows ("<channel>;messageid=<post>").
    pub(super) thread_windows: Vec<String>,
    /// How many views show each chat window's timeline (`win:<chat>`): a
    /// pop-out chat window, a meeting chat tab, the lobby pane; or a post's
    /// thread (`<channel>;messageid=<post>`) in several views. It stays
    /// loaded until the last one closes.
    pub(super) chat_window_refs: HashMap<String, u32>,
    messages_has_older: bool,
    messages_loading_older: bool,
    messages_cached: bool,
    /// The open chat's messages load in progress (its chat and number),
    /// and whether another was asked for meanwhile: loads of one chat run
    /// one at a time, a burst of pushes folding into one more (TASK-0457).
    pub(super) messages_load: Option<(String, u64)>,
    pub(super) messages_load_again: bool,
    pub(super) messages_load_seq: u64,
    /// The open chat's scheduled messages are asked for once its messages
    /// are in: off the open's critical path (TASK-0493).
    pub(super) scheduled_after_load: bool,
    people_presence_json: QString,
    typing_text: QString,
    message_readers_json: QString,
    message_action_usage_json: QString,
    pinned_json: QString,
    report_result: QString,
    typing_avatar: QString,
    typing_avatar_id: QString,
    typing_chats_json: QString,
    chats_failed: bool,
    folder_limit: QString,
    drafts_json: QString,
    quick_views_version: i32,
    chat_members_json: QString,
    chat_meeting_json: QString,
    chat_notes_json: QString,
    fun_results_json: QString,
    custom_emoji_json: QString,
    custom_emoji_result: QString,
    custom_emoji_can_add: bool,
    custom_emoji_can_delete: bool,
    teams_json: QString,
    /// Bumped on every typing change so a stale clear timer does nothing.
    pub(super) typing_generation: u64,
    /// Who is typing in the open chat (key: MRI, else name), shown as
    /// whom, and until when (Teams keeps a typer 22 s after their last
    /// typing event).
    pub(super) typers: Vec<Typer>,
    /// Who is typing in any chat (chat id, typer key, until), for the
    /// chat list.
    pub(super) list_typers: Vec<(String, String, std::time::Instant)>,
    /// Bumped on every change of list_typers (a stale expiry does nothing).
    pub(super) list_typing_generation: u64,
    /// The message the next send quotes.
    pub(super) reply_quote: Option<api::messages::Quote>,
    pub(super) next_importance: String,
    /// The next message's link preview (compose's).
    pub(super) next_url_preview: Option<teams_cli::api::url_preview::UrlPreview>,
    /// Compose had none yet: fetch it as the message goes.
    pub(super) next_url_preview_on_send: bool,
    /// The next message's app link card (compose's).
    pub(super) next_app_card: Option<teams_cli::api::link_unfurl::AppCard>,
    /// The next message's compose Loop component.
    pub(super) next_loop: Option<teams_cli::api::outbox::LoopEmbed>,
    /// The media-store objects the next message carries (a recorded clip).
    pub(super) next_ams_refs: Vec<String>,
    /// The next message's pasted pictures' BlurHash (hash, AMS id).
    pub(super) next_blur_hash: Vec<(String, String)>,
    /// The next channel post's subject, headline and banner colour.
    pub(super) next_post: Option<NextPost>,
    pub(super) last_typing_sent: Option<std::time::Instant>,
    /// Chats with messages pushed since the user last opened them.
    pub(super) unread: UnreadChats,
    /// The chat list as loaded, before unread flags are applied.
    pub(super) chats: Vec<serde_json::Value>,
    /// The newest message id in the open chat.
    pub(super) newest_message_id: Option<(String, String)>,
    /// The last message id we marked read, per chat.
    pub(super) marked_read: ReadMarks,
    /// Availability by MRI for the other members of 1:1 chats.
    pub(super) presence: std::collections::HashMap<String, String>,
    /// Others' status messages and out of office, by MRI: {text, html,
    /// pinned, ooo} (Teams' banner over the compose box of a 1:1).
    pub(super) peer_notes: std::collections::HashMap<String, serde_json::Value>,
    /// The people views asked presence for (load_presences), by recency:
    /// the minute poll keeps the latest WATCHED_PRESENCES of them current.
    pub(super) presence_watch: crate::presence_watch::PresenceWatch,
    /// Settings ▸ Privacy ▸ Manage priority access (lowercase MRIs): their
    /// messages break through Do not disturb, as Teams' toasts do.
    pub(super) priority_people: HashSet<String>,
    /// The people tagged Notify when available (lowercase MRIs): their
    /// presence is pushed, and Teams' "Now available" / "Now offline"
    /// banner follows a change.
    pub(super) followed_people: HashSet<String>,
    /// Channels' layouts from the chat service (the teams list leaves some
    /// out), by channel id.
    pub(super) channel_layouts: std::collections::HashMap<String, String>,
    /// Teams you deleted this session (thread ids). Teams takes a deleted
    /// team out of its list at once; the teams list still returns it for a
    /// while, so reloads leave these out.
    pub(super) deleted_teams: HashSet<String>,
    /// Unsent drafts by chat id.
    pub(super) drafts: Option<HashMap<String, Draft>>,
}

impl Drop for ChatRust {
    fn drop(&mut self) {
        CHAT.unregister();
    }
}

impl cxx_qt::Constructor<()> for qobject::ChatBackend {
    type BaseArguments = ();
    type InitializeArguments = ();
    type NewArguments = ();

    fn route_arguments(_: ()) -> ((), (), ()) {
        ((), (), ())
    }

    fn new(_: ()) -> ChatRust {
        ChatRust::default()
    }

    fn initialize(self: Pin<&mut Self>, _: ()) {
        CHAT.register(self);
    }
}

impl qobject::ChatBackend {
    pub fn search_suggest(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string();
        let generation = self.rust().suggest_generation + 1;
        self.as_mut().rust_mut().suggest_generation = generation;
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: core_get(|b| b.user_mail().clone()).to_string(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        let qt = self.qt_thread();
        // Show what's in hand (a newer query since drops it).
        let publish = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                            q: String,
                            groups: Vec<serde_json::Value>| {
            let _ = qt.queue(move |mut this| {
                if this.rust().suggest_generation == generation {
                    let v = json!({ "query": q, "groups": groups });
                    this.as_mut()
                        .set_suggest_json(QString::from(v.to_string().as_str()));
                }
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let empty = q.trim().is_empty();
                // Nothing typed: the People row is Teams' top-N people.
                let (reply, people) = if empty {
                    let (r, p) = tokio::join!(
                        api::autosuggest::fetch("", &me, &tenant),
                        api::search::zero_state_people(&me.oid, &me.mail, &me.name)
                    );
                    (r?, p.unwrap_or_default())
                } else {
                    (
                        api::autosuggest::fetch(q.trim(), &me, &tenant).await?,
                        Vec::new(),
                    )
                };
                let names = suggest_names(&client, &reply).await;
                let mut groups = api::autosuggest::arrange(&reply, q.trim(), &me, people, &names);
                // The service's groups at once; the pictures and Viva
                // Engage's communities follow.
                publish(&qt, q.clone(), groups.clone());
                if empty {
                    return anyhow::Ok(());
                }
                let ams = client
                    .ams_url()
                    .unwrap_or_else(|| "https://us-api.asm.skype.com".into());
                for g in groups.iter_mut().filter(|g| g["id"] == "IMAGES") {
                    for it in g["items"].as_array_mut().into_iter().flatten() {
                        let id = it["ams"].as_str().unwrap_or_default().to_string();
                        if !image_cache_id_ok(&id) {
                            continue;
                        }
                        let img = api::messages::InlineImage {
                            url: format!("{ams}/v1/objects/{id}/views/imgo"),
                            id,
                            width: 0,
                            height: 0,
                            local_path: String::new(),
                        };
                        if let Ok(Ok(path)) = tokio::time::timeout(
                            std::time::Duration::from_secs(5),
                            cached_image(&client, &img),
                        )
                        .await
                        {
                            it["src"] = json!(format!("file://{}", path.display()));
                        }
                    }
                }
                // Communities last, as Teams lists them.
                if let Ok(Ok(hits)) = tokio::time::timeout(
                    std::time::Duration::from_secs(5),
                    api::search::communities(q.trim()),
                )
                .await
                    && let Some(g) = api::autosuggest::communities_group(&hits)
                {
                    groups.push(g);
                }
                publish(&qt, q.clone(), groups);
                anyhow::Ok(())
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("search suggestions failed: {}", short_error(&e));
            }
        });
    }

    pub fn search_suggest_kql(mut self: Pin<&mut Self>, spec: &QString) {
        let spec: serde_json::Value = serde_json::from_str(&spec.to_string()).unwrap_or_default();
        let key = spec["key"].as_str().unwrap_or_default().to_string();
        let generation = self.rust().suggest_generation + 1;
        self.as_mut().rust_mut().suggest_generation = generation;
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: core_get(|b| b.user_mail().clone()).to_string(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        let qt = self.qt_thread();
        // Show what's in hand (a newer box since drops it).
        let publish = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                            v: serde_json::Value| {
            let _ = qt.queue(move |mut this| {
                if this.rust().suggest_generation == generation {
                    this.as_mut()
                        .set_suggest_json(QString::from(v.to_string().as_str()));
                }
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let reply = api::autosuggest::fetch_kql(&spec, &me, &tenant).await?;
                let names = suggest_names(&client, &reply).await;
                let mut v = api::autosuggest::arrange_kql(&reply, &spec, &me, &names);
                v["query"] = json!(key);
                // The suggestions at once; a scoped Images answer's pictures
                // follow (as Recent images').
                publish(&qt, v.clone());
                // Fewer than the Messages pill's ten: the search service's
                // messages after them, as Teams backfills.
                if api::autosuggest::wants_backfill(&spec, &v) {
                    let reply = api::autosuggest::fetch_backfill(
                        &spec,
                        &me.oid,
                        &tenant,
                        &api::find::local_timezone(),
                    )
                    .await?;
                    let extra = api::autosuggest::backfill_messages(&reply, &me, &names);
                    tracing::debug!(
                        "message backfill: {} from the search service ({})",
                        extra.len(),
                        reply["EntitySets"][0]["ResultSets"][0]["Total"]
                    );
                    api::autosuggest::merge_backfill(&mut v, extra);
                    publish(&qt, v.clone());
                }
                if spec["scope"] == "images" {
                    let ams = client
                        .ams_url()
                        .unwrap_or_else(|| "https://us-api.asm.skype.com".into());
                    for g in v["groups"].as_array_mut().into_iter().flatten() {
                        for it in g["items"].as_array_mut().into_iter().flatten() {
                            let id = it["ams"].as_str().unwrap_or_default().to_string();
                            if !image_cache_id_ok(&id) {
                                continue;
                            }
                            let img = api::messages::InlineImage {
                                url: format!("{ams}/v1/objects/{id}/views/imgo"),
                                id,
                                width: 0,
                                height: 0,
                                local_path: String::new(),
                            };
                            if let Ok(Ok(path)) = tokio::time::timeout(
                                std::time::Duration::from_secs(5),
                                cached_image(&client, &img),
                            )
                            .await
                            {
                                it["src"] = json!(format!("file://{}", path.display()));
                            }
                        }
                    }
                    publish(&qt, v);
                }
                anyhow::Ok(())
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("search suggestions failed: {}", short_error(&e));
            }
        });
    }

    pub fn load_goto_affinity(mut self: Pin<&mut Self>) {
        // Teams keeps the scores a day (its cache expiry).
        if self
            .rust()
            .goto_affinity_at
            .is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(86_400))
        {
            return;
        }
        self.as_mut().rust_mut().goto_affinity_at = Some(std::time::Instant::now());
        let upn = core_get(|b| b.user_mail().clone()).to_string();
        let me = api::autosuggest::Me {
            oid: String::new(),
            mri: core_get(|b| b.user_mri().clone()).to_string(),
            mail: upn.clone(),
            name: core_get(|b| b.user_name().clone()).to_string(),
        };
        if upn.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = api::autosuggest::Me {
                    oid: client.object_id().unwrap_or_default(),
                    ..me
                };
                let tenant = client.tenant_id().unwrap_or_default();
                let reply = api::autosuggest::fetch_affinity(&upn, &me, &tenant).await?;
                tracing::debug!(
                    "go-to affinity reply: {}",
                    reply.to_string().chars().take(600).collect::<String>()
                );
                anyhow::Ok(api::autosuggest::affinity_scores(&reply))
            }
            .await;
            match result {
                Ok(v) => {
                    tracing::info!(
                        "go-to affinity: {} scores",
                        v["scores"].as_object().map_or(0, |o| o.len())
                    );
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_goto_affinity_json(QString::from(v.to_string().as_str()));
                    });
                }
                // (Not asked again today: go-to ranks without them.)
                Err(e) => tracing::warn!("go-to affinity scores failed: {}", short_error(&e)),
            }
        });
    }

    pub fn load_goto_people(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let reply = api::search::top_n_reply(&oid).await?;
                anyhow::Ok(api::search::goto_people(&reply, &oid))
            }
            .await;
            match result {
                Ok(people) => {
                    let v = serde_json::Value::Array(people).to_string();
                    let _ = qt.queue(move |mut this| {
                        if this.rust().goto_people_json.to_string() != v {
                            this.as_mut()
                                .set_goto_people_json(QString::from(v.as_str()));
                        }
                    });
                }
                Err(e) => tracing::warn!("go-to top people failed: {}", short_error(&e)),
            }
        });
    }

    pub fn search_people(self: Pin<&mut Self>, query: &QString) {
        self.search_people_impl(query, false)
    }

    pub fn search_people_with_me(self: Pin<&mut Self>, query: &QString) {
        self.search_people_impl(query, true)
    }

    pub(super) fn search_people_impl(mut self: Pin<&mut Self>, query: &QString, include_me: bool) {
        let q = query.to_string();
        let generation = self.rust().people_query_generation + 1;
        self.as_mut().rust_mut().people_query_generation = generation;
        if q.trim().len() < 2 {
            self.as_mut().set_people_json(QString::from("[]"));
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::directory::search_directory(&client, &q, include_me).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                // A newer query has been typed since.
                if this.rust().people_query_generation != generation {
                    return;
                }
                match result {
                    Ok(people) => {
                        let text = serde_json::to_string(&people).unwrap_or_else(|_| "[]".into());
                        this.as_mut().set_people_json(QString::from(text.as_str()));
                    }
                    Err(e) => tracing::warn!("people search failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn new_chat_people(mut self: Pin<&mut Self>, query: &QString) {
        let q = query.to_string().trim().to_string();
        let generation = self.rust().new_chat_people_generation + 1;
        self.as_mut().rust_mut().new_chat_people_generation = generation;
        let (my_mail, my_name) = (
            core_get(|b| b.user_mail().clone()).to_string(),
            core_get(|b| b.user_name().clone()).to_string(),
        );
        // Your chats, for Teams' local chat search.
        let mut local: Vec<api::search::LocalChat> = self
            .rust()
            .chats
            .iter()
            .map(|c| api::search::LocalChat {
                id: c["id"].as_str().unwrap_or_default().to_string(),
                // A named group chat's own name (Teams leaves unnamed ones out).
                topic: if c["named"].as_bool().unwrap_or(false) {
                    c["name"].as_str().unwrap_or_default().to_string()
                } else {
                    String::new()
                },
                group: c["isGroup"].as_bool().unwrap_or(false),
                meeting: c["meeting"].as_bool().unwrap_or(false),
                time: c["time"]
                    .as_str()
                    .and_then(teams_cli::clock::parse_instant)
                    .map(teams_cli::clock::millis)
                    .unwrap_or(0),
                channel_team: String::new(),
            })
            .collect();
        // And your teams' channels (Teams searches its teams store too).
        let teams: serde_json::Value =
            serde_json::from_str(&self.teams_json().to_string()).unwrap_or_default();
        let activity = CHANNEL_ACTIVITY
            .lock()
            .map(|m| m.clone())
            .unwrap_or_default();
        for t in teams.as_array().into_iter().flatten() {
            for ch in t["channels"].as_array().into_iter().flatten() {
                let id = ch["id"].as_str().unwrap_or_default().to_string();
                local.push(api::search::LocalChat {
                    time: activity.get(&id).copied().unwrap_or(0),
                    id,
                    topic: ch["name"].as_str().unwrap_or_default().to_string(),
                    channel_team: t["name"].as_str().unwrap_or_default().to_string(),
                    ..Default::default()
                });
            }
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await.ok();
                // A personal account's picker: Teams free's people search
                // and your named group chats (Teams free has no
                // directory, channels or teams).
                if let Some(c) = client.as_ref().filter(|c| c.is_personal()) {
                    let mut items = api::search::personal_people(c, &q).await?;
                    let needle = q.to_lowercase();
                    if !needle.is_empty() {
                        items.extend(
                            local
                                .iter()
                                .filter(|l| l.group && !l.meeting && l.channel_team.is_empty() && l.topic.to_lowercase().contains(&needle))
                                .map(|l| json!({ "kind": "chat", "id": l.id, "name": l.topic, "group": true })),
                        );
                    }
                    return anyhow::Ok(items);
                }
                let me = client.as_ref().and_then(|c| c.object_id()).unwrap_or_default();
                // Your teams' tags (Teams' teamTagResults), fetched once in a
                // while: a failure only leaves them out.
                let tags = match &client {
                    Some(c) if !q.is_empty() => my_tag_cards_cached(c).await,
                    _ => Vec::new(),
                };
                let items: Vec<serde_json::Value> = if q.is_empty() {
                    api::search::zero_state_people(&me, &my_mail, &my_name).await?
                        .into_iter()
                        .map(|mut p| { p["id"] = p["oid"].clone(); p["kind"] = "person".into(); p })
                        .collect()
                } else {
                    api::search::new_chat_suggestions_with(&q, &me, &local, &tags).await?
                };
                anyhow::Ok(items)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().new_chat_people_generation != generation {
                    return;
                }
                match result {
                    Ok(items) => {
                        // Chats, channels and teams open; people (and lists)
                        // are picked.
                        let items: Vec<serde_json::Value> = items
                            .into_iter()
                            .map(|p| {
                                let kind = p["kind"].as_str().unwrap_or("person").to_string();
                                json!({ "id": p["id"], "name": p["name"], "plain_name": p["plain_name"], "sub": p["sub"], "guest": p["guest"], "upn": p["upn"], "external": p["external"],
                                        "kind": kind, "chat": matches!(kind.as_str(), "chat" | "channel" | "team"), "group": p["group"],
                                        "team": p["team"], "count": p["count"] })
                            })
                            .collect();
                        let v = json!({ "query": q, "items": items });
                        this.as_mut().set_new_chat_people_json(QString::from(v.to_string().as_str()));
                    }
                    Err(e) => tracing::warn!("new chat suggestions failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn find_in_chat(
        mut self: Pin<&mut Self>,
        key: &QString,
        thread: &QString,
        keywords: &QString,
        filters_json: &QString,
        from: i32,
    ) {
        let key = key.to_string();
        let thread = thread.to_string();
        let keywords = keywords.to_string().trim().to_string();
        let filters: api::find::Filters =
            serde_json::from_str(&filters_json.to_string()).unwrap_or_default();
        let from = from.max(0) as usize;
        // Earlier pages stay while the next one loads.
        let mut shown: serde_json::Value =
            serde_json::from_str(&self.rust().find_json.to_string()).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "hits": [], "terms": [], "total": 0, "more": false });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().find_key = key.clone();
        self.as_mut()
            .set_find_json(QString::from(shown.to_string().as_str()));
        if thread.is_empty()
            || (keywords.is_empty()
                && filters.from_mail.is_empty()
                && filters.start.is_empty()
                && !filters.attachment
                && !filters.mentions)
        {
            shown["loading"] = false.into();
            self.as_mut()
                .set_find_json(QString::from(shown.to_string().as_str()));
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let tenant = client.tenant_id().unwrap_or_default();
                let mut filters = filters;
                // A channel's Files search names its folder.
                if filters.files
                    && thread.ends_with("@thread.tacv2")
                    && filters.channel_path.is_empty()
                {
                    let folder =
                        api::drive::channel_folder(&client, &filters.channel_group, &thread)
                            .await?;
                    filters.channel_path = api::find::folder_path(&folder.web_url);
                }
                api::find::search(
                    &client,
                    &thread,
                    &keywords,
                    &filters,
                    from,
                    &api::find::local_timezone(),
                    &oid,
                    &tenant,
                )
                .await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().find_key != key {
                    return;
                }
                let mut shown = shown;
                shown["loading"] = false.into();
                match result {
                    Ok(found) => {
                        let mut hits = shown["hits"].as_array().cloned().unwrap_or_default();
                        hits.extend(found.hits.iter().map(|h| json!(h)));
                        shown["hits"] = hits.into();
                        shown["total"] = found.total.into();
                        shown["more"] = found.more.into();
                        shown["terms"] = json!(found.terms);
                    }
                    Err(e) => {
                        tracing::warn!("find in chat failed: {}", short_error(&e));
                        shown["error"] = short_error(&e).into();
                    }
                }
                this.as_mut()
                    .set_find_json(QString::from(shown.to_string().as_str()));
            });
        });
    }

    pub fn search_page(
        mut self: Pin<&mut Self>,
        key: &QString,
        tab: &QString,
        keywords: &QString,
        filters_json: &QString,
        from: i32,
    ) {
        let key = key.to_string();
        let tab = tab.to_string();
        let keywords = keywords.to_string().trim().to_string();
        let filters: api::search::Filters =
            serde_json::from_str(&filters_json.to_string()).unwrap_or_default();
        let from = from.max(0) as usize;
        let mut shown: serde_json::Value =
            serde_json::from_str(&self.rust().search_page_json.to_string()).unwrap_or_default();
        if from == 0 || shown["key"] != key.as_str() {
            shown = json!({ "key": key, "tab": tab, "page": null });
        }
        shown["loading"] = true.into();
        shown["error"] = "".into();
        self.as_mut().rust_mut().search_page_key = key.clone();
        self.as_mut()
            .set_search_page_json(QString::from(shown.to_string().as_str()));
        // Nothing typed but the search box's filters (Press Enter to view
        // all files after a from: or filetype: pill): the filters alone.
        let filtered = !filters.person_mail.is_empty()
            || !filters.in_thread.is_empty()
            || !filters.file_type.is_empty()
            || filters.mentions
            || filters.attachment;
        if keywords.is_empty() && !filtered {
            shown["loading"] = false.into();
            self.as_mut()
                .set_search_page_json(QString::from(shown.to_string().as_str()));
            return;
        }
        let qt = self.qt_thread();
        // The service's rows show at once (TASK-0496); the whole messages
        // and pictures replace those rows in place once read, so a later
        // page loaded meanwhile stays.
        let fill_key = key.clone();
        let show = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                         result: anyhow::Result<api::search::Page>| {
            let (key, mut shown) = (key.clone(), shown.clone());
            let _ = qt.queue(move |mut this| {
                if this.rust().search_page_key != key {
                    return;
                }
                shown["loading"] = false.into();
                match result {
                    Ok(page) => {
                        let mut p = json!(page);
                        // More results: the earlier pages stay, the next appended.
                        if from > 0 {
                            for k in ["messages", "files", "images"] {
                                let mut hits = shown["page"][k]["hits"]
                                    .as_array()
                                    .cloned()
                                    .unwrap_or_default();
                                hits.extend(p[k]["hits"].as_array().cloned().unwrap_or_default());
                                p[k]["hits"] = hits.into();
                            }
                        }
                        shown["page"] = p;
                    }
                    Err(e) => {
                        tracing::warn!("search failed: {}", short_error(&e));
                        shown["error"] = short_error(&e).into();
                    }
                }
                this.as_mut()
                    .set_search_page_json(QString::from(shown.to_string().as_str()));
            });
        };
        let show_filled = move |qt: &cxx_qt::CxxQtThread<qobject::ChatBackend>,
                                page: api::search::Page| {
            let key = fill_key.clone();
            let _ = qt.queue(move |mut this| {
                if this.rust().search_page_key != key {
                    return;
                }
                let mut shown: serde_json::Value =
                    serde_json::from_str(&this.rust().search_page_json.to_string())
                        .unwrap_or_default();
                if !fill_search_rows(&mut shown, &json!(page)) {
                    return;
                }
                this.as_mut()
                    .set_search_page_json(QString::from(shown.to_string().as_str()));
            });
        };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let oid = client.object_id().unwrap_or_default();
                let tenant = client.tenant_id().unwrap_or_default();
                let page = api::search::search(
                    &tab,
                    &keywords,
                    &filters,
                    from,
                    &api::find::local_timezone(),
                    &oid,
                    &tenant,
                )
                .await?;
                anyhow::Ok((client, page))
            }
            .await;
            let (client, mut page) = match result {
                Ok(r) => r,
                Err(e) => {
                    show(&qt, Err(e));
                    return;
                }
            };
            show(&qt, Ok(page.clone()));
            api::search::fill(&client, &mut page).await;
            // Images: the pictures, cached as the chat caches them.
            for h in page
                .images
                .hits
                .iter_mut()
                .filter(|h| !h.image_ams.is_empty())
            {
                let img = api::messages::InlineImage {
                    id: h.image_id.clone(),
                    url: h.image_ams.clone(),
                    width: 0,
                    height: 0,
                    local_path: String::new(),
                };
                if let Ok(path) = cached_image(&client, &img).await {
                    h.image_url = format!("file://{}", path.display());
                }
            }
            show_filled(&qt, page);
        });
    }

    pub fn search_in_suggest(self: Pin<&mut Self>, keyword: &QString) {
        let keyword = keyword.to_string().trim().to_string();
        if keyword.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = api::search::in_suggestions(&keyword).await;
            let groups: Vec<serde_json::Value> = match result {
                Ok(v) => v["Groups"].as_array().into_iter().flatten().map(|g| {
                    let items: Vec<serde_json::Value> = g["Suggestions"].as_array().into_iter().flatten().map(|x| json!({
                        "name": x["Name"], "thread": x["ThreadId"], "group": x["GroupId"], "team": x["TeamName"],
                        "kind": match x["EntityType"].as_str().unwrap_or_default() { "TeamSuggestion" => "team", "ChannelSuggestion" => "channel", _ => "chat" },
                    })).collect();
                    json!({ "type": g["Type"], "items": items })
                }).collect(),
                Err(e) => {
                    tracing::warn!("search In suggestions: {}", short_error(&e));
                    Vec::new()
                }
            };
            let v = json!({ "keyword": keyword, "groups": groups });
            let _ = qt.queue(move |mut this| this.as_mut().set_search_in_json(QString::from(v.to_string().as_str())));
        });
    }

    pub fn find_people(self: Pin<&mut Self>, channel: &QString, keyword: &QString) {
        let (channel, keyword) = (channel.to_string(), keyword.to_string().trim().to_string());
        if channel.is_empty() || keyword.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::channels::profile_search(&client, &channel, &keyword, 15, true).await
            }
            .await;
            let people: Vec<serde_json::Value> = match result {
                Ok(p) => p
                    .iter()
                    .map(|p| json!({ "mri": p.mri, "name": p.name, "mail": p.mail }))
                    .collect(),
                Err(e) => {
                    tracing::warn!("find people: {}", short_error(&e));
                    Vec::new()
                }
            };
            let v = json!({ "keyword": keyword, "people": people });
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_find_people_json(QString::from(v.to_string().as_str()))
            });
        });
    }

    pub fn contacts_load(self: Pin<&mut Self>) {
        self.contacts_reload(String::new());
    }

    /// Load the contacts, with the notice Teams shows for the change just
    /// made ("Contact saved.", …) when there is one.
    pub(super) fn contacts_reload(mut self: Pin<&mut Self>, notice: String) {
        self.as_mut().set_contacts_busy(true);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // A personal account: Teams free's buddy list and block list.
                if client.is_personal() {
                    return personal_people_json(&client, notice).await;
                }
                // Teams' contacts service: the contacts and their categories.
                let (contacts, categories) = api::contacts::list(&client).await?;
                anyhow::Ok(
                    json!({ "contacts": contacts, "categories": categories, "notice": notice,
                                   "at": teams_cli::clock::now_ms() }),
                )
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().set_contacts_busy(false);
                let text = match result {
                    Ok(v) => v.to_string(),
                    Err(e) => {
                        tracing::warn!("contacts: {}", short_error(&e));
                        json!({ "error": short_error(&e) }).to_string()
                    }
                };
                this.as_mut()
                    .set_contacts_json(QString::from(text.as_str()));
            });
        });
    }

    /// Run a contacts change, then reload.
    pub(super) fn contacts_change<F, Fut>(mut self: Pin<&mut Self>, notice: &str, f: F)
    where
        F: FnOnce(TeamsClient) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = anyhow::Result<()>> + Send,
    {
        self.as_mut().set_contacts_busy(true);
        let qt = self.qt_thread();
        let notice = notice.to_string();
        runtime().spawn(async move {
            let result = async { f(TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().contacts_reload(notice),
                Err(e) => {
                    tracing::warn!("Contacts change: {}", short_error(&e));
                    this.as_mut().set_contacts_busy(false);
                    core_status(QString::from(short_error(&e).as_str()));
                }
            });
        });
    }

    pub fn contacts_add(self: Pin<&mut Self>, contact_json: &QString) {
        let text = contact_json.to_string();
        self.contacts_change("Contact saved.", move |c| async move {
            let new: api::contacts::NewContact = serde_json::from_str(&text)?;
            api::contacts::create(&c, &new).await.map(|_| ())
        });
    }

    pub fn contacts_favorite(self: Pin<&mut Self>, contact_json: &QString, on: bool) {
        let v: serde_json::Value =
            serde_json::from_str(&contact_json.to_string()).unwrap_or_default();
        let f = move |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let (id, mri, email) = (f("id"), f("mri"), f("email"));
        self.contacts_change("", move |c| async move {
            api::contacts::set_favorite(&c, &id, &mri, &email, on).await
        });
    }

    pub fn contacts_delete(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        self.contacts_change("Contact deleted.", move |c| async move {
            api::contacts::delete(&c, &id).await
        });
    }

    pub fn contacts_op(self: Pin<&mut Self>, op: &QString, json: &QString) {
        let (op, text) = (op.to_string(), json.to_string());
        let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
        let on = v["on"].as_bool().unwrap_or(false);
        let contact: api::contacts::Contact =
            serde_json::from_value(v["contact"].clone()).unwrap_or_default();
        // Teams' notices (its People app's toasts and calling's speed dial
        // strings).
        let notice = match op.as_str() {
            "add" | "edit" => "Contact saved.",
            // A personal account's People app (Teams free shows no toast
            // for these).
            "tflBlock" | "tflDelete" | "tflForget" | "tflAdd" => "",
            "speedDial" if on => "Added to speed dial.",
            "speedDial" => "Removed from speed dial.",
            _ => "",
        };
        self.contacts_change(notice, move |c| async move {
            match op.as_str() {
                "add" => {
                    let p: api::contacts::PickedContact =
                        serde_json::from_value(v["form"].clone())?;
                    api::contacts::add_picked(&c, &p).await
                }
                "edit" => {
                    let e: api::contacts::ContactEdit = serde_json::from_value(v["form"].clone())?;
                    api::contacts::edit(&c, &contact, &e).await
                }
                "favorite" => {
                    api::contacts::set_favorite(&c, &contact.id, &contact.mri, &contact.email, on)
                        .await
                }
                "speedDial" => {
                    api::contacts::set_speed_dial(&c, &contact.id, &contact.mri, &contact.email, on)
                        .await
                }
                "tflBlock" => {
                    api::tfl_people::set_blocked(&c, v["mri"].as_str().unwrap_or_default(), on)
                        .await
                }
                "tflDelete" => {
                    api::tfl_people::delete(&c, v["mri"].as_str().unwrap_or_default()).await
                }
                "tflForget" => {
                    api::tfl_people::forget(&c, v["mri"].as_str().unwrap_or_default()).await
                }
                "tflAdd" => api::tfl_people::add(&c, v["mri"].as_str().unwrap_or_default()).await,
                "category" => {
                    api::contacts::set_category(
                        &c,
                        &contact,
                        v["name"].as_str().unwrap_or_default(),
                        v["color"].as_str().unwrap_or_default(),
                        on,
                    )
                    .await
                }
                _ => anyhow::bail!("Unknown contacts change"),
            }
        });
    }

    /// Teams free's Invite to Teams: your invite link, copied ("Link
    /// copied to clipboard", or "Failed to copy the link").
    pub fn people_invite_link(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::tfl_people::invite_link(&client).await
            }
            .await;
            let _ = qt.queue(move |_| match result {
                Ok(link) => {
                    if let Ok(t) = std::ffi::CString::new(link) {
                        // SAFETY: a NUL-terminated string, copied by Qt
                        // before returning.
                        unsafe { ost_set_clipboard(t.as_ptr(), c"".as_ptr()) };
                    }
                    core_toast(&tr("Link copied to clipboard"), "success");
                }
                Err(e) => {
                    tracing::warn!("Invite link: {}", short_error(&e));
                    core_toast(&tr("Failed to copy the link"), "error");
                }
            });
        });
    }

    pub fn set_message_reminder(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        reply_chain: &QString,
        due_ms: f64,
    ) {
        let id = message_id.to_string();
        let conv = window_channel(&self.chat_of(&id)).to_string();
        let chain = reply_chain.to_string();
        let due = due_ms as i64;
        if due <= 0 {
            return;
        }
        // Teams writes the due time on the message at once (its optimistic
        // response) and puts it back if the call fails.
        let before = self.shown_reminder(&id);
        self.as_mut()
            .rust_mut()
            .reminders_set_at
            .insert(id.clone(), teams_cli::clock::now_ms());
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = due));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, due).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().reminder_toast();
                    this.as_mut().load_reminders_soon();
                }
                Err(e) => {
                    tracing::warn!("reminder not set: {}", short_error(&e));
                    CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be set."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                }
            });
        });
    }

    pub fn remove_message_reminder(
        self: Pin<&mut Self>,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let id = message_id.to_string();
        let conv = window_channel(&self.chat_of(&id)).to_string();
        let chain = reply_chain.to_string();
        let before = self.shown_reminder(&id);
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_reminder(&client, &conv, &chain, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().load_reminders_soon(),
                Err(e) => {
                    tracing::warn!("reminder not removed: {}", short_error(&e));
                    CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = before));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be removed."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                }
            });
        });
    }

    /// A shown message's reminder due time (0: none).
    pub(super) fn shown_reminder(&self, message_id: &str) -> i64 {
        server_timelines()
            .lock()
            .unwrap()
            .values()
            .flat_map(|t| t.iter())
            .find(|m| m.id == message_id)
            .map(|m| m.reminder_due)
            .unwrap_or(0)
    }

    /// Teams' "A reminder has been set." with View (the Reminders view).
    pub(super) fn reminder_toast(self: Pin<&mut Self>) {
        with_core(|b| b.toast_with(&tr("A reminder has been set."), "", "success", "reminders"));
    }

    pub fn load_activity(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let (items, older) =
                    api::activity::feed_page(&client, ACTIVITY_LIMIT, None).await?;
                // The badge counts what arrived since Activity was last
                // opened (the feed's read position), as in Teams; each
                // item's own bold state is separate.
                // (a personal account's feed is a thread of its own,
                // known once the feed is read)
                let seen = match api::activity::feed_conversation(&client) {
                    Some(feed) => api::messages::my_read_horizon(&client, &feed)
                        .await
                        .unwrap_or(None)
                        .unwrap_or(0),
                    None => 0,
                };
                anyhow::Ok((items, seen, older))
            }
            .await;
            match result {
                Ok((items, seen, older)) => {
                    let unread = items
                        .iter()
                        .filter(|i| i.id.parse::<u64>().is_ok_and(|id| id > seen))
                        .count() as i32;
                    let _ = qt.queue(move |mut this| {
                        // Older pages already read stay under the newest
                        // (Teams' feed only grows at the top), with their
                        // token.
                        let paged = this.rust().activity_paged;
                        let mut list: Vec<serde_json::Value> = items
                            .iter()
                            .filter_map(|i| serde_json::to_value(i).ok())
                            .collect();
                        let mut older = older;
                        if paged {
                            let oldest = items.last().map(|i| i.time.clone()).unwrap_or_default();
                            let have: HashSet<String> =
                                items.iter().map(|i| i.id.clone()).collect();
                            let before: Vec<serde_json::Value> =
                                serde_json::from_str(&this.rust().activity_json.to_string())
                                    .unwrap_or_default();
                            // (The new first page reaches the items already
                            // held: keep those and their older pages. If it
                            // doesn't, a gap lies between, which only the
                            // new page's own continuation can fill: start
                            // paging over from it.)
                            let joins = before
                                .iter()
                                .any(|i| i["id"].as_str().is_some_and(|id| have.contains(id)));
                            if joins {
                                list.extend(before.into_iter().filter(|i| {
                                    i["id"].as_str().is_some_and(|id| !have.contains(id))
                                        && i["time"].as_str().unwrap_or_default() < oldest.as_str()
                                }));
                                older = this.rust().activity_older.clone();
                            } else {
                                this.as_mut().rust_mut().activity_paged = false;
                            }
                        }
                        let json = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
                        // Count first, so anything reacting to the feed sees it.
                        this.as_mut().set_activity_unread(unread);
                        this.as_mut()
                            .set_activity_json(QString::from(json.as_str()));
                        this.as_mut().set_activity_more(older.is_some());
                        this.as_mut().rust_mut().activity_older = older;
                        this.as_mut().banner_new_activity(&items);
                    });
                }
                Err(e) => tracing::warn!("activity failed: {}", short_error(&e)),
            }
        });
    }

    /// Teams' banner for each new Activity item whose type's setting is
    /// "Show in Activity and banner" (api::activity::banner_wanted): the
    /// headline over where it happened and the preview; clicking opens the
    /// item in Activity. The first read only notes what's there.
    pub(super) fn banner_new_activity(
        mut self: Pin<&mut Self>,
        items: &[api::activity::ActivityItem],
    ) {
        let first = !self.rust().activity_read_once;
        let fresh: Vec<&api::activity::ActivityItem> = items
            .iter()
            .filter(|i| {
                !self
                    .rust()
                    .activity_bannered
                    .contains(&api::activity::banner_key(i))
            })
            .collect();
        {
            let mut r = self.as_mut().rust_mut();
            r.activity_read_once = true;
            r.activity_bannered
                .extend(items.iter().map(api::activity::banner_key));
        }
        if first || fresh.is_empty() {
            return;
        }
        let all: serde_json::Value =
            serde_json::from_str(&settings::settings_json()).unwrap_or_default();
        let toast = &all["props"]["userPersonalSettings"]["toastSettings"];
        let apps = &all["props"]["userGraphSettings"];
        let now = teams_cli::clock::now_ms();
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        if in_call && (calling::call_notifications_muted() || !prefs.during_calls) {
            return;
        }
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        // Priority access, per item as for chat messages (Teams'
        // isFromPriorityContact: a mention or a reaction from one of them):
        // urgent to the toast rule, the desktop's Do not disturb and, with
        // "Always allow urgent and priority contact notifications", Mute all.
        let priority_people = self.rust().priority_people.clone();
        let gate = |it: &api::activity::ActivityItem| -> Option<Toast> {
            let priority = from_priority_contact(
                false,
                matches!(
                    it.kind.as_str(),
                    "mention" | "tagMention" | "mentionInChat" | "reaction"
                ),
                &it.actor_mri,
                &priority_people,
            );
            if prefs.mute_all && !(priority && prefs.allow_urgent_when_muted) {
                return None;
            }
            let decision = toast_decision(&availability, presenting, priority);
            (decision != Toast::Drop && !desktop_dnd_holds(priority)).then_some(decision)
        };
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&availability),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy);
        // Oldest first, so the newest ends on top.
        let open_chat = core_window_active()
            .then(|| self.rust().current_chat_id.to_string())
            .filter(|c| !c.is_empty());
        for it in fresh.into_iter().rev() {
            if !api::activity::banner_wanted(it, toast, apps, now) {
                continue;
            }
            let Some(decision) = gate(it) else {
                continue;
            };
            // (Not for the conversation you're looking at, as chat banners.)
            if open_chat.as_deref() == Some(it.thread_id.as_str()) {
                continue;
            }
            tracing::info!(kind = %it.activity_type, sub = %it.activity_subtype, "activity banner");
            let place = if it.channel.is_empty() {
                it.context.clone()
            } else {
                format!("{} > {}", it.context, it.channel)
            };
            let preview = if prefs.previews {
                it.preview.chars().take(NOTIFICATION_BODY_CHARS).collect()
            } else {
                tr("Message preview hidden")
            };
            let (title, subtitle, text) = if decision == Toast::Redacted {
                (
                    tr("You have a new notification"),
                    String::new(),
                    String::new(),
                )
            } else {
                (it.title.clone(), place, preview)
            };
            if banners_available() {
                let banner = serde_json::json!({
                    "id": format!("activity:{}", it.id),
                    "kind": "standard",
                    "title": title, "subtitle": subtitle, "text": text,
                    "view": format!("activity:{}", it.id),
                    "senderMri": it.actor_mri, "senderName": it.actor_name,
                    "seconds": prefs.seconds,
                    "silent": silent,
                    "sound": prefs.sound_file,
                });
                with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            } else {
                // No banner window: the desktop's notification, whose
                // click opens the item in Activity.
                // (Its place first and the sound and time as Settings
                // say, as a chat message's.)
                let qt = self.qt_thread();
                let id = it.id.clone();
                let body = if subtitle.is_empty() {
                    text
                } else {
                    format!("{subtitle}\n{text}")
                };
                let mut toast =
                    crate::notify_bus::Toast::new(title, body).action("default", &tr("Open"));
                toast.suppress_sound = Some(silent);
                toast.timeout_ms = i32::try_from(prefs.seconds * 1000).unwrap_or(-1);
                crate::notify_bus::spawn_show(
                    toast,
                    Some(Box::new(move |action| {
                        if action == "default" {
                            let _ = qt.queue(move |mut this| {
                                with_core(|b| b.activate_requested());
                                this.as_mut()
                                    .activity_item_requested(QString::from(id.as_str()));
                            });
                        }
                    })),
                );
            }
        }
    }

    /// Read the reminders now and again shortly: the service writes the
    /// 48:reminders record a second or so after a change, and an edit or
    /// removal comes with no push.
    pub(super) fn load_reminders_soon(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        self.load_reminders();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
            let _ = qt.queue(|this| this.load_reminders());
        });
    }

    pub fn load_reminders(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::quick_views::reminders(&client, teams_cli::clock::now_ms()).await
            }
            .await;
            match result {
                Ok((items, whole)) => {
                    let _ = qt.queue(move |mut this| this.as_mut().publish_reminders(items, whole));
                }
                Err(e) => tracing::warn!("reminders unavailable: {}", short_error(&e)),
            }
        });
    }

    /// Show the reminders, and Teams' "Reminder due" banner for each that
    /// came due since the last read (none on the first read, none for one
    /// set here in the last minute; several at once: "{n} reminders due").
    pub(super) fn publish_reminders(
        mut self: Pin<&mut Self>,
        items: Vec<api::quick_views::ReminderItem>,
        whole: bool,
    ) {
        let now = teams_cli::clock::now_ms();
        let first = self.rust().reminders_json.is_empty();
        let due: Vec<&api::quick_views::ReminderItem> = items.iter().filter(|r| r.is_due).collect();
        let fresh: Vec<&api::quick_views::ReminderItem> = due
            .iter()
            .copied()
            .filter(|r| r.banner && !self.rust().reminders_due_seen.contains(&r.item.message_id))
            .filter(|r| {
                self.rust()
                    .reminders_set_at
                    .get(&r.item.message_id)
                    .is_none_or(|t| now - t > 60_000)
            })
            .collect();
        if !first && !fresh.is_empty() {
            let prefs = notify_prefs(&settings::settings_json(), &load_settings());
            // (The desktop's Do not disturb holds them too, when you asked.)
            if prefs.reminder_banners && !prefs.mute_all && !desktop_dnd_holds(false) {
                let one = fresh[0];
                let (title, text) = if fresh.len() > 1 {
                    (
                        tr("%1 reminders due").replace("%1", &fresh.len().to_string()),
                        tr("View your reminders"),
                    )
                } else {
                    let place = if one.item.topic.is_empty() {
                        one.item.sender.clone()
                    } else if one.item.sender.is_empty() {
                        one.item.topic.clone()
                    } else {
                        format!("{} > {}", one.item.topic, one.item.sender)
                    };
                    (
                        tr("Reminder due"),
                        if place.is_empty() {
                            tr("View your reminders")
                        } else {
                            place
                        },
                    )
                };
                let banner = serde_json::json!({
                    "id": format!("reminder:{}", one.stream_id),
                    "kind": "standard",
                    "title": &title, "subtitle": "", "text": &text,
                    "view": "reminders",
                    "senderMri": if fresh.len() > 1 { "" } else { one.item.sender_mri.as_str() },
                    "senderName": if fresh.len() > 1 { "" } else { one.item.sender.as_str() },
                    "badge": "reminder",
                    "seconds": prefs.seconds,
                    "silent": !prefs.sound,
                    "sound": prefs.sound_file,
                });
                if banners_available() {
                    with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
                } else {
                    // No banner window here (GNOME Wayland, or
                    // OST_SYSTEM_NOTIFICATIONS=1): the desktop's notification,
                    // whose click opens Chat ▸ Reminders.
                    let qt = self.qt_thread();
                    crate::notify_bus::spawn_show(
                        crate::notify_bus::Toast::new(title, text).action("default", &tr("Open")),
                        Some(Box::new(move |action| {
                            if action == "default" {
                                let _ = qt.queue(|mut this| {
                                    with_core(|b| b.activate_requested());
                                    this.as_mut().reminders_requested();
                                });
                            }
                        })),
                    );
                }
            }
        }
        let seen: HashSet<String> = due.iter().map(|r| r.item.message_id.clone()).collect();
        self.as_mut().rust_mut().reminders_due_seen = seen;
        // The shown messages' markers follow the list (clearing only when
        // the whole stream was read: under one page of 100 records).
        let dues: HashMap<String, i64> = items
            .iter()
            .filter(|r| r.completed == 0)
            .map(|r| (r.item.message_id.clone(), r.due))
            .collect();
        for t in server_timelines().lock().unwrap().values_mut() {
            for m in t.iter_mut() {
                let d = dues.get(&m.id).copied().unwrap_or(0);
                if m.reminder_due != d && (d > 0 || whole) {
                    m.reminder_due = d;
                }
            }
        }
        // A save from a row that is still on its way wins over what was
        // read (the read may have started before it).
        let mut items = items;
        for r in items.iter_mut() {
            if let Some(&save) = self.rust().reminders_saving.get(&r.item.message_id) {
                r.saved = save;
            }
        }
        CHAT.with(|b| b.refresh_lies());
        let json = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_reminders_json(QString::from(json.as_str()));
    }

    /// Flip a Reminders row's saved mark (remindersJson) by its message.
    pub(super) fn mark_reminder_saved(
        mut self: Pin<&mut Self>,
        thread: &str,
        id: &str,
        save: bool,
    ) {
        let mut v: serde_json::Value =
            serde_json::from_str(&self.rust().reminders_json.to_string()).unwrap_or_default();
        let mut changed = false;
        for r in v.as_array_mut().into_iter().flatten() {
            if r["thread_id"].as_str() == Some(thread) && r["message_id"].as_str() == Some(id) {
                r["saved"] = serde_json::Value::Bool(save);
                changed = true;
            }
        }
        if changed {
            self.as_mut()
                .set_reminders_json(QString::from(v.to_string().as_str()));
        }
    }

    pub fn set_saved_at(
        mut self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
        save: bool,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        // A chat's message is its own reply chain.
        let chain = if chain == id { String::new() } else { chain };
        self.as_mut().mark_reminder_saved(&conv, &id, save);
        CHAT.with(|b| b.update_shown(&id, |m| m.saved = save));
        self.as_mut()
            .rust_mut()
            .reminders_saving
            .insert(id.clone(), save);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_saved(&client, &conv, &chain, &id, save).await
            }
            .await;
            let done = id.clone();
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().reminders_saving.remove(&done);
            });
            if let Err(e) = result {
                tracing::warn!("save failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().mark_reminder_saved(&conv, &id, !save);
                    CHAT.with(|b| b.update_shown(&id, |m| m.saved = !save));
                    let msg = if save {
                        tr("Your item couldn't be saved")
                    } else {
                        tr("Your item couldn't be unsaved")
                    };
                    core_status(QString::from(msg));
                });
            }
        });
    }

    pub fn set_reminder_at(
        mut self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
        due_ms: f64,
    ) {
        let (conv, id, chain, due) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
            due_ms as i64,
        );
        if due <= 0 {
            return;
        }
        self.as_mut()
            .rust_mut()
            .reminders_set_at
            .insert(id.clone(), teams_cli::clock::now_ms());
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = due));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, due).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().reminder_toast();
                    this.as_mut().load_reminders_soon();
                }
                Err(e) => {
                    tracing::warn!("reminder not set: {}", short_error(&e));
                    with_core(|b| {
                        b.toast_with(
                            &tr("A reminder could not be set."),
                            &tr("Try again later."),
                            "error",
                            "",
                        )
                    });
                    this.as_mut().load_reminders_soon();
                }
            });
        });
    }

    pub fn complete_reminder(
        self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_reminder(&client, &conv, &chain, &id, 0).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                match result {
                    Ok(()) => core_toast(&tr("Reminder marked as completed."), "success"),
                    Err(e) => {
                        tracing::warn!("reminder not completed: {}", short_error(&e));
                        core_toast(&tr("Reminder could not be marked as completed."), "error");
                    }
                }
                CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
                this.as_mut().load_reminders_soon();
            });
        });
    }

    pub fn remove_reminder_at(
        self: Pin<&mut Self>,
        thread_id: &QString,
        message_id: &QString,
        reply_chain: &QString,
    ) {
        let (conv, id, chain) = (
            thread_id.to_string(),
            message_id.to_string(),
            reply_chain.to_string(),
        );
        CHAT.with(|b| b.update_shown(&id, |m| m.reminder_due = 0));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_reminder(&client, &conv, &chain, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                match result {
                    Ok(()) => core_toast(&tr("Reminder removed."), "success"),
                    Err(e) => {
                        tracing::warn!("reminder not removed: {}", short_error(&e));
                        with_core(|b| {
                            b.toast_with(
                                &tr("A reminder could not be removed."),
                                &tr("Try again later."),
                                "error",
                                "",
                            )
                        });
                    }
                }
                this.as_mut().load_reminders_soon();
            });
        });
    }

    pub fn mark_activity_read(mut self: Pin<&mut Self>) {
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        if self.rust().activity_unread == 0 {
            return;
        }
        // Teams clears the badge when Activity opens; the items stay bold
        // until each is opened, so only the count goes.
        self.as_mut().set_activity_unread(0);
        let newest = items
            .iter_mut()
            .filter_map(|i| i["id"].as_str().map(str::to_string))
            .max_by_key(|id| id.parse::<u64>().unwrap_or(0));
        let Some(newest) = newest else { return };
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::mark_read(&client, &newest).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity mark read failed: {}", short_error(&e));
            }
        });
    }

    pub fn mark_activity_item_read(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let Some(item) = items
            .iter_mut()
            .find(|i| i["id"].as_str() == Some(id.as_str()))
        else {
            return;
        };
        if item["unread"] != json!(true) {
            return;
        }
        item["unread"] = json!(false);
        // A mention: its Mentions record is read too (Teams' read coherence).
        let mention = (item["kind"].as_str() == Some("mention")
            && !core_get(|b| *b.personal_account()))
        .then(|| {
            (
                item["thread_id"].as_str().unwrap_or_default().to_string(),
                item["message_id"].as_str().unwrap_or_default().to_string(),
            )
        })
        .filter(|(t, m)| !t.is_empty() && !m.is_empty());
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_activity_json(QString::from(text.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::mark_item_read(&client, &id).await?;
                match mention {
                    Some((thread, message)) => {
                        api::quick_views::mark_mention_read_for(&client, &thread, &message).await
                    }
                    None => Ok(false),
                }
            }
            .await;
            match result {
                // (Quick views ▸ Mentions reads its records again.)
                Ok(true) => {
                    let _ = qt.queue(|_| {
                        CHAT.with(|mut b| {
                            let v = b.rust().quick_views_version.wrapping_add(1);
                            b.as_mut().set_quick_views_version(v);
                        });
                    });
                }
                Ok(false) => {}
                Err(e) => tracing::warn!("activity item read failed: {}", short_error(&e)),
            }
        });
    }

    pub fn load_older_activity(mut self: Pin<&mut Self>) {
        let Some(token) = self.rust().activity_older.clone() else {
            return;
        };
        if self.rust().activity_paging {
            return;
        }
        self.as_mut().rust_mut().activity_paging = true;
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::feed_page(&client, ACTIVITY_LIMIT, Some(&token)).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().activity_paging = false;
                match result {
                    Ok((page, older)) => {
                        this.as_mut().rust_mut().activity_paged = true;
                        let mut items: Vec<serde_json::Value> =
                            serde_json::from_str(&this.rust().activity_json.to_string())
                                .unwrap_or_default();
                        let have: HashSet<String> = items
                            .iter()
                            .filter_map(|i| i["id"].as_str().map(str::to_string))
                            .collect();
                        items.extend(
                            page.iter()
                                .filter(|i| !have.contains(&i.id))
                                .filter_map(|i| serde_json::to_value(i).ok()),
                        );
                        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
                        this.as_mut()
                            .set_activity_json(QString::from(text.as_str()));
                        this.as_mut().set_activity_more(older.is_some());
                        this.as_mut().rust_mut().activity_older = older;
                    }
                    Err(e) => tracing::warn!("older activity failed: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn set_activity_item_unread(mut self: Pin<&mut Self>, id: &QString, unread: bool) {
        let id = id.to_string();
        if !unread {
            self.mark_activity_item_read(&QString::from(id.as_str()));
            return;
        }
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let Some(item) = items
            .iter_mut()
            .find(|i| i["id"].as_str() == Some(id.as_str()))
        else {
            return;
        };
        item["unread"] = json!(true);
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_activity_json(QString::from(text.as_str()));
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::set_item_read(&client, &id, false).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity item unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn remove_activity_item(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let json = self.rust().activity_json.to_string();
        let Ok(mut items) = serde_json::from_str::<Vec<serde_json::Value>>(&json) else {
            return;
        };
        let before = items.len();
        items.retain(|i| i["id"].as_str() != Some(id.as_str()));
        if items.len() == before {
            return;
        }
        let text = serde_json::to_string(&items).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_activity_json(QString::from(text.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::activity::remove_item(&client, &id).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("activity item remove failed: {}", short_error(&e));
                // (Shown again as it is.)
                let _ = qt.queue(|this| this.load_activity());
            }
        });
    }

    /// Hand the chat list, with unread flags, to QML.
    pub(super) fn publish_chats(mut self: Pin<&mut Self>) {
        let unread = &self.rust().unread;
        let list: Vec<_> = self
            .rust()
            .chats
            .iter()
            .map(|c| {
                let mut c = c.clone();
                let id = c["id"].as_str().unwrap_or_default().to_string();
                c["unread"] = json!(unread.contains(&id));
                if let Some(mri) = c["peerMri"].as_str()
                    && let Some(p) = self.rust().presence.get(mri)
                {
                    c["presence"] = json!(p);
                }
                if let Some(mri) = c["peerMri"].as_str()
                    && let Some(n) = self.rust().peer_notes.get(mri)
                {
                    c["peerNote"] = n.clone();
                }
                c
            })
            .collect();
        let text = serde_json::to_string(&list).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_chats_json(QString::from(text.as_str()));
        // (Kept for the next start: at most every 30 s.)
        static KEPT_AT: AtomicU64 = AtomicU64::new(0);
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default();
        if core_signed_in()
            && !list.is_empty()
            && now_s.saturating_sub(KEPT_AT.load(Ordering::Relaxed)) >= 30
            && let Some(me) = my_mri()
            && let Some(path) = kept_chat_list_path()
        {
            KEPT_AT.store(now_s, Ordering::Relaxed);
            // (Written only if this account is still signed in by then: a
            // sign-out removes the file, and nothing begun before it may
            // write it back.)
            let session = teams_cli::auth::session();
            runtime().spawn_blocking(move || {
                teams_cli::auth::save_in_session(session, || {
                    write_kept_chat_list(&path, &me, &text)
                })
            });
        }
        // Draft names come from the chat list.
        self.as_mut().publish_drafts();
        // Other devices' drafts, once the chats are known (Teams syncs its
        // drafts stream at startup).
        static DRAFTS_SYNCED: AtomicBool = AtomicBool::new(false);
        if !DRAFTS_SYNCED.swap(true, Ordering::Relaxed) {
            self.as_mut().sync_roamed_drafts();
        }
    }

    pub fn video_clip_load(self: Pin<&mut Self>, id: &QString, url: &QString, quality: &QString) {
        let (id, url, quality) = (id.to_string(), url.to_string(), quality.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let path = clip_cache_path(&id, &quality)?;
                let client = TeamsClient::new().await?;
                let mpd = api::video_clips::manifest(&client, &url).await.ok();
                if !path.exists() {
                    let bytes = api::video_clips::playable(
                        &client,
                        &url,
                        Some(quality.as_str()).filter(|q| !q.is_empty()),
                        mpd.as_deref(),
                    )
                    .await?;
                    if let Some(dir) = path.parent() {
                        std::fs::create_dir_all(dir)?;
                    }
                    write_private(&path, &bytes)?;
                }
                let qualities = mpd
                    .as_deref()
                    .map(api::video_clips::renditions)
                    .unwrap_or_default();
                anyhow::Ok(
                    json!({ "path": format!("file://{}", path.display()), "qualities": qualities }),
                )
            }
            .await;
            let mut v = result.unwrap_or_else(|e| json!({ "error": short_error(&e) }));
            v["id"] = json!(id);
            v["quality"] = json!(quality);
            let s = v.to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_ready(QString::from(id.as_str()), QString::from(s.as_str()))
            });
        });
    }

    pub fn personal_video_load(
        self: Pin<&mut Self>,
        id: &QString,
        share_url: &QString,
        name: &QString,
    ) {
        let (id, url, name) = (id.to_string(), share_url.to_string(), name.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let ext = std::path::Path::new(&name)
                    .extension()
                    .and_then(|e| e.to_str())
                    .filter(|e| e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
                    .map(|e| format!(".{e}"))
                    .unwrap_or_else(|| ".mp4".to_string());
                // (Cached by the file's version: a file replaced under the
                // same link plays its new content.)
                let client = TeamsClient::new().await?;
                let (version, download) = api::personal_files::shared_item(&client, &url).await?;
                let path = ost_cache_subdir("videos")?.join(api::personal_files::cache_name(
                    &format!("{url}#{version}"),
                    &ext,
                ));
                if !path.exists() {
                    api::personal_files::download_to(&download, &path).await?;
                }
                anyhow::Ok(json!({ "path": format!("file://{}", path.display()), "qualities": [] }))
            }
            .await;
            let mut v = result.unwrap_or_else(|e| json!({ "error": short_error(&e) }));
            v["id"] = json!(id);
            v["quality"] = json!("");
            let s = v.to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_ready(QString::from(id.as_str()), QString::from(s.as_str()))
            });
        });
    }

    pub fn video_clip_upload(
        self: Pin<&mut Self>,
        chat_id: &QString,
        path: &QString,
        thumb: &QString,
    ) {
        let (chat, path, thumb) = (chat_id.to_string(), path.to_string(), thumb.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let file = crate::link_gate::file_url_to_path;
                let original = tokio::fs::read(file(&path))
                    .await
                    .context("Reading the recording")?;
                let poster = tokio::fs::read(file(&thumb)).await.unwrap_or_default();
                let client = TeamsClient::new().await?;
                let id = api::video_clips::upload(&client, &chat, original, poster).await?;
                let base = client.ams_url().context("No media store address")?;
                anyhow::Ok(
                    json!({ "id": id, "url": format!("{base}/v1/objects/{id}/views/video") }),
                )
            }
            .await;
            let v = result
                .unwrap_or_else(|e| json!({ "error": short_error(&e) }))
                .to_string();
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .video_clip_uploaded(QString::from(path.as_str()), QString::from(v.as_str()))
            });
        });
    }

    pub fn send_with_clip(
        mut self: Pin<&mut Self>,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some((clip_html, id)) = clip_message_html(&clip) else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (text, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let html = clip_html + &text;
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        self.as_mut().rust_mut().next_ams_refs = vec![id];
        self.enqueue_with(chat_id, html, mentions);
    }

    pub fn video_clip_download(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        if !api::messages::is_ams_url(&url) {
            return;
        }
        if ask_where_to_save() {
            FILES.with(|f| f.ask_save(PendingSave::Clip(url), CLIP_DOWNLOAD_NAME));
            return;
        }
        let Some(dir) = download_dir() else { return };
        FILES.with(|f| f.run_clip_download(url, dir, None));
    }

    pub fn image_download(self: Pin<&mut Self>, local_path: &QString, name: &QString) {
        // Only OST's own picture cache (as the file system resolves the
        // path: no `..` or link out of it).
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .map(|b| b.join("ost"));
        // Messages' pictures, or the fetched ones (the Shared tab's media).
        let Some(path) = file_inside(
            &local_path.to_string(),
            cache.as_ref().map(|c| c.join("images")),
        )
        .or_else(|| {
            file_inside(
                &local_path.to_string(),
                cache.map(|c| c.join("card-images")),
            )
        }) else {
            return;
        };
        let Some(dir) = download_dir() else { return };
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("png")
            .to_string();
        let base = name.to_string();
        let base = if base.trim().is_empty() || base.contains(['/', '\\']) {
            "image".to_string()
        } else {
            base
        };
        let file_name = if base.contains('.') {
            base
        } else {
            format!("{base}.{ext}")
        };
        let result = std::fs::read(&path)
            .map_err(anyhow::Error::from)
            .and_then(|bytes| api::files::save_unique(&dir, &file_name, &bytes));
        let msg = match result {
            Ok(_) => file_downloaded(false),
            Err(e) => short_error(&e),
        };
        core_status(QString::from(msg.as_str()));
    }

    pub fn load_smart_replies(self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        if chat.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let set = match TeamsClient::new().await {
                Ok(client) => api::smart_replies::for_chat(&client, &chat)
                    .await
                    .unwrap_or_else(|e| {
                        tracing::debug!("suggested replies unavailable: {}", short_error(&e));
                        None
                    }),
                Err(_) => None,
            };
            let json = serde_json::to_string(&set).unwrap_or_else(|_| "null".into());
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .smart_replies_ready(QString::from(chat.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn card_invoke(
        mut self: Pin<&mut Self>,
        op: &QString,
        target_json: &QString,
        action_json: &QString,
        inputs_json: &QString,
        automatic: bool,
    ) {
        let op = op.to_string();
        let target: api::bot_invoke::Target =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let action: serde_json::Value =
            serde_json::from_str(&action_json.to_string()).unwrap_or_default();
        let inputs: serde_json::Value =
            serde_json::from_str(&inputs_json.to_string()).unwrap_or(json!({}));
        // A messageBack (a plain Action.Submit, msteams messageBack, or a
        // hero card's button): its displayText goes to the chat first, as
        // Teams' BotMessageBack (a Text message not fanned out to bots).
        // (Not for an app the organization's policy blocks: the invoke
        // below is refused too.)
        let blocked = !target.app_id.is_empty()
            && !teams_cli::policy::current().app_allowed(&target.app_id, false);
        let message_back = api::bot_invoke::message_back(&action, &inputs).filter(|_| !blocked);
        if let Some(text) = message_back.as_ref().and_then(|m| m.display_text.clone()) {
            let chat = target.thread_id.clone();
            let mut o = self.outgoing(
                &chat,
                chat.clone(),
                text,
                String::new(),
                None,
                String::new(),
            );
            o.url_preview = None;
            o.url_preview_on_send = false;
            o.app_card = None;
            o.bot_message_back = true;
            self.as_mut().submit_outgoing(o);
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut target = target;
            let result: anyhow::Result<serde_json::Value> = async {
                let client = TeamsClient::new().await?;
                // Teams names the bot's app when it knows it.
                if target.app_id.is_empty()
                    && let Some((app, _, _)) =
                        api::app_details::app_for_bot(&client, &target.bot_mri).await
                {
                    target.app_id = app;
                }
                let kind = action["type"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let (name, text, value) = if kind == "action.execute" {
                    (
                        Some("adaptiveCard/action"),
                        None,
                        api::bot_invoke::execute_value(&action, &inputs, automatic),
                    )
                } else if let Some(mb) = message_back {
                    (Some("messageback"), mb.text, mb.value)
                } else {
                    (
                        None,
                        None,
                        api::bot_invoke::submit_value(&action["data"], &inputs),
                    )
                };
                tracing::info!(
                    "card action {op}: {} text={}",
                    name.unwrap_or("invoke"),
                    text.is_some()
                );
                let reply = api::bot_invoke::invoke(
                    &client,
                    &target,
                    name,
                    text.as_deref(),
                    value,
                    automatic,
                )
                .await?;
                Ok(match api::bot_invoke::outcome(&reply) {
                    api::bot_invoke::Outcome::Sent => json!({ "kind": "sent" }),
                    api::bot_invoke::Outcome::Card(card) => json!({ "kind": "card", "card": card }),
                    api::bot_invoke::Outcome::Message(m) => {
                        json!({ "kind": "message", "message": m })
                    }
                    api::bot_invoke::Outcome::Error(e) => json!({ "kind": "error", "message": e }),
                })
            }
            .await;
            let (value, error) = match result {
                Ok(v) => (v.to_string(), String::new()),
                Err(e) => {
                    tracing::warn!("card invoke {op}: {}", short_error(&e));
                    (String::new(), short_error(&e))
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().card_invoke_done(
                    QString::from(op.as_str()),
                    QString::from(value.as_str()),
                    QString::from(error.as_str()),
                )
            });
        });
    }

    pub fn suggested_invoke(
        self: Pin<&mut Self>,
        message_id: &QString,
        target_json: &QString,
        name: &QString,
        value: &QString,
    ) {
        let id = message_id.to_string();
        let mut target: api::bot_invoke::Target =
            serde_json::from_str(&target_json.to_string()).unwrap_or_default();
        let name = name.to_string();
        // Teams' transport: the value's JSON when it is an object, else {}.
        let value = serde_json::from_str::<serde_json::Value>(&value.to_string())
            .ok()
            .filter(|v| v.is_object())
            .unwrap_or_else(|| json!({}));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if target.app_id.is_empty()
                    && let Some((app, _, _)) =
                        api::app_details::app_for_bot(&client, &target.bot_mri).await
                {
                    target.app_id = app;
                }
                tracing::info!("suggested action invoke: {name}");
                api::bot_invoke::invoke(&client, &target, Some(&name), None, value, false).await
            }
            .await;
            let error = match result {
                Ok(_) => String::new(),
                Err(e) => {
                    tracing::warn!("suggested action invoke: {}", short_error(&e));
                    short_error(&e)
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().suggested_invoke_done(
                    QString::from(id.as_str()),
                    QString::from(error.as_str()),
                )
            });
        });
    }

    pub fn chat_notes_load(mut self: Pin<&mut Self>, chat: &QString, create: bool, recreate: bool) {
        let chat = chat.to_string();
        let mut busy: serde_json::Value =
            serde_json::from_str(&self.rust().chat_notes_json.to_string()).unwrap_or(json!({}));
        if busy.get("chat").and_then(|c| c.as_str()) != Some(chat.as_str()) {
            busy = json!({ "chat": chat, "state": "preparing" });
        }
        busy["busy"] = json!(true);
        self.as_mut()
            .set_chat_notes_json(QString::from(busy.to_string().as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if create || recreate {
                    api::chat_notes::open(&client, &chat, recreate).await
                } else {
                    api::chat_notes::read(&client, &chat).await
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let mut state = match result {
                    Ok(s) => serde_json::to_value(&s).unwrap_or(json!({ "state": "error" })),
                    Err(e) => {
                        tracing::warn!("chat notes {chat}: {}", short_error(&e));
                        json!({ "state": "error", "error": short_error(&e) })
                    }
                };
                state["chat"] = json!(chat);
                state["busy"] = json!(false);
                this.as_mut()
                    .set_chat_notes_json(QString::from(state.to_string().as_str()));
            });
        });
    }

    pub fn load_presences(mut self: Pin<&mut Self>, mris_json: &QString) {
        let mris: Vec<String> = serde_json::from_str(&mris_json.to_string()).unwrap_or_default();
        if mris.is_empty() {
            return;
        }
        // (Asked about just now: the minute poll keeps them current.)
        self.as_mut()
            .rust_mut()
            .presence_watch
            .touch(mris.iter().map(String::as_str), WATCHED_PRESENCES);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            match teams_cli::api::presence::get_presences(
                &teams_cli::auth::token_hosts::http_client(),
                &mris,
            )
            .await
            {
                Ok(found) => {
                    let _ = qt.queue(move |mut this| {
                        let mut map: serde_json::Map<String, serde_json::Value> =
                            serde_json::from_str(&this.rust().people_presence_json.to_string())
                                .unwrap_or_default();
                        for p in found {
                            map.insert(p.mri.clone(), json!(p.availability));
                        }
                        let text = serde_json::Value::Object(map).to_string();
                        this.as_mut()
                            .set_people_presence_json(QString::from(text.as_str()));
                    });
                }
                Err(e) => tracing::warn!("presence: {}", short_error(&e)),
            }
        });
    }

    /// Presence answers, from the minute poll or pushed (Teams'
    /// presenceUpdateEvent): badges, notes, your own status, and Teams'
    /// banner when someone you follow becomes available or goes offline.
    pub(super) fn apply_presences(
        mut self: Pin<&mut Self>,
        list: Vec<teams_cli::api::presence::UserPresence>,
        pushed: bool,
    ) {
        let applied = std::time::Instant::now();
        let answers = list.len();
        let mut changed = false;
        let me = my_mri().unwrap_or_default();
        let people = self.rust().people_presence_json.to_string();
        if let Some(text) = refreshed_presences(
            &people,
            list.iter()
                .map(|p| (p.mri.as_str(), p.availability.as_str())),
        ) {
            self.as_mut()
                .set_people_presence_json(QString::from(text.as_str()));
        }
        for p in list {
            if p.mri.eq_ignore_ascii_case(&me) {
                // Your own status, its end, your status message and your
                // work location are the core's.
                with_core(|mut b| {
                    let mine = my_presence_json(&p);
                    if b.rust().my_presence_json.to_string() != mine {
                        tracing::info!(
                            availability = %p.availability,
                            activity = %p.activity,
                            pushed,
                            "your presence"
                        );
                        b.as_mut()
                            .set_my_presence_json(QString::from(mine.as_str()));
                    }
                    let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "expiry": p.note_expiry }).to_string();
                    if b.rust().my_note_json.to_string() != note {
                        b.as_mut().set_my_note_json(QString::from(note.as_str()));
                    }
                    if b.rust().my_status_ends.to_string() != p.forced_until {
                        b.as_mut()
                            .set_my_status_ends(QString::from(p.forced_until.as_str()));
                    }
                    if b.rust().my_work_location.to_string() != p.work_location {
                        b.as_mut()
                            .set_my_work_location(QString::from(p.work_location.as_str()));
                    }
                    let detail = json!({ "building": p.work_location_building, "buildingId": p.work_location_building_id, "source": p.work_location_source }).to_string();
                    if b.rust().my_work_location_detail.to_string() != detail {
                        tracing::info!("work location {} {}", p.work_location, detail);
                        b.as_mut()
                            .set_my_work_location_detail(QString::from(detail.as_str()));
                    }
                });
            } else if self
                .rust()
                .followed_people
                .contains(&p.mri.to_ascii_lowercase())
            {
                let before = self.rust().presence.get(&p.mri).cloned();
                if follow_presence_alert(before.as_deref(), &p.availability, p.out_of_office) {
                    self.as_mut()
                        .notify_follow_presence(&p.mri, &p.availability);
                }
            }
            let note = json!({ "text": p.note_text, "html": p.note_html, "pinned": p.note_pinned, "ooo": p.out_of_office });
            if self.rust().peer_notes.get(&p.mri) != Some(&note) {
                self.as_mut()
                    .rust_mut()
                    .peer_notes
                    .insert(p.mri.clone(), note);
                changed = true;
            }
            if self.rust().presence.get(&p.mri) != Some(&p.availability) {
                self.as_mut()
                    .rust_mut()
                    .presence
                    .insert(p.mri, p.availability);
                changed = true;
            }
        }
        // (The chat list again only when someone's badge or note changed.)
        if changed {
            self.as_mut().publish_chats();
        }
        tracing::info!(
            answers,
            changed,
            pushed,
            ms = applied.elapsed().as_millis() as u64,
            "presence applied"
        );
    }

    /// Teams' follow-presence toast (pre-warm job
    /// follow-presence-event-subscription-job): their name, "Now available"
    /// or "Now offline", their picture; it opens your 1:1 chat. By the
    /// same banner and presence rules as messages (not urgent).
    fn notify_follow_presence(self: Pin<&mut Self>, mri: &str, availability: &str) {
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        // The message banners' rules (not urgent): Mute all, calls and
        // meetings, your presence, and the sound while busy.
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        if prefs.mute_all
            || (in_call && (calling::call_notifications_muted() || !prefs.during_calls))
        {
            return;
        }
        let mine = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        if toast_decision(&mine, presenting, false) != Toast::Show {
            return;
        }
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&mine),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy);
        let low = mri.to_ascii_lowercase();
        let chat = self.rust().chats.iter().find(|c| {
            c["peerMri"]
                .as_str()
                .is_some_and(|m| m.eq_ignore_ascii_case(&low))
                && c["id"]
                    .as_str()
                    .is_some_and(|id| id.ends_with("@unq.gbl.spaces"))
        });
        // (Teams shows it only with your 1:1 chat to open.)
        let Some(chat) = chat else {
            return;
        };
        let chat_id = chat["id"].as_str().unwrap_or_default().to_string();
        let name = chat["name"].as_str().unwrap_or_default().to_string();
        let text = if availability.eq_ignore_ascii_case("Offline") {
            tr("Now offline")
        } else {
            tr("Now available")
        };
        tracing::info!(
            available = !availability.eq_ignore_ascii_case("Offline"),
            "follow presence banner"
        );
        if banners_available() {
            let banner = json!({
                "id": format!("follow:{low}:{}", availability.to_ascii_lowercase()),
                "kind": "standard",
                "title": name, "subtitle": "", "text": text,
                "chatId": chat_id, "chatName": name,
                "senderMri": mri, "senderName": name,
                "quickReply": false,
                "seconds": prefs.seconds,
                "silent": silent,
                "sound": prefs.sound_file,
            });
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            return;
        }
        let mut toast = crate::notify_bus::Toast::new(name.clone(), text);
        toast.category = Some("presence.online");
        toast.suppress_sound = Some(silent);
        let qt = self.qt_thread();
        crate::notify_bus::spawn_show(
            toast.action("default", &tr("Open")),
            Some(Box::new(move |action| {
                if action == "default" {
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        with_core(|b| b.activate_requested());
                    });
                }
            })),
        );
    }

    /// Read Settings ▸ Privacy ▸ Manage priority access and the people
    /// tagged Notify when available, and follow the tagged people's
    /// presence by push (with yours), as Teams' presence sync does at
    /// start.
    pub(super) fn load_presence_lists(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            let (priority, tagged) = tokio::join!(
                api::contacts::people_list(&client, api::contacts::PeopleList::Priority),
                api::contacts::tagged(&client)
            );
            let priority = priority
                .map_err(|e| tracing::warn!("priority access list: {}", short_error(&e)))
                .ok();
            let tagged: Option<Vec<String>> = tagged
                .map_err(|e| tracing::warn!("notify when available list: {}", short_error(&e)))
                .ok()
                .map(|t| {
                    t.into_iter()
                        .map(|(mri, _, _)| mri.to_ascii_lowercase())
                        .collect()
                });
            if let Some(t) = &tagged {
                teams_cli::api::presence::follow(
                    &teams_cli::auth::token_hosts::http_client(),
                    t.clone(),
                )
                .await;
            }
            let _ = qt.queue(move |mut this| {
                if let Some(p) = priority {
                    this.as_mut().rust_mut().priority_people = p.into_iter().collect();
                }
                if let Some(t) = tagged {
                    this.as_mut().rust_mut().followed_people = t.into_iter().collect();
                }
            });
        });
    }

    /// Poll the presence of 1:1 chat partners every minute (Teams shows a
    /// badge on each avatar).
    pub(super) fn start_presence(mut self: Pin<&mut Self>) {
        static STARTED: AtomicBool = AtomicBool::new(false);
        if STARTED.swap(true, Ordering::SeqCst) {
            return;
        }
        self.as_mut().load_presence_lists();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let http = teams_cli::auth::token_hosts::http_client();
            let mut polls: u64 = 0;
            loop {
                let (tx, rx) = tokio::sync::oneshot::channel::<Vec<String>>();
                let _ = qt.queue(move |this| {
                    // The 1:1 chats' people, you (your status message), and
                    // the people views asked about lately (load_presences:
                    // channel posts' authors and the like), so their badges
                    // keep up; each once.
                    let peers = this
                        .rust()
                        .chats
                        .iter()
                        .filter_map(|c| c["peerMri"].as_str().map(str::to_string))
                        .collect::<Vec<_>>();
                    let mris = crate::presence_watch::poll_list(
                        peers
                            .into_iter()
                            .chain(my_mri())
                            .chain(this.rust().presence_watch.recent(WATCHED_PRESENCES)),
                    );
                    let _ = tx.send(mris);
                });
                let mris = rx.await.unwrap_or_default();
                match teams_cli::api::presence::get_presences(&http, &mris).await {
                    Ok(list) => {
                        let _ =
                            qt.queue(move |mut this| this.as_mut().apply_presences(list, false));
                    }
                    Err(e) => tracing::warn!("presence lookup failed: {}", short_error(&e)),
                }
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                // Priority access and Notify when available change on other
                // devices too: read them again every quarter hour.
                polls += 1;
                if polls.is_multiple_of(15) {
                    let _ = qt.queue(|this| this.load_presence_lists());
                }
            }
        });
    }

    /// Teams' chat bubble: someone else's message in the chat of the call
    /// we're in, unless bubbles are off for this call.
    pub(super) fn maybe_chat_bubble(self: Pin<&mut Self>, m: &teams_cli::event_hub::PushedMessage) {
        let in_call = calling::call_state().to_string() == "connected";
        let thread = calling::call_thread_id().to_string();
        if !in_call
            || thread.is_empty()
            || m.conversation_id != thread
            || calling::call_chat_bubbles_suppressed()
        {
            return;
        }
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri))
            || (!m.sender_name.is_empty() && m.sender_name == core_user_name());
        if mine || m.text.trim().is_empty() {
            return;
        }
        // Teams previews the first 200 characters.
        let text: String = m.text.chars().take(200).collect();
        self.chat_bubble(
            QString::from(m.sender_mri.as_str()),
            QString::from(m.sender_name.as_str()),
            QString::from(text.as_str()),
        );
    }

    /// Show a desktop notification for someone else's message, unless its
    /// chat is open in the focused window.
    pub(super) fn maybe_notify(
        self: Pin<&mut Self>,
        m: teams_cli::event_hub::PushedMessage,
        qt: cxx_qt::CxxQtThread<qobject::ChatBackend>,
    ) {
        let own = core_user_name();
        let mine = (!m.sender_name.is_empty() && m.sender_name == own)
            || my_mri()
                .as_deref()
                .is_some_and(|me| me.eq_ignore_ascii_case(&m.sender_mri));
        let open =
            core_window_active() && m.conversation_id == self.rust().current_chat_id.to_string();
        // Settings ▸ Notifications and activity, as Teams applies it.
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        // Muted for this call (More ▸ Settings ▸ Mute notifications), or
        // notifications off during calls and meetings.
        let in_call = ["connected", "connecting", "calling"]
            .contains(&calling::call_state().to_string().as_str());
        let mentioned = my_mri()
            .as_deref()
            .is_some_and(|me| m.mentions.iter().any(|x| x.eq_ignore_ascii_case(me)));
        // Priority access (Settings ▸ Privacy): a 1:1 message or an
        // @mention from one of them is urgent to the toast rule, so it
        // breaks through Do not disturb (redacted while presenting), and
        // through Mute all with "Always allow urgent and priority contact
        // notifications".
        let priority = from_priority_contact(
            m.conversation_id.ends_with("@unq.gbl.spaces"),
            mentioned,
            &m.sender_mri,
            &self.rust().priority_people,
        );
        let banners_on = (!prefs.mute_all
            || ((m.urgent || priority) && prefs.allow_urgent_when_muted))
            && !(in_call && (calling::call_notifications_muted() || !prefs.during_calls));
        let channel = m.conversation_id.ends_with("@thread.tacv2");
        let muted = chat_muted(&self.rust().chats, &m.conversation_id);
        // A personal @mention banners unless that's off; a chat message
        // banners when chat banners are on; channel posts and muted chats
        // only for mentions.
        let mention_banner = mentioned && prefs.personal_mention_banners;
        if !should_notify(
            mine,
            open,
            m.text.is_empty(),
            banners_on,
            !prefs.chat_banners,
            channel || muted,
            mention_banner,
        ) {
            return;
        }
        // Your presence decides, as in Teams.
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        let decision = toast_decision(&availability, presenting, m.urgent || priority);
        if decision == Toast::Drop || desktop_dnd_holds(m.urgent || priority) {
            return;
        }
        let chat_name = if channel {
            self.channel_label(&m.conversation_id)
        } else {
            self.rust()
                .chats
                .iter()
                .find(|c| c["id"].as_str() == Some(m.conversation_id.as_str()))
                .and_then(|c| c["name"].as_str().map(str::to_string))
                .unwrap_or_default()
        };
        // Teams' wording (react-web-client 1920 `ir`): a 1:1 chat's
        // banner is the sender (or "<sender> sent an urgent message") and
        // the message; a group chat's is its name and "<sender>: <text>";
        // an @mention is "<sender> @mentioned you" (in a thread, for a
        // channel reply) over where it was said. Previews off: "Message
        // preview hidden".
        let one_on_one = m.conversation_id.ends_with("@unq.gbl.spaces");
        let sender = if m.sender_name.is_empty() {
            tr("Unknown User")
        } else {
            m.sender_name.clone()
        };
        let preview: String = if prefs.previews {
            m.text.chars().take(NOTIFICATION_BODY_CHARS).collect()
        } else {
            tr("Message preview hidden")
        };
        let mention = mentioned && prefs.personal_mention_banners;
        let (title, subtitle, text) = if mention {
            let title = if m.root_id.is_some() {
                tr("%1 @mentioned you in a thread").replace("%1", &sender)
            } else {
                tr("%1 @mentioned you").replace("%1", &sender)
            };
            let place = if chat_name.is_empty() {
                tr("Chat with %1").replace("%1", &sender)
            } else {
                chat_name.clone()
            };
            (title, place, preview.clone())
        } else if one_on_one {
            let title = if m.urgent {
                tr("%1 sent an urgent message").replace("%1", &sender)
            } else {
                sender.clone()
            };
            (title, String::new(), preview.clone())
        } else {
            let title = if chat_name.is_empty() {
                tr("Unknown")
            } else {
                chat_name.clone()
            };
            (
                title,
                String::new(),
                tr("%1: %2").replace("%1", &sender).replace("%2", &preview),
            )
        };
        let (title, subtitle, text) = if decision == Toast::Redacted {
            (
                tr("You have a new notification"),
                String::new(),
                String::new(),
            )
        } else {
            (title, subtitle, text)
        };
        let chat_id = m.conversation_id.clone();
        let busy = matches!(
            teams_cli::api::presence::Kind::of(&availability),
            teams_cli::api::presence::Kind::Busy | teams_cli::api::presence::Kind::Dnd
        ) || in_call;
        // Urgent and priority toasts follow "urgent and priority" sounds.
        let urgent_sound = (m.urgent || priority) && prefs.urgent_sounds;
        let silent = !prefs.sound || (busy && !prefs.sound_when_busy && !urgent_sound);
        let timeout = prefs.seconds * 1000;
        if prefs.flash {
            with_core(|b| b.flash_requested());
        }
        if banners_available() {
            // Teams offers a quick reply on chat messages it previews
            // (not on @mentions, nor in channels).
            let quick_reply = !mention && !channel && prefs.previews && decision != Toast::Redacted;
            let banner = serde_json::json!({
                "id": format!("msg:{}:{}", m.conversation_id, m.message_id),
                "kind": "standard",
                "title": title, "subtitle": subtitle, "text": text,
                "chatId": chat_id, "chatName": chat_name,
                "messageId": m.message_id,
                "senderMri": m.sender_mri, "senderName": m.sender_name,
                "urgent": m.urgent,
                "quickReply": quick_reply,
                "seconds": prefs.seconds,
                "silent": silent,
                "sound": if urgent_sound { &prefs.urgent_sound_file } else { &prefs.sound_file },
            });
            // A group chat's banner names the sender as Teams does: "OST:
            // hello" (their short name, which needs their profile once).
            let group = !mention && !one_on_one && decision != Toast::Redacted;
            if group && !m.sender_mri.is_empty() {
                let (mri, display, preview) =
                    (m.sender_mri.clone(), sender.clone(), preview.clone());
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    let short = sender_short_name(&mri, &display).await;
                    let mut banner = banner;
                    banner["text"] = serde_json::Value::String(
                        tr("%1: %2").replace("%1", &short).replace("%2", &preview),
                    );
                    let _ = qt.queue(move |_| {
                        with_core(|b| {
                            b.banner_requested(QString::from(banner.to_string().as_str()))
                        });
                    });
                });
                return;
            }
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            return;
        }
        let body = if subtitle.is_empty() {
            text
        } else {
            format!("{subtitle}\n{text}")
        };
        let mut toast = crate::notify_bus::Toast::new(title, body).action("default", &tr("Open"));
        toast.category = Some("im.received");
        toast.suppress_sound = Some(silent);
        toast.timeout_ms = i32::try_from(timeout).unwrap_or(-1);
        crate::notify_bus::spawn_show(
            toast,
            Some(Box::new(move |action| {
                if action == "default" {
                    let _ = qt.queue(move |mut this| {
                        // Settings ▸ General ▸ Opening content in OST
                        // windows: the chat in a window of its own, or in
                        // the main window.
                        if load_settings()
                            .get("openContentIn")
                            .and_then(|v| v.as_str())
                            == Some("popout")
                        {
                            with_core(|b| {
                                b.open_chat_window_requested(
                                    QString::from(chat_id.as_str()),
                                    QString::from(chat_name.as_str()),
                                )
                            });
                            return;
                        }
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(chat_name.as_str()),
                        );
                        with_core(|b| b.activate_requested());
                    });
                }
            })),
        );
    }

    /// Teams' toast for Meet now started in a chat (527114 `uMe`): the chat's
    /// name (or "(No title)"), "{name} started a meeting", Join and Message.
    /// As Teams does, once per call, not for muted chats nor when we're
    /// already in that chat's call, and by the same banner and presence
    /// rules as messages. The
    /// chat list reloads too: its liveness entry has changed.
    pub(super) fn notify_meeting_start(
        mut self: Pin<&mut Self>,
        start: teams_cli::calling::incoming::MeetingStart,
        qt: cxx_qt::CxxQtThread<qobject::ChatBackend>,
    ) {
        static SHOWN: OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
            OnceLock::new();
        // A scheduled meeting's notification names only who started it (its
        // MRI): Teams' "{{meetingCaller}} started the meeting" needs the name.
        let mut start = start;
        if start.initiator_name.is_empty() && !start.initiator.is_empty() {
            let known: serde_json::Map<String, serde_json::Value> =
                serde_json::from_str(&core_people_names_json()).unwrap_or_default();
            if let Some(n) = known
                .get(&start.initiator)
                .and_then(|n| n.as_str())
                .filter(|n| !n.is_empty())
            {
                start.initiator_name = n.to_string();
            } else {
                let qt2 = qt.clone();
                runtime().spawn(async move {
                    let name = async {
                        let client = TeamsClient::new().await?;
                        api::directory::short_profiles(
                            &client,
                            std::slice::from_ref(&start.initiator),
                        )
                        .await
                    }
                    .await
                    .ok()
                    .and_then(|found| found.into_iter().next().map(|(_, n)| n))
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| tr("Someone"));
                    start.initiator_name = name;
                    let qt3 = qt2.clone();
                    let _ =
                        qt2.queue(move |mut this| this.as_mut().notify_meeting_start(start, qt3));
                });
                return;
            }
        }
        // Teams looks the scheduled meeting up in your calendar (its
        // calendar-service check). One that isn't in the range loaded here
        // (an invitation that came after it loaded, or another week shown)
        // is looked up around now first; a failed lookup counts as found,
        // as in Teams.
        static LOOKED_UP: OnceLock<std::sync::Mutex<HashMap<String, Option<serde_json::Value>>>> =
            OnceLock::new();
        let thread_enc = start
            .thread_id
            .replace(':', "%3a")
            .replace('@', "%40")
            .to_lowercase();
        let in_calendar = |e: &serde_json::Value| {
            e["join_url"]
                .as_str()
                .is_some_and(|u| u.to_lowercase().contains(&thread_enc))
        };
        let mut looked_up: Option<Option<serde_json::Value>> = None;
        if start.scheduled {
            let calendar: Vec<serde_json::Value> =
                serde_json::from_str(&calendar::events_json()).unwrap_or_default();
            if !calendar.iter().any(in_calendar) {
                let known = LOOKED_UP
                    .get_or_init(Default::default)
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&start.call_id));
                match known {
                    Some(found) => looked_up = Some(found),
                    None => {
                        let qt2 = qt.clone();
                        let thread_enc = thread_enc.clone();
                        runtime().spawn(async move {
                            let now = jiff::Timestamp::now();
                            let fmt = teams_cli::clock::iso_secs;
                            let found = async {
                                let client = TeamsClient::new().await?;
                                api::calendar::calendar_view(&client, &fmt(now - teams_cli::clock::days(1)), &fmt(now + teams_cli::clock::days(1))).await
                            }
                            .await;
                            let entry = match found {
                                Ok(events) => events
                                    .iter()
                                    .map(|e| serde_json::to_value(e).unwrap_or_default())
                                    .find(|e| e["join_url"].as_str().is_some_and(|u| u.to_lowercase().contains(&thread_enc)))
                                    .unwrap_or(serde_json::Value::Null),
                                Err(e) => {
                                    tracing::warn!("meeting start: calendar lookup failed, assuming it's there: {}", short_error(&e));
                                    serde_json::json!({})
                                }
                            };
                            let found = entry.get("id").is_some();
                            tracing::info!(found = !entry.is_null(), "meeting start: looked the meeting up in the calendar");
                            if let Ok(mut m) = LOOKED_UP.get_or_init(Default::default).lock() {
                                m.insert(start.call_id.clone(), Some(entry));
                            }
                            let qt3 = qt2.clone();
                            let _ = qt2.queue(move |mut this| {
                                // The calendar shown hasn't got it yet: reload it.
                                if found {
                                    calendar::refresh();
                                }
                                this.as_mut().notify_meeting_start(start, qt3)
                            });
                        });
                        return;
                    }
                }
            }
        }
        self.as_mut().reload_chats();
        let first = SHOWN
            .get_or_init(Default::default)
            .lock()
            .map(|mut s| s.insert(start.call_id.clone()))
            .unwrap_or(false);
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&start.initiator));
        let in_it = !calling::call_state().is_empty()
            && calling::call_thread_id().to_string() == start.thread_id;
        // Settings ▸ Notifications ▸ Meet now start notifications (off by
        // default, as in Teams); a scheduled meeting: Meeting start
        // notifications (on by default). Mute all spares them (Teams' "Mute
        // all notifications except calls and meetings").
        let prefs = notify_prefs(&settings::settings_json(), &load_settings());
        let banners_on = if start.scheduled {
            prefs.meeting_start
        } else {
            prefs.meet_now
        };
        if start.scheduled {
            // Teams' live-meeting checks: the meeting is in your calendar
            // (by its thread), from 15 minutes before its start to 5 after
            // its end, and you didn't decline it.
            let calendar: Vec<serde_json::Value> =
                serde_json::from_str(&calendar::events_json()).unwrap_or_default();
            let now = jiff::Timestamp::now();
            let fetched = looked_up.clone().flatten();
            // Not found by the lookup (null): not in your calendar.
            let lookup_missed = fetched.as_ref().is_some_and(|v| v.is_null());
            let event = calendar
                .iter()
                .find(|e| in_calendar(e))
                .or(fetched.as_ref().filter(|v| v.is_object()));
            let at = |e: &serde_json::Value, k: &str| {
                e[k].as_str().and_then(teams_cli::clock::parse_instant)
            };
            let ok = match event {
                Some(e) => {
                    let declined = e["response"].as_str() == Some("declined");
                    let window = at(e, "start_utc")
                        .zip(at(e, "end_utc"))
                        .is_none_or(|(s, en)| {
                            now >= s - jiff::SignedDuration::from_mins(15)
                                && now <= en + jiff::SignedDuration::from_mins(5)
                        });
                    !declined && window
                }
                None => !lookup_missed,
            };
            let declined = start.rsvp.to_ascii_lowercase().contains("decline");
            tracing::info!(thread = %start.thread_id, ok, declined, rsvp = %start.rsvp, "scheduled meeting started");
            if !ok || declined {
                return;
            }
            // The live meeting join bar (Show meeting join bar).
            if prefs.join_bar && !in_it && !mine {
                let mut live: Vec<serde_json::Value> =
                    serde_json::from_str(&calendar::live_meetings_json()).unwrap_or_default();
                live.retain(|m| m["threadId"].as_str() != Some(start.thread_id.as_str()));
                live.push(serde_json::json!({
                    "threadId": start.thread_id, "callId": start.call_id,
                    "subject": if start.subject.is_empty() { event.and_then(|e| e["subject"].as_str()).map(str::to_string).unwrap_or_else(|| tr("(No title)")) } else { start.subject.clone() },
                    "joinUrl": if start.join_url.is_empty() { event.and_then(|e| e["join_url"].as_str()).unwrap_or_default() } else { &start.join_url },
                    "start": event.and_then(|e| e["start_utc"].as_str()).unwrap_or_default(),
                    "end": event.and_then(|e| e["end_utc"].as_str()).unwrap_or_default(),
                    // For Teams' "Live meetings" dialog: the card's location,
                    // "{organizer} invited you", your answer (its bar), how
                    // long the call has run and who started it.
                    "location": event.and_then(|e| e["location"].as_str()).unwrap_or_default(),
                    "organizer": event.and_then(|e| e["organizer"].as_str()).unwrap_or_default(),
                    "isOrganizer": event.and_then(|e| e["is_organizer"].as_bool()).unwrap_or(false),
                    "response": event.and_then(|e| e["response"].as_str()).unwrap_or_default(),
                    "showAs": event.and_then(|e| e["show_as"].as_str()).unwrap_or_default(),
                    "startedAt": teams_cli::clock::rfc3339(now),
                    "initiator": start.initiator, "initiatorName": start.initiator_name,
                }));
                let live = serde_json::Value::Array(live).to_string();
                CALENDAR.with(|c| c.set_live_meetings_json(QString::from(live.as_str())));
            }
        }
        let muted = chat_muted(&self.rust().chats, &start.thread_id);
        if !first || mine || in_it || !banners_on || muted {
            return;
        }
        let availability = my_mri()
            .as_deref()
            .and_then(|me| self.rust().presence.get(me).cloned())
            .unwrap_or_default();
        let presenting = teams_cli::api::presence::changes().borrow().call
            == teams_cli::api::presence::CallState::Presenting;
        // Your presence and the desktop's Do not disturb decide, as for
        // any toast that isn't urgent: Teams shows no meeting-started toast
        // under Do not disturb, only its in-app "Meeting Started" bar.
        let decision = toast_decision(&availability, presenting, false);
        if decision == Toast::Drop || desktop_dnd_holds(false) {
            return;
        }
        let chat_name = self
            .rust()
            .chats
            .iter()
            .find(|c| c["id"].as_str() == Some(start.thread_id.as_str()))
            .and_then(|c| c["name"].as_str().map(str::to_string))
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| tr("(No title)"));
        let who = if start.initiator_name.is_empty() {
            tr("Someone")
        } else {
            start.initiator_name.clone()
        };
        // A scheduled meeting is named by its subject; Teams' string is
        // "{{meetingCaller}} started the meeting", its actions Join and Chat.
        let chat_name = if start.scheduled && !start.subject.is_empty() {
            start.subject.clone()
        } else {
            chat_name
        };
        let (title, body) = if decision == Toast::Redacted {
            (tr("You have a new notification"), String::new())
        } else if start.scheduled {
            (
                chat_name.clone(),
                tr("%1 started the meeting").replace("%1", &who),
            )
        } else {
            (
                chat_name.clone(),
                tr("%1 started a meeting").replace("%1", &who),
            )
        };
        let second = if start.scheduled {
            ("chat", tr("Chat"))
        } else {
            ("message", tr("Message"))
        };
        let chat_id = start.thread_id.clone();
        let (scheduled, join_url) = (start.scheduled, start.join_url.clone());
        if banners_available() {
            // Teams' meeting-started banner (notifications-app `st`): on
            // screen 20 seconds, with Join and Message (Chat for a
            // scheduled meeting).
            let banner = serde_json::json!({
                "id": format!("msn:{}", start.call_id),
                "kind": "msn",
                "title": title, "text": body,
                "chatId": chat_id, "chatName": chat_name,
                "joinUrl": start.join_url,
                "senderMri": start.initiator, "senderName": who,
                "seconds": 20,
                // Teams' meeting-started sound (its MeetingStarted toast sound).
                "silent": !prefs.sound || !prefs.call_sounds,
                "sound": "teams_meet_up_reminder",
                "actions": [{ "id": "join", "label": tr("Join") }, { "id": second.0, "label": second.1 }],
            });
            with_core(|b| b.banner_requested(QString::from(banner.to_string().as_str())));
            return;
        }
        // Remembered for the keyboard (meeting_toast_action).
        *last_meeting_toast()
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(MeetingToast {
            at: std::time::Instant::now(),
            chat_id: chat_id.clone(),
            chat_name: chat_name.clone(),
            join_url: join_url.clone(),
            scheduled,
        });
        let mut toast = crate::notify_bus::Toast::new(title, body)
            .action("join", &tr("Join"))
            .action(second.0, &second.1)
            .action("default", &tr("Open"));
        toast.category = Some("call");
        crate::notify_bus::spawn_show(
            toast,
            Some(Box::new(move |action| {
                let join = action == "join";
                if join || action == "message" || action == "chat" || action == "default" {
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().select_chat(
                            &QString::from(chat_id.as_str()),
                            &QString::from(chat_name.as_str()),
                        );
                        with_core(|b| b.activate_requested());
                        if join {
                            if scheduled && !join_url.is_empty() {
                                CALL.with(|call| {
                                    call.prejoin_requested(
                                        QString::from(join_url.as_str()),
                                        QString::from(chat_name.as_str()),
                                    )
                                });
                            } else {
                                CALL.with(|call| call.join_group_call());
                            }
                        }
                    });
                }
            })),
        );
    }

    pub fn meeting_toast_action(mut self: Pin<&mut Self>, kind: &QString) -> bool {
        let Some(t) = last_meeting_toast()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take()
            .filter(|t| t.at.elapsed() < std::time::Duration::from_secs(20))
        else {
            return false;
        };
        self.as_mut().select_chat(
            &QString::from(t.chat_id.as_str()),
            &QString::from(t.chat_name.as_str()),
        );
        with_core(|b| b.activate_requested());
        if kind.to_string() == "join" {
            if t.scheduled && !t.join_url.is_empty() {
                CALL.with(|call| {
                    call.prejoin_requested(
                        QString::from(t.join_url.as_str()),
                        QString::from(t.chat_name.as_str()),
                    )
                });
            } else {
                CALL.with(|call| call.join_group_call());
            }
        }
        true
    }

    /// "Team > Channel" for a channel id, from the teams list.
    pub(super) fn channel_label(&self, id: &str) -> String {
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        teams
            .as_array()
            .into_iter()
            .flatten()
            .find_map(|t| {
                let ch = t["channels"].as_array()?.iter().find(|c| c["id"] == id)?;
                Some(format!(
                    "{} > {}",
                    t["name"].as_str().unwrap_or_default(),
                    ch["name"].as_str().unwrap_or_default()
                ))
            })
            .unwrap_or_default()
    }

    pub(super) fn on_typing(mut self: Pin<&mut Self>, t: teams_cli::event_hub::Typing) {
        tracing::info!(
            stopped = t.stopped,
            named = !t.sender_name.is_empty(),
            "typing event"
        );
        let chat = self.rust().current_chat_id.to_string();
        let mine = my_mri()
            .as_deref()
            .is_some_and(|me| me.eq_ignore_ascii_case(&t.sender_mri))
            || (t.sender_mri.is_empty() && t.sender_name == core_user_name());
        // The chat list shows typing in any chat (not channels, not above
        // the roster limit: Teams' maxRosterSizeInGroupChatChatServiceLimit).
        if !mine
            && !t.conversation_id.ends_with("@thread.tacv2")
            && api::messages::roster_size(&t.conversation_id)
                .is_none_or(|n| n <= api::messages::MAX_ROSTER)
        {
            let key = if t.sender_mri.is_empty() {
                t.sender_name.clone()
            } else {
                t.sender_mri.to_ascii_lowercase()
            };
            let now = std::time::Instant::now();
            let conv = t.conversation_id.clone();
            let list = &mut self.as_mut().rust_mut().list_typers;
            list.retain(|(c, k, until)| !(c == &conv && k == &key) && *until > now);
            if !t.stopped {
                list.push((
                    conv,
                    key,
                    now + std::time::Duration::from_secs(TYPING_TTL_SECS),
                ));
            }
            self.as_mut().refresh_list_typing();
        }
        // Teams shows no typing indicator in channels, nor in chats above
        // its roster limit.
        if t.conversation_id != chat
            || mine
            || chat.ends_with("@thread.tacv2")
            || api::messages::roster_size(&chat).is_some_and(|n| n > api::messages::MAX_ROSTER)
        {
            return;
        }
        let key = if t.sender_mri.is_empty() {
            t.sender_name.clone()
        } else {
            t.sender_mri.to_ascii_lowercase()
        };
        // The name: the event's, else the person's (Teams resolves it from
        // the MRI); looked up first if not yet known.
        let name = if !t.sender_name.is_empty() {
            Some(t.sender_name.clone())
        } else {
            api::messages::cached_name(&t.sender_mri)
        };
        let Some(name) = name else {
            if t.stopped || t.sender_mri.is_empty() {
                return;
            }
            let qt = self.qt_thread();
            let one_on_one = chat.ends_with("@unq.gbl.spaces");
            let fallback = self.rust().current_chat_name.to_string();
            runtime().spawn(async move {
                let found = match TeamsClient::new().await {
                    Ok(client) => api::messages::person_name(&client, &t.sender_mri).await,
                    Err(_) => None,
                };
                // A 1:1 chat's other member is the one the chat is named after.
                let Some(name) = found.or_else(|| one_on_one.then_some(fallback)) else {
                    return;
                };
                let _ = qt.queue(move |mut this| {
                    this.as_mut().on_typing(teams_cli::event_hub::Typing {
                        sender_name: name,
                        ..t
                    })
                });
            });
            return;
        };
        let now = std::time::Instant::now();
        let typers = &mut self.as_mut().rust_mut().typers;
        typers.retain(|x| x.key != key && x.until > now);
        if !t.stopped {
            typers.push(Typer {
                key,
                name,
                until: now + std::time::Duration::from_secs(TYPING_TTL_SECS),
            });
        }
        self.as_mut().refresh_typing();
    }

    /// The chats someone types in, for the list; expired typers drop off
    /// on their own (checked again when the next one would expire).
    pub(super) fn refresh_list_typing(mut self: Pin<&mut Self>) {
        let now = std::time::Instant::now();
        self.as_mut()
            .rust_mut()
            .list_typers
            .retain(|(_, _, until)| *until > now);
        let mut chats: Vec<String> = self
            .rust()
            .list_typers
            .iter()
            .map(|(c, _, _)| c.clone())
            .collect();
        chats.sort();
        chats.dedup();
        let text = serde_json::to_string(&chats).unwrap_or_default();
        if self.rust().typing_chats_json.to_string() != text {
            self.as_mut()
                .set_typing_chats_json(QString::from(text.as_str()));
        }
        let generation = self.rust().list_typing_generation + 1;
        self.as_mut().rust_mut().list_typing_generation = generation;
        let Some(next) = self.rust().list_typers.iter().map(|(_, _, u)| *u).min() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(
                next.saturating_duration_since(std::time::Instant::now())
                    + std::time::Duration::from_millis(50),
            )
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().list_typing_generation == generation {
                    this.as_mut().refresh_list_typing();
                }
            });
        });
    }

    /// A message from someone typing ends their typing (Teams: any other
    /// message from that user removes them); the others stay.
    pub(super) fn typer_posted(mut self: Pin<&mut Self>, m: &teams_cli::event_hub::PushedMessage) {
        // (In the list too.)
        let mri = m.sender_mri.to_ascii_lowercase();
        let before = self.rust().list_typers.len();
        let conv = m.conversation_id.clone();
        self.as_mut()
            .rust_mut()
            .list_typers
            .retain(|(c, k, _)| !(c == &conv && (k == &mri || k == &m.sender_name)));
        if self.rust().list_typers.len() != before {
            self.as_mut().refresh_list_typing();
        }
        if m.conversation_id != self.rust().current_chat_id.to_string() {
            return;
        }
        let mri = m.sender_mri.to_ascii_lowercase();
        let before = self.rust().typers.len();
        self.as_mut()
            .rust_mut()
            .typers
            .retain(|x| x.key != mri && x.key != m.sender_name);
        if self.rust().typers.len() != before {
            self.as_mut().refresh_typing();
        }
    }

    /// Show who is typing, as Teams words it; when the last typer leaves,
    /// the line stays 3 s more. Expired typers drop off on their own.
    pub(super) fn refresh_typing(mut self: Pin<&mut Self>) {
        let now = std::time::Instant::now();
        self.as_mut().rust_mut().typers.retain(|x| x.until > now);
        let names: Vec<String> = self.rust().typers.iter().map(|x| x.name.clone()).collect();
        let generation = self.rust().typing_generation + 1;
        self.as_mut().rust_mut().typing_generation = generation;
        let qt = self.qt_thread();
        if names.is_empty() {
            runtime().spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(3000)).await;
                let _ = qt.queue(move |mut this| {
                    if this.rust().typing_generation == generation {
                        this.as_mut().set_typing_text(QString::default());
                        this.as_mut().set_typing_avatar(QString::default());
                        this.as_mut().set_typing_avatar_id(QString::default());
                    }
                });
            });
            return;
        }
        let text = super::typing_text(&names);
        if let Some(latest) = self.rust().typers.last().cloned() {
            let id = teams_cli::identity::work_object_id(&latest.key).unwrap_or_default();
            self.as_mut().set_typing_avatar_id(QString::from(id));
            self.as_mut()
                .set_typing_avatar(QString::from(latest.name.as_str()));
        }
        self.as_mut().set_typing_text(QString::from(text.as_str()));
        // Wake when the next typer expires.
        let next = self
            .rust()
            .typers
            .iter()
            .map(|x| x.until)
            .min()
            .unwrap_or(now);
        runtime().spawn(async move {
            tokio::time::sleep(next.saturating_duration_since(std::time::Instant::now())).await;
            let _ = qt.queue(move |mut this| {
                if this.rust().typing_generation == generation {
                    this.as_mut().refresh_typing();
                }
            });
        });
    }

    pub fn start_external_chat(self: Pin<&mut Self>, mri: &QString, name: &QString) {
        let (mri, name) = (mri.to_string(), name.to_string());
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        // (A personal account starts every chat this way, with work users
        // too.)
        let personal = core_personal_account();
        let allowed = teams_cli::identity::is_consumer_mri(&mri)
            || (personal && teams_cli::identity::is_person_mri(&mri));
        if !allowed {
            return;
        }
        with_core(|b| b.set_busy(true));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::start_external_chat(&client, &me, &mri).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                with_core(|b| b.set_busy(false));
                match result {
                    Ok(id) => {
                        tracing::info!("chat with a Teams free user started");
                        this.as_mut().select_chat(
                            &QString::from(id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        this.as_mut().group_chat_created(QString::from(id.as_str()));
                        this.as_mut().reload_chats();
                    }
                    Err(e) if api::is_chat_refused(&e) => this.as_mut().new_chat_refused(),
                    Err(e) => core_status(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn open_chat_with(self: Pin<&mut Self>, oid: &QString, name: &QString) {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return;
        };
        let id = api::directory::one_on_one_chat_id(&me, &oid.to_string());
        self.select_chat(&QString::from(id.as_str()), name);
    }

    pub fn one_on_one_chat_id(&self, oid: &QString) -> QString {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.object_id())
        else {
            return QString::default();
        };
        QString::from(api::directory::one_on_one_chat_id(&me, &oid.to_string()).as_str())
    }

    pub fn create_meeting_private_chat(self: Pin<&mut Self>, oids: &QString) {
        let asked = oids.to_string();
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        let mut members = vec![me];
        members.extend(
            asked
                .split(',')
                .map(str::trim)
                .filter(|o| !o.is_empty())
                .map(teams_cli::identity::user_mri),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::create_group_chat(&client, &members, "").await
            }
            .await;
            let id = match result {
                Ok(id) => id,
                Err(e) => {
                    tracing::warn!("meeting chat tab: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().meeting_private_chat_created(
                    QString::from(asked.as_str()),
                    QString::from(id.as_str()),
                );
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn send_quick_message(self: Pin<&mut Self>, target: &QString, text: &QString) {
        let (target, text) = (target.to_string(), text.to_string().trim().to_string());
        if text.is_empty() || target.is_empty() {
            return;
        }
        let current = self.rust().current_chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = client
                    .self_mri()
                    .ok_or_else(|| anyhow::anyhow!("not signed in"))?;
                let chat = if target.starts_with("19:") || target.starts_with("48:") {
                    target.clone()
                } else if target.eq_ignore_ascii_case(&me) {
                    // Yourself (Teams' "(You)"): your notes chat.
                    "48:notes".to_string()
                } else {
                    api::ensure_one_on_one_chat(&client, &me, &target).await?
                };
                api::send_message_with_client(&client, &chat, &text).await?;
                anyhow::Ok(chat)
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(chat) => {
                    // The open chat shows it (the compose box is untouched).
                    if chat == current && this.rust().current_chat_id.to_string() == chat {
                        this.as_mut().reload_messages();
                    }
                    CALL.with(|call| call.call_action_done(QString::from("quick"), true));
                }
                Err(e) => {
                    tracing::warn!("quick message failed: {}", short_error(&e));
                    CALL.with(|call| call.call_action_done(QString::from("quick"), false));
                }
            });
        });
    }

    pub fn edit_message(self: Pin<&mut Self>, message_id: &QString, text: &QString) {
        let (id, text) = (message_id.to_string(), text.to_string());
        if text.trim().is_empty() {
            return;
        }
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move { api::messages::edit_message(&client, &chat, &id, &text).await })
        });
    }

    pub fn set_thread_read(
        self: Pin<&mut Self>,
        root_id: &QString,
        change: &QString,
        newest_reply: &QString,
    ) {
        use api::msgactions::HorizonChange;
        let id = root_id.to_string();
        let newest = newest_reply.to_string().parse::<i64>().unwrap_or(0);
        let change = match (change.to_string().as_str(), newest) {
            ("clear", _) => HorizonChange::ClearBookmark,
            ("read", n) if n > 0 => HorizonChange::ReadTo(n),
            ("unread", n) if n > 0 => HorizonChange::UnreadFrom(n),
            _ => return,
        };
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                api::msgactions::set_thread_horizon(&client, &chat, &id, change).await
            })
        });
    }

    pub fn set_thread_following(self: Pin<&mut Self>, root_id: &QString, follow: bool) {
        let id = root_id.to_string();
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(
                async move { api::msgactions::set_following(&client, &chat, &id, follow).await },
            )
        });
    }

    pub fn edit_message_rich(
        self: Pin<&mut Self>,
        message_id: &QString,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
    ) {
        let id = message_id.to_string();
        // The emoticons, custom emoji and pictures in the box go out in
        // Teams' own form (the edit form gave them back; the picker adds).
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        if html.trim().is_empty() {
            return;
        }
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                api::messages::edit_message_html(
                    &client,
                    &chat,
                    &id,
                    &html,
                    quote.as_ref(),
                    Some(&mentions),
                )
                .await
            })
        });
    }

    pub fn edit_message_with(
        self: Pin<&mut Self>,
        message_id: &QString,
        editor_html: &QString,
        quote_json: &QString,
        media_json: &QString,
        extras_json: &QString,
    ) {
        let id = message_id.to_string();
        let x: serde_json::Value =
            serde_json::from_str(&extras_json.to_string()).unwrap_or_default();
        let strs = |v: &serde_json::Value, k: &str| -> Vec<String> {
            v.get(k)
                .and_then(|a| a.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|s| s.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default()
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (mut html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut extras = api::messages::EditExtras {
            importance: x
                .get("importance")
                .and_then(|v| v.as_str())
                .map(str::to_string),
            removed_files: x
                .get("removedFiles")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|u| u.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            loop_component: x
                .get("loop")
                .and_then(|l| serde_json::from_value::<api::outbox::LoopEmbed>(l.clone()).ok())
                .filter(|l| !l.component_url.is_empty() && !l.card_client_id.is_empty()),
            // The message's own Loop components and clips taken out, and a
            // post's composer fields (TASK-0265).
            removed_loops: strs(&x, "removedLoops"),
            removed_clips: strs(&x, "removedClips"),
            subject: x
                .get("subject")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().chars().take(250).collect()),
            reply_permission: x
                .get("replyPermission")
                .and_then(|v| v.as_str())
                .filter(|v| matches!(*v, "Everyone" | "AuthorAndOwners"))
                .map(str::to_string),
            post: x.get("post").and_then(|v| v.as_bool()).unwrap_or(false),
            cross_channels: x.get("crossChannels").and_then(|v| v.as_array()).map(|a| {
                a.iter()
                    .filter_map(|c| c.as_str())
                    .filter(|c| c.ends_with("@thread.tacv2"))
                    .map(str::to_string)
                    .collect()
            }),
            team_id: x
                .get("teamId")
                .and_then(|v| v.as_str())
                .filter(|t| t.ends_with("@thread.tacv2"))
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        };
        // A clip recorded in the edit goes before the text, as a send puts
        // it (Teams' AMSVideo), and the message refers to its object.
        let clip = x.get("clip").cloned().unwrap_or_default();
        let clip_id = clip["id"].as_str().unwrap_or_default().to_string();
        if !clip_id.is_empty() {
            let url = clip["url"].as_str().unwrap_or_default().to_string();
            let ok_id = clip_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-');
            let Some(base) = url
                .split_once("/v1/objects/")
                .map(|(b, _)| b.to_string())
                .filter(|_| ok_id && api::messages::is_ams_url(&url))
            else {
                return;
            };
            html = api::video_clips::clip_html(
                &base,
                &clip_id,
                &api::video_clips::new_card_id(),
                clip["duration"].as_f64().unwrap_or(0.0).max(0.0) as u64,
                clip["width"].as_u64().unwrap_or(1280) as u32,
                clip["height"].as_u64().unwrap_or(720) as u32,
            ) + &html;
            extras.ams_references = vec![clip_id];
        }
        let lines: Vec<String> = x
            .get("files")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        let kept_files = x.get("keptFiles").and_then(|v| v.as_u64()).unwrap_or(0);
        if html.trim().is_empty()
            && lines.is_empty()
            && kept_files == 0
            && extras.loop_component.is_none()
        {
            return;
        }
        if !lines.is_empty() {
            with_core(|b| b.set_busy(true));
        }
        let busy = !lines.is_empty();
        let at = id.clone();
        let qt = self.qt_thread();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move {
                // New files as a send makes them: uploaded to your chat
                // files (a channel's folder for a channel), or a cloud
                // file shared with the chat.
                for l in &lines {
                    let entry = match l.strip_prefix("cloud:") {
                        Some(j) => {
                            let f: api::cloud_attach::CloudFile = serde_json::from_str(j)?;
                            api::cloud_attach::send_record(&client, &chat, &f).await
                        }
                        None => {
                            let p = crate::link_gate::file_url_to_path(l);
                            api::files::upload_for_chat(&client, &chat, &p).await
                        }
                    };
                    match entry {
                        Ok(e) => extras.added_files.push(e),
                        Err(e) => {
                            if busy {
                                let _ = qt.queue(|_| {
                                    with_core(|b| b.set_busy(false));
                                });
                            }
                            return Err(e);
                        }
                    }
                }
                let r = api::messages::edit_message_with(
                    &client,
                    &chat,
                    &id,
                    &html,
                    quote.as_ref(),
                    Some(&mentions),
                    &extras,
                )
                .await;
                if busy {
                    let _ = qt.queue(|_| {
                        with_core(|b| b.set_busy(false));
                    });
                }
                r
            })
        });
    }

    pub fn delete_message(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here()
            .lock()
            .unwrap()
            .insert(id.clone(), std::time::Instant::now());
        let chat_id = self.chat_of(&id);
        if chat_id.is_empty() {
            return;
        }
        // As message_action, but a failure marks the message as Teams does
        // ("Delete failed" by it) and it shows again as it was.
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = match TeamsClient::new().await {
                Ok(client) => api::messages::delete_message(&client, &chat_id, &id).await,
                Err(e) => Err(e),
            };
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&chat_id),
                Err(e) => {
                    tracing::warn!(error = %short_error(&e), "delete failed");
                    deleted_here().lock().unwrap().remove(&id);
                    this.as_mut().delete_failed(QString::from(id.as_str()));
                    this.as_mut().reload_where(&chat_id);
                }
            });
        });
    }

    /// Undo a delete made in this session (Teams' Undo on the tombstone).
    pub fn undo_delete_message(self: Pin<&mut Self>, message_id: &QString) {
        let id = message_id.to_string();
        deleted_here().lock().unwrap().remove(&id);
        let at = id.clone();
        self.message_action(&at, move |client, chat| {
            Box::pin(async move { api::messages::undelete_message(&client, &chat, &id).await })
        });
    }

    /// Run a message change in the open chat, then reload it.
    pub(super) fn message_action<F>(self: Pin<&mut Self>, message_id: &str, act: F)
    where
        F: FnOnce(
                TeamsClient,
                String,
            ) -> std::pin::Pin<
                Box<dyn std::future::Future<Output = anyhow::Result<()>> + Send>,
            > + Send
            + 'static,
    {
        let chat_id = self.chat_of(message_id);
        if chat_id.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let changed = chat_id.clone();
            let result = match TeamsClient::new().await {
                Ok(client) => act(client, chat_id).await,
                Err(e) => Err(e),
            };
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&changed),
                Err(e) => core_status(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn toggle_reaction(self: Pin<&mut Self>, message_id: &QString, key: &QString, on: bool) {
        let (message_id, key) = (message_id.to_string(), key.to_string());
        let chat_id = self.chat_of(&message_id);
        if chat_id.is_empty() || message_id.is_empty() {
            return;
        }
        // Adding another skin tone of an emoticon we reacted with replaces
        // that one (Teams: one tone per emoticon).
        let replaces: Option<String> = on
            .then(|| {
                let shown: serde_json::Value =
                    serde_json::from_str(&self.shown_json_of(&chat_id)).ok()?;
                let common = api::messages::common_key(&key);
                let m = shown
                    .as_array()?
                    .iter()
                    .find(|m| m["id"].as_str() == Some(message_id.as_str()))?;
                m["reactions"]
                    .as_array()?
                    .iter()
                    .find(|r| {
                        r["mine"].as_bool() == Some(true)
                            && r["key"].as_str() == Some(common)
                            && r["my_key"].as_str() != Some(key.as_str())
                    })
                    .and_then(|r| r["my_key"].as_str().map(str::to_string))
            })
            .flatten();
        // Adding one moves it to the front of Recent, which roams (Teams'
        // addEmojisInRecent).
        let recent = on.then(|| {
            let now: Vec<String> =
                serde_json::from_str(&core_get(|b| b.recent_reactions_json().to_string()))
                    .unwrap_or_default();
            api::emoticons::note_recent(&now, &key)
        });
        let mut this = self;
        if let Some(r) = &recent {
            let text = serde_json::to_string(r).unwrap_or_default();
            with_core(|b| b.set_recent_reactions_json(QString::from(text.as_str())));
        }
        // Teams shows the change at once and puts it back if the write
        // fails (573742; TASK-0616).
        let me = my_mri().unwrap_or_default();
        let now = teams_cli::clock::now_ms();
        this.as_mut().update_shown(&message_id, |m| {
            m.reactions = api::messages::with_my_reaction(&m.reactions, &key, on, &me, now);
        });
        let qt = this.qt_thread();
        let changed = chat_id.clone();
        let (shown_id, undo_key, replaced) = (message_id.clone(), key.clone(), replaces.clone());
        runtime().spawn(async move {
            // One reaction write at a time: the service rejects concurrent
            // changes to a message's emotions.
            static WRITES: std::sync::OnceLock<tokio::sync::Mutex<()>> = std::sync::OnceLock::new();
            let _turn = WRITES.get_or_init(Default::default).lock().await;
            let result = async {
                let client = TeamsClient::new().await?;
                if let Some(old) = &replaces {
                    let wire = api::emoticons::server_key(old);
                    api::messages::set_reaction(&client, &chat_id, &message_id, wire, false)
                        .await?;
                }
                // The service keys a few emoticons differently (Teams' 77708).
                let wire = api::emoticons::server_key(&key);
                api::messages::set_reaction(&client, &chat_id, &message_id, wire, on).await?;
                if let Some(r) = recent
                    && let Err(e) = api::emoticons::set_recent_reactions(&client, &r).await
                {
                    tracing::warn!("recent reactions not saved: {}", short_error(&e));
                }
                anyhow::Ok(())
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&changed),
                Err(e) => {
                    tracing::warn!("reaction not changed: {}", short_error(&e));
                    // Take this change back where it shows (only this one:
                    // a snapshot could hold another unconfirmed change), then
                    // ask the service for what it has (a tone it removed;
                    // agy on #359).
                    // (In the chat it was made in, the open one or not; a
                    // tone it replaced comes back.)
                    this.as_mut().update_shown_in(&changed, &shown_id, |m| {
                        m.reactions = match (&replaced, on) {
                            (Some(old), true) => {
                                api::messages::with_my_reaction(&m.reactions, old, true, &me, now)
                            }
                            _ => api::messages::with_my_reaction(
                                &m.reactions,
                                &undo_key,
                                !on,
                                &me,
                                now,
                            ),
                        };
                    });
                    this.as_mut().reload_where(&changed);
                    // A message at the service's size limit takes no more
                    // reactions (413); Teams' words for it.
                    let text = if format!("{e:#}").contains("HTTP 413") {
                        tr("Current message size limit reached. We can't add any more reactions.")
                    } else {
                        short_error(&e)
                    };
                    core_status(QString::from(text.as_str()));
                }
            });
        });
    }

    pub fn load_reaction_users(self: Pin<&mut Self>, message_id: &QString, key: &QString) {
        let (message_id, key) = (message_id.to_string(), key.to_string());
        let chat_id = self.chat_of(&message_id);
        if chat_id.is_empty() || message_id.is_empty() || key.is_empty() {
            return;
        }
        let me = my_mri().unwrap_or_default();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // (The service's key, as the reaction was written.)
                let wire = api::emoticons::server_key(&key);
                api::messages::reaction_users(&client, &chat_id, &message_id, wire, &me).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(mut users) => {
                    // (Named by the pill's key, as the list shows it.)
                    for u in &mut users {
                        u.key = key.clone();
                    }
                    let text = serde_json::to_string(&users).unwrap_or_else(|_| "[]".into());
                    this.as_mut().reaction_users_loaded(
                        QString::from(message_id.as_str()),
                        QString::from(key.as_str()),
                        QString::from(text.as_str()),
                    );
                }
                Err(e) => tracing::warn!("who reacted unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn user_typing(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        // (The open chat's members, as load_chat_members fetched them.)
        let members =
            serde_json::from_str::<Vec<serde_json::Value>>(&self.chat_members_json().to_string())
                .map_or(0, |m| m.len());
        if !super::typing_goes_to(&chat_id, members) {
            return;
        }
        let now = std::time::Instant::now();
        if self
            .rust()
            .last_typing_sent
            .is_some_and(|t| now.duration_since(t).as_secs() < TYPING_SEND_INTERVAL_SECS)
        {
            return;
        }
        self.as_mut().rust_mut().last_typing_sent = Some(now);
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::send_typing(&client, &chat_id).await
            }
            .await;
            if let Err(e) = result {
                tracing::debug!("typing indicator failed: {}", short_error(&e));
            }
        });
    }

    /// Show the open chat's new messages a push carried whole (`messages`,
    /// as the service lists them; the push arrived at `arrived`) from the
    /// push, as Teams does, instead of fetching the chat again (TASK-0546):
    /// parsed and their pictures fetched off the GUI thread, then added to
    /// its timeline, drawn and kept on disk, and the chat marked read as a
    /// load would. If they can't be (a message a page would show
    /// differently, no timeline yet) and the push said nothing else
    /// (`complete`, so no fetch was made for it), the chat is fetched.
    pub(super) fn show_from_push(
        self: Pin<&mut Self>,
        chat_id: String,
        messages: Vec<serde_json::Value>,
        complete: bool,
        arrived: std::time::Instant,
    ) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let views = pushed_views(&chat_id, messages).await;
            let _ = qt.queue(move |mut this| {
                // (Another chat opened meanwhile: it loads its own.)
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                let newest = views
                    .as_deref()
                    .and_then(|v| show_pushed(&chat_id, v, arrived));
                let Some(newest) = newest else {
                    if complete {
                        this.as_mut().reload_messages();
                    }
                    return;
                };
                this.as_mut().publish_open_timeline();
                let owner = my_mri().unwrap_or_default();
                keep_shown_on_disk(owner, &chat_id);
                if newest.is_some() {
                    this.as_mut().rust_mut().newest_message_id = newest;
                    this.as_mut().mark_current_read();
                }
                tracing::info!(
                    messages = views.as_ref().map_or(0, Vec::len),
                    ms = arrived.elapsed().as_millis() as u64,
                    "shown from the push"
                );
            });
        });
    }

    /// Pushed chat events: `ids` the conversations they changed, `unread`
    /// those of them that got a new message from someone else, and `whole`
    /// the new messages the push carried whole, by chat (the open chat's
    /// are shown from the push, `show_from_push`: when that is all it said
    /// about the chat, it isn't fetched again). The push came at `arrived`.
    pub(super) fn on_chat_push(
        mut self: Pin<&mut Self>,
        ids: Vec<String>,
        unread: Vec<String>,
        whole: Vec<teams_cli::event_hub::WholeMessages>,
        arrived: std::time::Instant,
    ) {
        // Waiting in a lobby whose chat already exists: the first push of
        // the lobby chat thread is how its messages reach us (no
        // conversationUpdate then); a meeting thread that is the lobby's
        // chat (meetingChatType "lobby") becomes the call's lobby chat.
        if calling::call_state().to_string() == "lobby" && calling::call_lobby_thread().is_empty() {
            let main = calling::call_thread_id().to_string();
            let candidates: Vec<String> = ids
                .iter()
                .filter(|i| i.starts_with("19:meeting_") && **i != main)
                .cloned()
                .collect();
            if !candidates.is_empty() {
                let qt = self.qt_thread();
                runtime().spawn(async move {
                    let Ok(client) = TeamsClient::new().await else {
                        return;
                    };
                    for id in candidates {
                        let url = format!(
                            "{}/v1/threads/{}?view=msnp24Equivalent",
                            client.chat_service_url(),
                            id
                        );
                        let Ok(resp) = client.chat_get(&url).await else {
                            continue;
                        };
                        let Ok(v) = resp.json::<serde_json::Value>().await else {
                            continue;
                        };
                        if v.pointer("/properties/meetingChatType")
                            .and_then(|t| t.as_str())
                            == Some("lobby")
                        {
                            tracing::info!("lobby chat thread from a chat push");
                            let _ = qt.queue(move |_| {
                                if calling::call_lobby_thread().is_empty() {
                                    calling::set_call_lobby_thread(QString::from(id.as_str()));
                                }
                            });
                            break;
                        }
                    }
                });
            }
        }
        let current = self.rust().current_chat_id.to_string();
        let mut shown_whole = false;
        if let Some(w) = whole.into_iter().find(|w| w.conversation_id == current) {
            shown_whole = w.complete;
            self.as_mut()
                .show_from_push(current.clone(), w.messages, w.complete, arrived);
        }
        let mut list_changed = false;
        // New notifications: refresh Activity (and its badge).
        if ids.iter().any(|i| api::activity::is_feed_conversation(i)) {
            CHAT.with(|b| b.load_activity());
        }
        // Followed threads, Saved or Mentions changed: the list's Quick
        // views recount.
        if ids
            .iter()
            .any(|i| i == "48:threads" || i == "48:saved" || i == "48:mentions")
        {
            let v = self.rust().quick_views_version.wrapping_add(1);
            self.as_mut().set_quick_views_version(v);
        }
        // A reminder set, changed or come due (Teams' reminders slice
        // follows its 48:reminders stream live).
        if ids.iter().any(|i| i == "48:reminders") {
            CHAT.with(|b| b.load_reminders());
        }
        for id in ids.iter().filter(|i| !i.starts_with("48:")) {
            let channel = id.split(';').next().unwrap_or_default().to_string();
            let open: Vec<String> = self
                .rust()
                .thread_windows
                .iter()
                .filter(|t| window_channel(t) == channel.as_str())
                .cloned()
                .collect();
            for t in open {
                self.as_mut().reload_thread_window(t);
            }
        }
        let mut reload = false;
        // (a personal account's Activity thread is the feed, not a chat)
        for id in ids
            .into_iter()
            .filter(|i| !i.starts_with("48:") && !api::activity::is_feed_conversation(i))
        {
            // It changed: a read-back of its unread state taken before
            // this push no longer holds (UnreadChats::apply_read_back).
            self.as_mut().rust_mut().unread.touch(&id);
            // A thread's push names "<channel>;messageid=<post>": the open
            // channel shows its replies (and, in the Threads layout, their
            // counts and replies also sent to the channel).
            if id == current || id.split(';').next() == Some(current.as_str()) {
                reload |= !(shown_whole && id == current);
            } else if unread.contains(&id) {
                list_changed |= self.as_mut().rust_mut().unread.insert(id);
            } else if id.starts_with("19:")
                && !id.contains(';')
                && !id.ends_with("@thread.tacv2")
                && !id.ends_with("@thread.skype")
            {
                // A chat's properties changed (a hide or unhide, its read
                // horizon, Mark as unread on another device): its unread
                // state is read back once the pushes settle.
                if let Ok(mut s) = unread_to_check().lock() {
                    s.insert(id);
                }
            }
        }
        if reload {
            self.as_mut().reload_messages();
        }
        if list_changed {
            self.as_mut().publish_chats();
        }
        self.as_mut().reload_chats_soon();
    }

    /// Reload the chat list once pushes settle: a burst of them (another
    /// client hiding hundreds of chats in a row, each pushing conversation
    /// updates) reads and publishes the list a few times, not once per
    /// push. It waits for a quiet moment, never longer than
    /// `CHAT_RELOAD_MAX_WAIT` after the first push.
    pub(super) fn reload_chats_soon(self: Pin<&mut Self>) {
        static PENDING: AtomicBool = AtomicBool::new(false);
        static LAST_MS: AtomicU64 = AtomicU64::new(0);
        let now_ms = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or_default()
        };
        LAST_MS.store(now_ms(), Ordering::SeqCst);
        if PENDING.swap(true, Ordering::SeqCst) {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let first = now_ms();
            loop {
                tokio::time::sleep(CHAT_RELOAD_QUIET).await;
                let now = now_ms();
                let quiet = now.saturating_sub(LAST_MS.load(Ordering::SeqCst));
                let waited = now.saturating_sub(first);
                if quiet >= CHAT_RELOAD_QUIET.as_millis() as u64
                    || waited >= CHAT_RELOAD_MAX_WAIT.as_millis() as u64
                {
                    break;
                }
            }
            let _ = qt.queue(|mut this| {
                PENDING.store(false, Ordering::SeqCst);
                this.as_mut().reload_chats();
                this.as_mut().check_unread();
            });
        });
    }

    /// Take the chat service's unread state for the chats whose properties
    /// changed (`unread_to_check`): marked unread or read on another device
    /// shows here too, as in Teams. Chats beyond the service's latest
    /// hundred keep theirs.
    pub(super) fn check_unread(self: Pin<&mut Self>) {
        let ids: Vec<String> = match unread_to_check().lock() {
            Ok(mut s) => s.drain().collect(),
            Err(_) => return,
        };
        if ids.is_empty() {
            return;
        }
        // Where each chat stood as the request went out.
        let marks = self.rust().unread.marks(ids);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::chat_unread_states(&client).await
            }
            .await;
            let states: HashMap<String, bool> = match result {
                Ok(s) => s.into_iter().collect(),
                Err(e) => {
                    tracing::warn!("unread state failed: {}", short_error(&e));
                    return;
                }
            };
            let _ = qt.queue(move |mut this| {
                let current = this.rust().current_chat_id.to_string();
                if this
                    .as_mut()
                    .rust_mut()
                    .unread
                    .apply_read_back(marks, &states, &current)
                {
                    this.as_mut().publish_chats();
                }
            });
        });
    }

    /// Reload the chat list quietly (new chats, new order), keeping unread
    /// flags. Pushes arriving while a reload runs are folded into it.
    pub(super) fn reload_chats(self: Pin<&mut Self>) {
        static RUNNING: AtomicBool = AtomicBool::new(false);
        static AGAIN: AtomicBool = AtomicBool::new(false);
        if RUNNING.swap(true, Ordering::SeqCst) {
            AGAIN.store(true, Ordering::SeqCst);
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let started = std::time::Instant::now();
            let result = load_overview().await;
            let read_ms = started.elapsed().as_millis() as u64;
            let _ = qt.queue(move |mut this| {
                RUNNING.store(false, Ordering::SeqCst);
                match result {
                    Ok((_, chats)) => {
                        let shown = std::time::Instant::now();
                        this.as_mut().rust_mut().chats = chats;
                        if this.rust().chats_failed {
                            this.as_mut().set_chats_failed(false);
                        }
                        this.as_mut().publish_chats();
                        tracing::info!(
                            read_ms,
                            publish_ms = shown.elapsed().as_millis() as u64,
                            "chat list reloaded"
                        );
                    }
                    Err(e) => {
                        tracing::warn!("chat list reload failed: {}", short_error(&e));
                        if this.rust().chats.is_empty() {
                            this.as_mut().set_chats_failed(true);
                        }
                    }
                }
                if AGAIN.swap(false, Ordering::SeqCst) {
                    this.as_mut().reload_chats();
                }
            });
        });
    }

    pub fn retry_chats(self: Pin<&mut Self>) {
        self.reload_chats();
    }

    pub fn select_chat(mut self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
        use crate::open_timing::{Watch, mark};
        crate::open_timing::open_started();
        // Its messages start loading first: the views' own work for the
        // switch (hundreds of ms) then overlaps the requests (TASK-0457).
        read_at_open().lock().unwrap().remove(&chat_id.to_string());
        // Opening a chat marks it read again, even after Mark as unread.
        self.as_mut()
            .rust_mut()
            .marked_read
            .reopened(&chat_id.to_string());
        if !chat_id.is_empty() {
            self.as_mut().start_messages_load(chat_id.to_string());
        }
        let watch = Watch::start();
        if self.as_mut().rust_mut().unread.remove(&chat_id.to_string()) {
            self.as_mut().publish_chats();
        }
        self.as_mut().rust_mut().typers.clear();
        self.as_mut().rust_mut().reply_quote = None;
        self.as_mut().rust_mut().next_importance.clear();
        self.as_mut().rust_mut().next_url_preview = None;
        self.as_mut().rust_mut().next_url_preview_on_send = false;
        self.as_mut().rust_mut().next_app_card = None;
        self.as_mut().rust_mut().next_loop = None;
        self.as_mut().rust_mut().next_post = None;
        self.as_mut().rust_mut().next_schedule_ms = None;
        self.as_mut().rust_mut().typing_generation += 1;
        self.as_mut().set_typing_text(QString::default());
        self.as_mut().set_typing_avatar(QString::default());
        self.as_mut().set_typing_avatar_id(QString::default());
        self.as_mut().rust_mut().newest_message_id = None;
        mark("select: chat list and typing reset", watch.ms(), 0);
        let watch = Watch::start();
        self.as_mut().chat_opened(chat_id.clone());
        mark("select: chat_opened (QML handlers)", watch.ms(), 0);
        let watch = Watch::start();
        self.as_mut().set_current_chat_id(chat_id.clone());
        mark("select: currentChatId set (QML bindings)", watch.ms(), 0);
        // (This visit hasn't loaded the chat yet: until it has, a pushed
        // message is shown by that load, not added to what is kept from
        // the last visit, TASK-0546.)
        kept_pages().lock().unwrap().remove(&chat_id.to_string());
        let watch = Watch::start();
        // (A chat opened without its name takes the chat list's: the
        // conversation's header and compose box go by it, TASK-0785.)
        let name = if chat_name.is_empty() {
            let teams: serde_json::Value =
                serde_json::from_str(&self.teams_json().to_string()).unwrap_or_default();
            listed_chat_name(&self.rust().chats, &teams, &chat_id.to_string())
                .map(|n| QString::from(n.as_str()))
                .unwrap_or_default()
        } else {
            chat_name.clone()
        };
        self.as_mut().set_current_chat_name(name);
        mark("select: currentChatName set (QML bindings)", watch.ms(), 0);
        // The messages loaded on its last visit show at once (as Teams
        // shows its cached ones) while they load again; without their
        // "Last read" line, which is from that visit (TASK-0457).
        let kept = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id.to_string())
            .cloned();
        // Not visited since start: the timeline kept on disk from the
        // last time (TASK-0493/0494), kept for the redraws until the
        // fresh one lands.
        let kept = kept.or_else(|| {
            let watch = Watch::start();
            let owner = my_mri().unwrap_or_default();
            let t = crate::timeline_cache::load(&chat_id.to_string(), &owner)?;
            mark(
                "select: timeline read from disk",
                watch.ms(),
                t.len() as i64,
            );
            server_timelines()
                .lock()
                .unwrap()
                .entry(chat_id.to_string())
                .or_insert_with(|| t.clone());
            // (Counted among the kept ones, even if its load fails.)
            keep_timeline(&chat_id.to_string());
            Some(t)
        });
        let shown = kept
            .map(|mut t| {
                for m in t.iter_mut() {
                    m.first_unread = false;
                }
                with_lies(&chat_id.to_string(), t)
            })
            .filter(|t| !t.is_empty())
            .and_then(|t| serde_json::to_string(&t).ok());
        self.as_mut().set_messages_cached(shown.is_some());
        let watch = Watch::start();
        self.as_mut()
            .set_messages_json(QString::from(shown.as_deref().unwrap_or("[]")));
        match &shown {
            Some(json) => mark("gui: cached messages shown", watch.ms(), json.len() as i64),
            None => mark("select: messages cleared", watch.ms(), 0),
        }
        let watch = Watch::start();
        self.as_mut().set_chat_read_to(QString::default());
        self.as_mut().load_chat_members();
        self.as_mut().load_chat_meeting();
        self.as_mut().set_scheduled_json(QString::from("[]"));
        self.as_mut().rust_mut().scheduled_after_load = true;
        let id = chat_id.to_string();
        if self.is_channel_conversation(&id) {
            self.as_mut().check_channel_layout(id);
        }
        mark("select: members and meeting asked", watch.ms(), 0);
    }

    /// A channel's layout as the chat service has it, when the teams list
    /// says otherwise (or nothing): Teams lays the channel out by it.
    pub(super) fn check_channel_layout(self: Pin<&mut Self>, channel: String) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            let Ok(Some(modality)) = api::messages::thread_modality(&client, &channel).await else {
                return;
            };
            let _ = qt.queue(move |mut this| {
                let mut teams: serde_json::Value =
                    serde_json::from_str(&this.rust().teams_json.to_string()).unwrap_or_default();
                let mut changed = false;
                for t in teams.as_array_mut().into_iter().flatten() {
                    for c in t["channels"].as_array_mut().into_iter().flatten() {
                        if c["id"].as_str() == Some(channel.as_str())
                            && c["layout"].as_str() != Some(modality.as_str())
                        {
                            c["layout"] = json!(modality);
                            changed = true;
                        }
                    }
                }
                let was_threads = this.channel_is_threads(&channel);
                this.as_mut()
                    .rust_mut()
                    .channel_layouts
                    .insert(channel.clone(), modality.clone());
                if changed {
                    tracing::info!(%modality, "channel layout from the chat service");
                    this.as_mut()
                        .set_teams_json(QString::from(teams.to_string().as_str()));
                }
                // The list was loaded for the other layout: a posts
                // channel keeps its tombstones, a threads channel doesn't.
                if was_threads != this.channel_is_threads(&channel)
                    && this.rust().current_chat_id.to_string() == channel
                {
                    this.as_mut().reload_messages();
                }
            });
        });
    }

    /// The open chat and any channel windows share the scheduled drafts stream.
    pub(super) fn load_scheduled(mut self: Pin<&mut Self>) {
        let chat = self.rust().current_chat_id.to_string();
        self.as_mut().set_scheduled_json(QString::from("[]"));
        self.load_scheduled_for((!chat.is_empty() && !chat.starts_with("48:")).then_some(chat));
    }

    pub(super) fn load_window_scheduled(self: Pin<&mut Self>) {
        self.load_scheduled_for(None);
    }

    fn load_scheduled_for(self: Pin<&mut Self>, chat: Option<String>) {
        let windows: Vec<_> = self
            .rust()
            .thread_windows
            .iter()
            .map(|t| window_channel(t).to_owned())
            .collect();
        if chat.is_none() && windows.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let page = api::drafts::page(&client).await?;
                let me = client.self_mri().unwrap_or_default();
                let name = client.display_name().unwrap_or_default();
                let mut list = api::scheduled::scheduled_from(&page, &me, &name);
                list.retain(|s| {
                    chat.iter()
                        .chain(&windows)
                        .any(|c| in_conversation(&s.conversation, c))
                });
                use futures::StreamExt;
                futures::stream::iter(list.iter_mut())
                    .for_each_concurrent(LOCALIZE_AT_ONCE, |s| {
                        localize_message(&client, &mut s.message)
                    })
                    .await;
                anyhow::Ok((page, list))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((page, list)) => {
                    this.as_mut().apply_roamed(&page);
                    this.as_mut().show_window_scheduled(&list);
                    let Some(chat) = chat else { return };
                    if this.rust().current_chat_id.to_string() != chat {
                        return;
                    }
                    let mine: Vec<_> = list
                        .iter()
                        .filter(|s| in_conversation(&s.conversation, &chat))
                        .collect();
                    let json = serde_json::to_string(&mine).unwrap_or_else(|_| "[]".into());
                    this.as_mut()
                        .set_scheduled_json(QString::from(json.as_str()));
                }
                Err(e) => tracing::debug!("scheduled messages unavailable: {}", short_error(&e)),
            });
        });
    }

    /// window_scheduled_json from your scheduled messages: those in the
    /// channels that thread windows and channel pop-outs show.
    pub(super) fn show_window_scheduled(
        mut self: Pin<&mut Self>,
        list: &[api::scheduled::Scheduled],
    ) {
        let channels: Vec<String> = self
            .rust()
            .thread_windows
            .iter()
            .map(|t| window_channel(t).to_string())
            .filter(|c| c.ends_with("@thread.tacv2"))
            .collect();
        let shown: Vec<_> = list
            .iter()
            .filter(|s| channels.iter().any(|c| in_conversation(&s.conversation, c)))
            .collect();
        let json = serde_json::to_string(&shown).unwrap_or_else(|_| "[]".into());
        if self.rust().window_scheduled_json.to_string() != json {
            self.as_mut()
                .set_window_scheduled_json(QString::from(json.as_str()));
        }
    }

    pub fn set_next_schedule(mut self: Pin<&mut Self>, ms: &QString) {
        self.as_mut().rust_mut().next_schedule_ms =
            ms.to_string().parse::<i64>().ok().filter(|m| *m > 0);
    }

    pub fn compose_picture_copy(&self, path: &QString) -> QString {
        let src = std::path::PathBuf::from(path.to_string());
        let ext = src
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .filter(|e| ["png", "jpg", "jpeg", "gif", "bmp", "webp"].contains(&e.as_str()));
        let (Some(ext), true) = (ext, src.is_file()) else {
            return QString::default();
        };
        let dir = pasted_dir();
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join(format!("{}.{ext}", uuid::Uuid::new_v4()));
        if let Err(e) = std::fs::copy(&src, &dest) {
            tracing::warn!("attach media: {e}");
            return QString::default();
        }
        QString::from(
            json!({ "path": dest.display().to_string() })
                .to_string()
                .as_str(),
        )
    }

    pub fn paste_compose_picture(&self) -> QString {
        let base = std::env::var_os("XDG_CACHE_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache"))
            })
            .unwrap_or_else(std::env::temp_dir);
        let dir = base.join("ost").join("pasted");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(format!("{}.png", uuid::Uuid::new_v4()));
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        let (mut w, mut h) = (0i32, 0i32);
        // SAFETY: a NUL-terminated path and two live ints, written by Qt.
        let r = unsafe { ost_save_clipboard_picture(c.as_ptr(), &mut w, &mut h) };
        let out = match r {
            1 => json!({ "path": format!("file://{}", path.display()), "width": w, "height": h }),
            -1 => json!({ "failed": true }),
            _ => return QString::default(),
        };
        QString::from(out.to_string().as_str())
    }

    pub fn paste_clipboard_image(&self, dir: &QString) -> QString {
        let dir = std::path::PathBuf::from(dir.to_string());
        let n = std::fs::read_dir(&dir).map(|d| d.count()).unwrap_or(0) + 1;
        let path = dir.join(format!("Pasted image {n}.png"));
        let Ok(c) = std::ffi::CString::new(path.display().to_string()) else {
            return QString::default();
        };
        // SAFETY: a NUL-terminated path, written by Qt before returning.
        if unsafe { ost_save_clipboard_image(c.as_ptr()) } {
            QString::from(path.display().to_string().as_str())
        } else {
            QString::default()
        }
    }

    pub fn find_file_action(self: Pin<&mut Self>, op: &QString, url: &QString) {
        let (op, url) = (op.to_string(), url.to_string());
        if !url.starts_with("https://") {
            return;
        }
        let dir = if op == "download" {
            let Some(d) = download_dir() else { return };
            Some(d)
        } else {
            None
        };
        let qt = self.qt_thread();
        core_status(QString::from(if op == "download" {
            teams_cli::i18n::tr_id("Downloading...", "files:k9b1qlyvw")
        } else {
            String::new()
        }));
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let item = api::drive::item_by_url(&client, &url).await?;
                match dir {
                    Some(dir) => {
                        let path = api::drive::download(&client, &item, &dir).await?;
                        tracing::info!(path = %path.display(), "file downloaded");
                        Ok(file_downloaded(false))
                    }
                    None => {
                        api::drive::set_favorite(&client, &item.drive_id, &item.id, true).await?;
                        Ok(tr("Added \"%1\" to OneDrive Favorites").replace("%1", &item.name))
                    }
                }
            }
            .await;
            let msg = match result {
                Ok(m) => m,
                Err(e) => short_error(&e),
            };
            let _ = qt.queue(move |_| core_status(QString::from(msg.as_str())));
        });
    }

    pub fn cancel_scheduled(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        // A channel reply's leaves its tombstone in the thread (TASK-0442).
        let tomb = [
            self.rust().scheduled_json.to_string(),
            self.rust().window_scheduled_json.to_string(),
        ]
        .iter()
        .filter_map(|j| serde_json::from_str::<Vec<serde_json::Value>>(j).ok())
        .flatten()
        .find(|s| s["id"].as_str() == Some(id.as_str()))
        .and_then(|s| draft_tombstone(&s));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::scheduled::cancel(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    if let Some(tomb) = tomb {
                        deleted_drafts().lock().unwrap().push(tomb);
                        this.as_mut().refresh_lies();
                    }
                    this.as_mut().load_scheduled()
                }
                Err(e) => core_status(QString::from(short_error(&e).as_str())),
            });
        });
    }

    pub fn edit_scheduled(
        self: Pin<&mut Self>,
        id: &QString,
        client_message_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        send_at_ms: &QString,
        quote_json: &QString,
        extras_json: &QString,
    ) {
        let Ok(at_ms) = send_at_ms.to_string().parse::<i64>() else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let chat_id = self.rust().current_chat_id.to_string();
        if html.trim().is_empty() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        // Where it goes: the draft's own conversation (a reply's thread
        // keeps it, TASK-0420; a thread window's or channel pop-out's
        // too, TASK-0424), else the chat shown.
        let draft = id.to_string();
        let find_in = |json: &QString| {
            serde_json::from_str::<Vec<serde_json::Value>>(&json.to_string())
                .unwrap_or_default()
                .into_iter()
                .find(|s| s["id"].as_str() == Some(draft.as_str()))
        };
        let in_chat = find_in(&self.rust().scheduled_json).filter(|s| {
            s["conversation"]
                .as_str()
                .is_some_and(|c| in_conversation(c, &chat_id))
        });
        let found = in_chat.or_else(|| find_in(&self.rust().window_scheduled_json));
        let conversation = found
            .as_ref()
            .and_then(|s| s["conversation"].as_str().map(str::to_string))
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| chat_id.clone());
        if conversation.is_empty() {
            return;
        }
        // (Placed after the newest message of the chat or channel it goes
        // to.)
        let timeline = conversation
            .split(';')
            .next()
            .unwrap_or_default()
            .to_string();
        // (Its delivery option stays as it was scheduled.)
        let importance = found
            .as_ref()
            .and_then(|s| s["message"]["importance"].as_str())
            .filter(|i| *i == "high" || *i == "urgent")
            .unwrap_or_default()
            .to_string();
        // (Its quote, as the edit box still has it.)
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = self.outgoing(&timeline, conversation, html, mentions, quote, importance);
        // (And a Threads reply sent to the channel too stays so.)
        o.shared_in_main = found
            .as_ref()
            .and_then(|s| s["message"]["shared_in_main"].as_bool())
            .unwrap_or(false);
        if !client_message_id.is_empty() {
            o.client_message_id = client_message_id.to_string();
        }
        // Its clip and Loop component stay unless the edit took them out.
        let extras: serde_json::Value =
            serde_json::from_str(&extras_json.to_string()).unwrap_or_default();
        let none_removed = |k: &str| extras[k].as_array().is_none_or(|a| a.is_empty());
        let (keep_clips, keep_loop) = (none_removed("removedClips"), none_removed("removedLoops"));
        let id = id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let mut o = o;
            let result = async {
                let client = TeamsClient::new().await?;
                let page = api::drafts::page(&client).await?;
                if let Some(d) = page["drafts"]
                    .as_array()
                    .and_then(|a| a.iter().find(|m| m["id"].as_str() == Some(id.as_str())))
                {
                    let (clips, refs, kept_loop) =
                        api::scheduled::kept_parts(d, keep_clips, keep_loop);
                    if !clips.is_empty() {
                        // (A clip goes before the text, after a quote.)
                        let quote = o
                            .quote
                            .as_ref()
                            .map(api::messages::quote_html)
                            .unwrap_or_default();
                        let text = o
                            .content
                            .strip_prefix(quote.as_str())
                            .unwrap_or(&o.content)
                            .to_string();
                        o.content = format!("{quote}{clips}{text}");
                    }
                    o.ams_references.extend(refs);
                    if o.loop_component.is_none() {
                        o.loop_component = kept_loop;
                    }
                }
                api::scheduled::edit(&client, &id, &o, at_ms).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().load_scheduled(),
                Err(e) => {
                    tracing::warn!("scheduled edit failed: {}", short_error(&e));
                    core_status(QString::from(tr("Failed to edit scheduled message")))
                }
            });
        });
    }

    /// Schedule `o` (Teams' Schedule message), then show it waiting.
    pub(super) fn schedule_outgoing(self: Pin<&mut Self>, o: api::outbox::Outgoing, at_ms: i64) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::scheduled::schedule(&client, &o, at_ms).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(_) => this.as_mut().load_scheduled(),
                Err(e) => {
                    tracing::warn!("schedule failed: {}", short_error(&e));
                    core_status(QString::from(tr("Failed to schedule.")))
                }
            });
        });
    }

    /// Fetch the open chat's members (names and e-mail from Graph).
    /// A meeting chat's meeting (for the header's Join).
    pub(super) fn load_chat_meeting(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_chat_meeting_json(QString::default());
        if !chat_id.starts_with("19:meeting_") {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let id = &chat_id;
            let result = retry_throttled(|| async move {
                let client = TeamsClient::new().await?;
                api::chat_meeting(&client, id).await
            })
            .await;
            let _ = qt.queue(move |mut this| {
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                match result {
                    Ok(Some(m)) => {
                        let text = serde_json::to_string(&m).unwrap_or_default();
                        this.as_mut()
                            .set_chat_meeting_json(QString::from(text.as_str()));
                    }
                    Ok(None) => {}
                    Err(e) => tracing::warn!("meeting unavailable: {}", short_error(&e)),
                }
            });
        });
    }

    pub(super) fn load_chat_members(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.as_mut().set_chat_members_json(QString::from("[]"));
        if chat_id.is_empty() || chat_id.ends_with("@thread.tacv2") || chat_id.starts_with("48:") {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = retry_throttled(|| members_with_presence(&chat_id)).await;
            let _ = qt.queue(move |mut this| {
                if this.rust().current_chat_id.to_string() != chat_id {
                    return;
                }
                match result {
                    Ok(text) => this
                        .as_mut()
                        .set_chat_members_json(QString::from(text.as_str())),
                    Err(e) => tracing::warn!("chat members unavailable: {}", short_error(&e)),
                }
            });
        });
    }

    pub fn send_message(self: Pin<&mut Self>, text: &QString) {
        let body = text.to_string();
        let chat_id = self.rust().current_chat_id.to_string();
        if body.trim().is_empty() || chat_id.is_empty() {
            return;
        }
        self.enqueue(chat_id, api::outbox::plain_html(&body));
    }

    /// The conversation a message action applies to: where that message
    /// is shown, the open chat or a thread window's channel.
    pub(super) fn chat_of(&self, message_id: &str) -> String {
        let current = self.rust().current_chat_id.to_string();
        let timelines = server_timelines().lock().unwrap();
        let has = |key: &str| {
            timelines
                .get(key)
                .is_some_and(|t| t.iter().any(|m| m.id == message_id))
        };
        // (With nothing open, a message shown elsewhere, a Discover card's
        // post, is still found in its thread window.)
        if !current.is_empty() && has(&current) {
            return current;
        }
        self.rust()
            .thread_windows
            .iter()
            .find(|t| has(t))
            .map(|t| window_channel(t).to_string())
            .unwrap_or(current)
    }

    /// The messages shown for `chat` (JSON array): the open chat's, or
    /// those of the thread windows in that channel.
    pub(super) fn shown_json_of(&self, chat: &str) -> String {
        if chat == self.rust().current_chat_id.to_string() {
            return self.rust().messages_json.to_string();
        }
        let channel = chat.split(';').next().unwrap_or_default();
        let all: serde_json::Value =
            serde_json::from_str(&self.rust().thread_windows_json.to_string()).unwrap_or_default();
        let list: Vec<serde_json::Value> = all
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(k, _)| window_channel(k) == channel)
            .flat_map(|(_, v)| v.as_array().cloned().unwrap_or_default())
            .collect();
        serde_json::to_string(&list).unwrap_or_else(|_| "[]".into())
    }

    /// Something changed in `chat`: reload it where it shows (the open
    /// chat, and the thread windows of that channel).
    pub(super) fn reload_where(mut self: Pin<&mut Self>, chat: &str) {
        let channel = chat.split(';').next().unwrap_or_default().to_string();
        if self.rust().current_chat_id.to_string() == channel
            || self.rust().current_chat_id.to_string() == chat
        {
            self.as_mut().reload_messages();
        }
        let open: Vec<String> = self
            .rust()
            .thread_windows
            .iter()
            .filter(|t| window_channel(t) == channel.as_str())
            .cloned()
            .collect();
        for t in open {
            self.as_mut().reload_thread_window(t);
        }
    }

    pub fn open_thread_window(mut self: Pin<&mut Self>, channel_id: &QString, root_id: &QString) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !self.is_channel_conversation(&channel)
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        // (Counted: several views can show one post, e.g. Activity's post
        // view and its pop-out.)
        *self
            .as_mut()
            .rust_mut()
            .chat_window_refs
            .entry(thread.clone())
            .or_insert(0) += 1;
        if !self.rust().thread_windows.contains(&thread) {
            self.as_mut().rust_mut().thread_windows.push(thread.clone());
            // (Your scheduled replies wait at its end, TASK-0424.)
            self.as_mut().load_window_scheduled();
        }
        // Not loaded yet: the replies the channel's page brought (fresh
        // from this visit), else the thread as it was kept on disk, show
        // at once while it loads (TASK-0495).
        if !server_timelines().lock().unwrap().contains_key(&thread) {
            let from_channel = server_timelines()
                .lock()
                .unwrap()
                .get(&channel)
                .and_then(|t| loaded_thread(t, &root));
            let seed = from_channel.or_else(|| {
                let owner = my_mri().unwrap_or_default();
                crate::timeline_cache::load(&thread, &owner)
            });
            if let Some(t) = seed {
                server_timelines()
                    .lock()
                    .unwrap()
                    .entry(thread.clone())
                    .or_insert(t);
            }
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(thread);
    }

    pub fn close_thread_window(mut self: Pin<&mut Self>, channel_id: &QString, root_id: &QString) {
        let thread = format!("{};messageid={}", channel_id, root_id);
        // Another view still shows it: keep it loaded.
        let left = {
            let mut this = self.as_mut().rust_mut();
            let refs = this.chat_window_refs.entry(thread.clone()).or_insert(1);
            *refs = refs.saturating_sub(1);
            *refs
        };
        if left > 0 {
            return;
        }
        self.as_mut().rust_mut().chat_window_refs.remove(&thread);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != thread);
        server_timelines().lock().unwrap().remove(&thread);
        self.as_mut().refresh_thread_windows();
    }

    pub fn open_channel_window(mut self: Pin<&mut Self>, channel_id: &QString) {
        let channel = channel_id.to_string();
        if !channel.ends_with("@thread.tacv2") {
            return;
        }
        let key = format!("win:{channel}");
        if !self.rust().thread_windows.contains(&key) {
            self.as_mut().rust_mut().thread_windows.push(key.clone());
            self.as_mut().load_window_scheduled();
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(key);
    }

    pub fn open_chat_window(mut self: Pin<&mut Self>, chat_id: &QString) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        let key = format!("win:{chat}");
        *self
            .as_mut()
            .rust_mut()
            .chat_window_refs
            .entry(key.clone())
            .or_insert(0) += 1;
        if !self.rust().thread_windows.contains(&key) {
            self.as_mut().rust_mut().thread_windows.push(key.clone());
        }
        self.as_mut().refresh_thread_windows();
        self.as_mut().reload_thread_window(key);
    }

    pub fn close_chat_window(mut self: Pin<&mut Self>, chat_id: &QString) {
        let key = format!("win:{}", chat_id);
        // Another view still shows it (a meeting tab and a pop-out of the
        // same chat): keep it loaded.
        let left = {
            let mut this = self.as_mut().rust_mut();
            let refs = this.chat_window_refs.entry(key.clone()).or_insert(1);
            *refs = refs.saturating_sub(1);
            *refs
        };
        if left > 0 {
            return;
        }
        self.as_mut().rust_mut().chat_window_refs.remove(&key);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != key);
        server_timelines().lock().unwrap().remove(&key);
        self.as_mut().refresh_thread_windows();
    }

    pub fn send_chat_window_message(
        self: Pin<&mut Self>,
        chat_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        // The window's compose Loop component (set just before), which
        // goes even without text, as from the main window.
        let mut this = self;
        let loop_component = this.as_mut().rust_mut().next_loop.take();
        if html.trim().is_empty() && loop_component.is_none() {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = this.outgoing(
            &format!("win:{chat}"),
            chat.clone(),
            html,
            mentions,
            quote,
            String::new(),
        );
        o.loop_component = loop_component;
        this.submit_outgoing(o);
    }

    pub fn send_chat_window_files(
        self: Pin<&mut Self>,
        chat_id: &QString,
        paths: &QString,
        text: &QString,
    ) {
        let chat = chat_id.to_string();
        if !is_chat_id(&chat) {
            return;
        }
        self.send_files_in(chat.clone(), chat, paths, text, None);
    }

    pub fn close_channel_window(mut self: Pin<&mut Self>, channel_id: &QString) {
        let key = format!("win:{}", channel_id);
        self.as_mut()
            .rust_mut()
            .thread_windows
            .retain(|t| *t != key);
        server_timelines().lock().unwrap().remove(&key);
        self.as_mut().refresh_thread_windows();
    }

    pub fn send_channel_post(
        self: Pin<&mut Self>,
        channel_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        self.send_channel_post_as(channel_id, None, editor_html, media_json, quote_json);
    }

    /// A channel window's new post with a recorded clip (Teams' post
    /// compose ▸ Record video clip): the clip's card before the text, as
    /// the main window's (send_with_clip), with the recording referenced.
    pub fn send_channel_clip_post(
        self: Pin<&mut Self>,
        channel_id: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some(clip) = clip_message_html(&clip) else {
            return;
        };
        self.send_channel_post_as(channel_id, Some(clip), editor_html, media_json, quote_json);
    }

    pub(super) fn send_channel_post_as(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        clip: Option<(String, String)>,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let channel = channel_id.to_string();
        if !channel.ends_with("@thread.tacv2") {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        // A recorded clip's card goes first, as in the main window's post.
        let (html, clip_id) = match clip {
            Some((card, id)) => (card + &html, Some(id)),
            None => (html, None),
        };
        if html.trim().is_empty() {
            return;
        }
        if html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            core_status(QString::from(&teams_cli::i18n::tr_id(
                "Message is too large to send.",
                "messaging:k9etc63g",
            )));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> =
            serde_json::from_str(&quote_json.to_string()).ok();
        let mut o = self.outgoing(
            &format!("win:{channel}"),
            channel.clone(),
            html,
            mentions,
            quote,
            String::new(),
        );
        // (The clip's recording, as Teams lists it with the message.)
        o.ams_references.extend(clip_id);
        self.as_mut().apply_next_post(&mut o);
        self.submit_outgoing(o);
    }

    /// Load a thread window's post and replies again.
    pub(super) fn reload_thread_window(self: Pin<&mut Self>, thread: String) {
        // (A posts channel's thread, and the channel in a window of its
        // own, keep their tombstones; a threads channel's thread is shown
        // as a chat, which doesn't.)
        let channel = window_channel(&thread);
        let tombstones = (is_post_thread(&thread) || channel == window_conversation(&thread))
            && channel_keeps_tombstones(channel, self.channel_is_threads(channel));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = load_thread(&thread, tombstones).await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().refresh_thread_windows(),
                Err(e) => tracing::warn!("thread not loaded: {}", short_error(&e)),
            });
        });
    }

    fn is_channel_conversation(&self, id: &str) -> bool {
        chat_logic::is_channel_conversation(id, || {
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default()
        })
    }

    /// Whether a channel is in the threads layout (Conversational), as
    /// the chat service or the teams list has it.
    pub(super) fn channel_is_threads(&self, channel: &str) -> bool {
        if let Some(layout) = self.rust().channel_layouts.get(channel) {
            return layout == "Conversational";
        }
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        teams
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|t| t["channels"].as_array().into_iter().flatten())
            .any(|c| {
                c["id"].as_str() == Some(channel) && c["layout"].as_str() == Some("Conversational")
            })
    }

    /// thread_windows_json from the loaded threads and what is being sent.
    pub(super) fn refresh_thread_windows(mut self: Pin<&mut Self>) {
        // What's on screen keeps its timeline (keep_timeline).
        {
            let mut shown = shown_timelines().lock().unwrap();
            shown.clear();
            shown.extend(self.rust().thread_windows.iter().cloned());
            shown.insert(self.rust().current_chat_id.to_string());
        }
        let mut all = serde_json::Map::new();
        for thread in self.rust().thread_windows.clone() {
            let timeline = server_timelines()
                .lock()
                .unwrap()
                .get(&thread)
                .cloned()
                .unwrap_or_default();
            let shown = with_thread_lies(&thread, timeline);
            all.insert(thread, serde_json::to_value(&shown).unwrap_or_default());
        }
        let json = serde_json::Value::Object(all).to_string();
        if self.rust().thread_windows_json.to_string() != json {
            self.as_mut()
                .set_thread_windows_json(QString::from(json.as_str()));
        }
    }

    pub fn send_thread_reply(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        // The link preview and app card set for this reply, kept with it:
        // another send could change them while its pictures upload.
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: quote_json.to_string(),
            also_channel,
            url_preview: self.rust().next_url_preview.clone(),
            url_preview_on_send: self.rust().next_url_preview_on_send,
            app_card: self.rust().next_app_card.clone(),
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: None,
        };
        self.send_thread_reply_with(reply, media);
    }

    /// A reply with its box's delivery option, Loop component and
    /// scheduled time (set with setNextImportance, setNextLoop and
    /// setNextSchedule just before): they go with this reply only.
    pub(super) fn send_thread_reply_with(
        mut self: Pin<&mut Self>,
        mut reply: ThreadReply,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        reply.importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        reply.loop_component = self.as_mut().rust_mut().next_loop.take();
        reply.schedule_ms = self.as_mut().rust_mut().next_schedule_ms.take();
        self.send_thread_reply_as(reply, media);
    }

    /// A reply with a recorded video clip (Teams' reply compose ▸ Record
    /// video clip): the clip's card, then the text, as a chat's clip
    /// message, in the post's thread.
    pub fn send_thread_clip(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        clip_json: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
        also_channel: bool,
    ) {
        let clip: serde_json::Value =
            serde_json::from_str(&clip_json.to_string()).unwrap_or_default();
        let Some((html, id)) = clip_message_html(&clip) else {
            return;
        };
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let reply = ThreadReply {
            channel: channel_id.to_string(),
            root: root_id.to_string(),
            html: editor_html.to_string(),
            quote: quote_json.to_string(),
            also_channel,
            url_preview: None,
            url_preview_on_send: false,
            app_card: None,
            importance: String::new(),
            loop_component: None,
            schedule_ms: None,
            clip: Some((html, id)),
        };
        self.send_thread_reply_with(reply, media);
    }

    pub(super) fn send_thread_reply_as(
        mut self: Pin<&mut Self>,
        reply: ThreadReply,
        media: Vec<api::messages::ComposeMedia>,
    ) {
        let (channel, root) = (reply.channel.clone(), reply.root.clone());
        if !self.is_channel_conversation(&channel)
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        // Pasted pictures and captioned stickers go to the media store first.
        let waiting = reply.clone();
        if self.as_mut().upload_compose_pictures(
            channel.clone(),
            media.clone(),
            move |this, media| this.send_thread_reply_as(waiting, media),
        ) {
            return;
        }
        let (html, mentions) = api::messages::teams_html_with_media(&reply.html, &media);
        // A recorded clip's card goes first, as in a chat's clip message.
        let html = match &reply.clip {
            Some((clip, _)) => clip.clone() + &html,
            None => html,
        };
        // (An app's card or a Loop component goes even with no text.)
        if html.trim().is_empty() && reply.app_card.is_none() && reply.loop_component.is_none() {
            return;
        }
        if html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            // Teams' words for each.
            let text = if reply.schedule_ms.is_some() {
                tr("Failed to schedule. Message too large.")
            } else {
                teams_cli::i18n::tr_id("Message is too large to send.", "messaging:k9etc63g")
            };
            core_status(QString::from(text));
            return;
        }
        if reply
            .schedule_ms
            .is_some_and(|ms| ms <= teams_cli::clock::now_ms())
        {
            core_status(QString::from(tr(
                "This message was scheduled for a time in the past.",
            )));
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        let quote: Option<api::messages::Quote> = serde_json::from_str(&reply.quote).ok();
        let thread = format!("{channel};messageid={root}");
        let mut o = self.outgoing(
            &thread,
            thread.clone(),
            html,
            mentions,
            quote,
            reply.importance,
        );
        o.shared_in_main = reply.also_channel;
        o.loop_component = reply.loop_component;
        o.url_preview_on_send = reply.url_preview_on_send && reply.app_card.is_none();
        o.url_preview = reply.url_preview;
        o.app_card = reply
            .app_card
            .map(|c| (c, api::link_unfurl::new_card_client_id()));
        // (Its pasted pictures, as Teams lists them; a clip's recording.)
        o.ams_references = std::mem::take(&mut self.as_mut().rust_mut().next_ams_refs);
        o.blur_hash = std::mem::take(&mut self.as_mut().rust_mut().next_blur_hash);
        if let Some((_, id)) = reply.clip {
            o.ams_references.push(id);
        }
        // Schedule message: Teams' drafts, in the post's thread.
        if let Some(ms) = reply.schedule_ms {
            self.schedule_outgoing(o, ms);
            return;
        }
        let _rt = runtime().enter();
        outbox().submit(o);
    }

    pub fn send_reply(self: Pin<&mut Self>, root_id: &QString, text: &QString) {
        let (root, body) = (root_id.to_string(), text.to_string());
        let channel = self.rust().current_chat_id.to_string();
        // Replies go to "<channel>;messageid=<post>"; post ids are digits.
        if body.trim().is_empty()
            || !self.is_channel_conversation(&channel)
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        self.enqueue(
            format!("{channel};messageid={root}"),
            api::outbox::plain_html(&body),
        );
    }

    /// Send as Teams does: the message shows at once (Sending) and goes
    /// through the outbox, which retries and queues it as Teams' send
    /// pipeline does (docs/spec/send-pipeline.md).
    pub(super) fn enqueue(self: Pin<&mut Self>, conversation: String, content: String) {
        self.enqueue_with(conversation, content, String::new())
    }

    pub(super) fn enqueue_with(
        mut self: Pin<&mut Self>,
        conversation: String,
        content: String,
        mentions: String,
    ) {
        let schedule = self.as_mut().rust_mut().next_schedule_ms.take();
        if content.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE {
            // Teams' words for each.
            let text = if schedule.is_some() {
                tr("Failed to schedule. Message too large.")
            } else {
                teams_cli::i18n::tr_id("Message is too large to send.", "messaging:k9etc63g")
            };
            core_status(QString::from(text));
            return;
        }
        if schedule.is_some_and(|ms| ms <= teams_cli::clock::now_ms()) {
            core_status(QString::from(tr(
                "This message was scheduled for a time in the past.",
            )));
            return;
        }
        let chat_id = self.rust().current_chat_id.to_string();
        let quote = self.as_mut().rust_mut().reply_quote.take();
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        let mut o = self.outgoing(&chat_id, conversation, content, mentions, quote, importance);
        o.ams_references = std::mem::take(&mut self.as_mut().rust_mut().next_ams_refs);
        o.blur_hash = std::mem::take(&mut self.as_mut().rust_mut().next_blur_hash);
        // The compose Loop component goes with this message only.
        o.loop_component = self.as_mut().rust_mut().next_loop.take();
        self.as_mut().apply_next_post(&mut o);
        // Sent: the draft for this chat is done.
        self.as_mut()
            .set_draft(&QString::from(chat_id.as_str()), &QString::default());
        match schedule {
            Some(ms) => self.schedule_outgoing(o, ms),
            None => self.submit_outgoing(o),
        }
    }

    /// A message to send: its arrival placed after the newest message of
    /// `timeline` (the conversation shown), sent or still being sent.
    pub(super) fn outgoing(
        &self,
        timeline: &str,
        conversation: String,
        content: String,
        mentions: String,
        quote: Option<api::messages::Quote>,
        importance: String,
    ) -> api::outbox::Outgoing {
        let chat_id = timeline.to_string();
        let content = match &quote {
            Some(q) => format!("{}{}", api::messages::quote_html(q), content),
            None => content,
        };
        let now = teams_cli::clock::now_ms();
        // The newest message in the chat, sent or still being sent.
        let last_server = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|t| t.iter().filter_map(|m| m.id.parse::<i64>().ok()).max());
        let last_lie = outbox()
            .for_conversation(&chat_id)
            .iter()
            .map(|o| o.arrival_ms)
            .max();
        let last = last_server.max(last_lie);
        api::outbox::Outgoing {
            conversation_id: conversation,
            client_message_id: api::outbox::new_client_message_id(),
            content,
            display_name: core_user_name(),
            sender_mri: my_mri().unwrap_or_default(),
            compose_time: teams_cli::clock::now_iso_ms(),
            arrival_ms: api::outbox::lie_arrival(now, last),
            created_ms: now,
            state: api::outbox::SendState::Sending,
            pipeline_status: None,
            failures: 0,
            queued: true,
            server_id: None,
            quote,
            importance,
            mentions,
            subject: String::new(),
            title: String::new(),
            banner_theme: None,
            banner_image: None,
            shared_in_main: false,
            threads_layout: false,
            ams_references: Vec::new(),
            blur_hash: Vec::new(),
            // Compose sets it before each send (none when it has none).
            url_preview: self.rust().next_url_preview.clone(),
            url_preview_on_send: self.rust().next_url_preview_on_send
                && self.rust().next_app_card.is_none(),
            app_card: self
                .rust()
                .next_app_card
                .clone()
                .map(|c| (c, api::link_unfurl::new_card_client_id())),
            bot_message_back: false,
            loop_component: None,
            reply_permission: String::new(),
            cross_post_channels: Vec::new(),
        }
    }

    pub fn copy_message_link(&self, message_json: &QString, place_json: &QString) {
        let m: serde_json::Value =
            serde_json::from_str(&message_json.to_string()).unwrap_or_default();
        let place: serde_json::Value =
            serde_json::from_str(&place_json.to_string()).unwrap_or_default();
        let field = |v: &serde_json::Value, k: &str| {
            QString::from(v.get(k).and_then(|x| x.as_str()).unwrap_or_default())
        };
        let (message_id, sender, text, root_id) = (
            field(&m, "id"),
            field(&m, "sender"),
            field(&m, "text"),
            field(&m, "root_id"),
        );
        let (team_id, team_name, channel_name) = (
            field(&place, "team_id"),
            field(&place, "team_name"),
            field(&place, "channel_name"),
        );
        // The message's conversation: the open one, unless the view names
        // its own (Discover's cards are posts of other channels).
        let named = field(&place, "conversation").to_string();
        let conv = if named.is_empty() {
            self.current_chat_id.to_string()
        } else {
            named
        };
        let id = message_id.to_string();
        let channel = conv.ends_with("@thread.tacv2");
        let (url, label) = if channel {
            let tenant = teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default();
            let root = root_id.to_string();
            let parent = if root.is_empty() { id.clone() } else { root };
            let created: i64 = id.parse().unwrap_or(0);
            (
                api::msgactions::channel_message_link(
                    &conv,
                    &id,
                    &parent,
                    &tenant,
                    &team_id.to_string(),
                    &team_name.to_string(),
                    &channel_name.to_string(),
                    created,
                    false,
                    false,
                ),
                api::msgactions::copy_link_text(
                    &sender.to_string(),
                    &text.to_string(),
                    Some(&channel_name.to_string()),
                ),
            )
        } else {
            let oid = core_get(|b| b.user_oid().to_string());
            (
                api::msgactions::chat_message_link(&conv, &id, None, &oid),
                api::msgactions::copy_link_text(&sender.to_string(), &text.to_string(), None),
            )
        };
        let html = api::msgactions::copy_link_html(&url, &label, channel);
        let (Ok(url), Ok(html)) = (std::ffi::CString::new(url), std::ffi::CString::new(html))
        else {
            return;
        };
        // SAFETY: two NUL-terminated strings, copied by Qt before returning.
        unsafe { ost_set_clipboard(url.as_ptr(), html.as_ptr()) };
    }

    pub fn copy_chat_link(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.clone();
        let name = self.rust().current_chat_name.clone();
        self.copy_link_of_chat(&chat_id, &name);
    }

    pub fn copy_link_of_chat(self: Pin<&mut Self>, chat_id: &QString, chat_name: &QString) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let url = api::msgactions::chat_link(&chat_id);
        let name = chat_name.to_string();
        let html = format!(
            "<a href=\"{}\">{}</a>",
            url.replace('"', "&quot;"),
            name.replace('&', "&amp;").replace('<', "&lt;")
        );
        if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
            // SAFETY: two NUL-terminated strings, copied by Qt before returning.
            unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
            core_toast(&tr("Copied to clipboard"), "success");
        }
    }

    pub fn custom_emoji_send_url(&self, document_id: &QString) -> QString {
        let base = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.get_region_gtms())
            .and_then(|g| {
                g.get("amsV2")
                    .and_then(|v| v.as_str())
                    .map(|u| u.trim_end_matches('/').to_string())
            })
            .unwrap_or_else(|| "https://us-prod.asyncgw.teams.microsoft.com".into());
        QString::from(
            api::custom_emoji::picture_url(&base, &document_id.to_string(), true).as_str(),
        )
    }

    pub fn load_custom_emoji(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let list = api::custom_emoji::list(&client).await?;
                // Creators by name, for "Created by … on …".
                let mut out = Vec::new();
                for e in list {
                    // `creator` may be "{prefix}_{oid without dashes}" (unconfirmed);
                    // Graph takes the plain oid or MRI forms.
                    let name = if e.creator.is_empty() { String::new() } else {
                        api::user_display_name(&client, &e.creator).await.unwrap_or_default()
                    };
                    out.push(json!({"id": e.id, "shortcut": e.shortcut, "document_id": e.document_id, "creator": e.creator, "created_on": e.created_on, "creator_name": name}));
                }
                // What the policy allows (Teams: create on unless off,
                // delete off unless on).
                let policy = api::custom_emoji::messaging_policy(&client).await.unwrap_or_default();
                let can_add = api::custom_emoji::find_bool(&policy, "createCustomEmojis").unwrap_or(true);
                let can_delete = api::custom_emoji::find_bool(&policy, "deleteCustomEmojis").unwrap_or(false);
                anyhow::Ok((out, can_add, can_delete))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((list, can_add, can_delete)) => {
                    this.as_mut().set_custom_emoji_can_add(can_add);
                    this.as_mut().set_custom_emoji_can_delete(can_delete);
                    this.as_mut()
                        .set_custom_emoji_json(QString::from(json!(list).to_string().as_str()))
                }
                Err(e) => tracing::warn!("custom emoji unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn add_custom_emoji(mut self: Pin<&mut Self>, name: &QString, path: &QString) {
        let name = name.to_string().trim().to_string();
        let path = crate::link_gate::file_url_to_path_string(&path.to_string());
        if !api::custom_emoji::valid_name(&name) {
            return;
        }
        self.as_mut()
            .set_custom_emoji_result(QString::from("adding"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let bytes = std::fs::read(&path)
                    .map_err(|e| api::custom_emoji::AddError::Other(e.to_string()))?;
                let client = TeamsClient::new()
                    .await
                    .map_err(|e| api::custom_emoji::AddError::Other(format!("{e:#}")))?;
                api::custom_emoji::add(&client, &name, bytes).await
            }
            .await;
            let outcome = match &result {
                Ok(_) => "ok".to_string(),
                Err(api::custom_emoji::AddError::AlreadyPresent) => "duplicate".into(),
                Err(api::custom_emoji::AddError::MaxLimitReached(n)) => format!("limit:{n}"),
                Err(e) => {
                    tracing::warn!("custom emoji not added: {e:?}");
                    "error".into()
                }
            };
            let _ = qt.queue(move |mut this| {
                if outcome == "ok" {
                    core_toast(&tr("%1 was added").replace("%1", &name), "success");
                    this.as_mut().load_custom_emoji();
                }
                this.as_mut()
                    .set_custom_emoji_result(QString::from(outcome.as_str()));
            });
        });
    }

    pub fn delete_custom_emoji(self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        let Some(e) = api::custom_emoji::CustomEmoji::from_id(&id) else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::custom_emoji::delete(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    core_toast(
                        &tr("%1 deleted for your organization.").replace("%1", &e.shortcut),
                        "success",
                    );
                    this.as_mut().load_custom_emoji();
                }
                Err(err) => {
                    tracing::warn!("custom emoji not deleted: {}", short_error(&err));
                    core_toast(&tr("Unable to delete. Please try again."), "error");
                }
            });
        });
    }

    pub fn search_gifs(self: Pin<&mut Self>, query: &QString) {
        static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
        let query = query.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Teams' default GIPHY rating ("Moderate" → g), in the UI's language.
                api::funstuff::search_raw(
                    &client,
                    api::funstuff::FunKind::Gifs,
                    &query,
                    "g",
                    "en-us",
                )
                .await
            }
            .await;
            let json = match result {
                Ok(v) => json!({ "query": query, "items": api::funstuff::items(&v) }),
                Err(e) => json!({ "query": query, "items": [], "error": short_error(&e) }),
            };
            let _ = qt.queue(move |mut this| {
                // Only the newest search counts (typing fires several).
                if GENERATION.load(Ordering::SeqCst) == generation {
                    this.as_mut()
                        .set_fun_results_json(QString::from(json.to_string().as_str()));
                }
            });
        });
    }

    pub fn set_chat_unread(mut self: Pin<&mut Self>, chat_id: &QString, unread: bool) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let changed = if unread {
            self.as_mut().rust_mut().unread.insert(chat_id.clone())
        } else {
            self.as_mut().rust_mut().unread.remove(&chat_id)
        };
        if changed {
            self.as_mut().publish_chats();
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                if unread {
                    api::messages::mark_chat_unread_from_latest(&client, &chat_id).await
                } else {
                    api::messages::mark_chat_read_to_latest(&client, &chat_id).await
                }
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("mark read/unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn add_chat_members(self: Pin<&mut Self>, mris_json: &QString, days: i32) {
        let chat_id = self.rust().current_chat_id.to_string();
        let mris: Vec<String> = serde_json::from_str(&mris_json.to_string()).unwrap_or_default();
        if chat_id.is_empty() || mris.is_empty() {
            return;
        }
        let history = match days {
            d if d < 0 => api::msgactions::SharedHistory::None,
            0 => api::msgactions::SharedHistory::All,
            d => api::msgactions::SharedHistory::Days(d as u32),
        };
        core_status(QString::from(tr("Adding people…")));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::add_chat_members(&client, &chat_id, &mris, history).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    core_status(QString::from(""));
                    this.as_mut().load_chat_members();
                    // Its picture shows its members.
                    with_core(|b| b.forget_photos(&format!("chat:{chat_id}")));
                }
                Err(e) => {
                    tracing::warn!("add chat members: {}", short_error(&e));
                    core_status(QString::from(
                        tr("We couldn't add one or more people to the chat").as_str(),
                    ))
                }
            });
        });
    }

    pub fn remove_chat_member(self: Pin<&mut Self>, mri: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let mri = mri.to_string();
        if chat_id.is_empty() || mri.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::remove_chat_member(&client, &chat_id, &mri).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => {
                    this.as_mut().load_chat_members();
                    with_core(|b| b.forget_photos(&format!("chat:{chat_id}")));
                }
                Err(e) => {
                    tracing::warn!("remove chat member: {}", short_error(&e));
                    core_status(QString::from(
                        tr("We couldn't remove one or more people from the chat").as_str(),
                    ))
                }
            });
        });
    }

    pub fn set_chat_muted(mut self: Pin<&mut Self>, chat_id: &QString, muted: bool) {
        let chat_id = chat_id.to_string();
        if chat_id.is_empty() || chat_id.starts_with("48:") {
            return;
        }
        // Show it at once, as Teams does; the reload confirms or undoes it.
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(chat_id.as_str()))
        {
            c["muted"] = json!(muted);
        }
        self.as_mut().publish_chats();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_muted(&client, &chat_id, muted).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    core_status(QString::from(short_error(e).as_str()));
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn set_meeting_topic(self: Pin<&mut Self>, thread_id: &QString, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let thread = thread_id.to_string();
        if topic.is_empty() || topic.chars().count() > 250 || thread.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_topic(&client, &thread, &topic).await
            }
            .await;
            match result {
                Ok(()) => {
                    let _ = qt.queue(|mut this| this.as_mut().reload_chats());
                }
                Err(e) => tracing::warn!("meeting title: {}", short_error(&e)),
            }
        });
    }

    pub fn answer_chat_request(
        self: Pin<&mut Self>,
        chat_id: &QString,
        mri: &QString,
        action: &QString,
    ) {
        let (chat_id, mri, action) = (chat_id.to_string(), mri.to_string(), action.to_string());
        let answer = match action.as_str() {
            "accept" => api::msgactions::RequestAnswer::Accept,
            "block" => api::msgactions::RequestAnswer::Block,
            _ => return,
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::answer_chat_request(&client, &chat_id, &mri, answer).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                let ok = result.is_ok();
                if ok {
                    remember_request_answer(
                        &chat_id,
                        if action == "block" {
                            "Blocked"
                        } else {
                            "Accepted"
                        },
                    );
                }
                if let Err(e) = &result {
                    tracing::warn!("chat request {action}: {}", short_error(e));
                    core_status(QString::from(short_error(e).as_str()));
                } else if let Some(c) = this
                    .as_mut()
                    .rust_mut()
                    .chats
                    .iter_mut()
                    .find(|c| c["id"].as_str() == Some(chat_id.as_str()))
                {
                    // Shown at once; the reload confirms it.
                    c["request"] = json!(false);
                    c["requestListed"] = json!(false);
                    if action == "block" {
                        c["hidden"] = json!(true);
                    }
                }
                if ok {
                    this.as_mut().publish_chats();
                }
                this.as_mut().chat_request_answered(
                    QString::from(chat_id.as_str()),
                    QString::from(action.as_str()),
                    ok,
                );
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn rename_chat(mut self: Pin<&mut Self>, topic: &QString) {
        let topic = topic.to_string().trim().to_string();
        let chat_id = self.rust().current_chat_id.to_string();
        if topic.is_empty()
            || topic.chars().count() > 250
            || topic.contains(':')
            || chat_id.is_empty()
        {
            return;
        }
        self.as_mut()
            .set_current_chat_name(QString::from(topic.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_topic(&client, &chat_id, &topic).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_chats(),
                Err(e) => core_status(QString::from(short_error(&e).as_str())),
            });
        });
    }

    /// Change a flag on a message in the open chat's last timeline, then
    /// redraw.
    pub(super) fn update_shown(
        self: Pin<&mut Self>,
        message_id: &str,
        f: impl Fn(&mut api::messages::MessageView),
    ) {
        let chat_id = self.chat_of(message_id);
        self.update_shown_in(&chat_id, message_id, f);
    }

    /// [`Self::update_shown`] in a given conversation (one that may no
    /// longer be open).
    pub(super) fn update_shown_in(
        mut self: Pin<&mut Self>,
        chat_id: &str,
        message_id: &str,
        f: impl Fn(&mut api::messages::MessageView),
    ) {
        let chat_id = chat_id.to_string();
        let channel = chat_id.split(';').next().unwrap_or_default().to_string();
        for (key, t) in server_timelines().lock().unwrap().iter_mut() {
            if *key == chat_id || window_channel(key) == channel.as_str() {
                for m in t.iter_mut().filter(|m| m.id == message_id) {
                    f(m);
                }
            }
        }
        self.as_mut().refresh_lies();
    }

    pub fn set_message_saved(mut self: Pin<&mut Self>, message_id: &QString, save: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        // Teams flips the label at once and puts it back if the save fails.
        self.as_mut().update_shown(&id, |m| m.saved = save);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_saved(&client, &chat_id, "", &id, save).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("save failed: {}", short_error(&e));
                let _ = qt.queue(move |mut this| {
                    this.as_mut().update_shown(&id, |m| m.saved = !save);
                    let msg = if save {
                        tr("Your item couldn't be saved")
                    } else {
                        tr("Your item couldn't be unsaved")
                    };
                    core_status(QString::from(msg));
                });
            }
        });
    }

    pub fn mark_message_unread(
        mut self: Pin<&mut Self>,
        message_id: &QString,
        client_message_id: &QString,
    ) {
        let (chat_id, id, cmid) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
            client_message_id.to_string(),
        );
        let Ok(arrival) = id.parse::<i64>() else {
            return;
        };
        // The chat shows as unread in the list (Teams' bookmark).
        if self.as_mut().rust_mut().unread.insert(chat_id.clone()) {
            self.as_mut().publish_chats();
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::mark_unread(&client, &chat_id, arrival, &cmid).await
            }
            .await;
            if let Err(e) = result {
                tracing::warn!("mark as unread failed: {}", short_error(&e));
            }
        });
    }

    pub fn set_message_pinned(mut self: Pin<&mut Self>, message_id: &QString, pin: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        self.as_mut().update_shown(&id, |m| m.pinned = pin);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_pinned(&client, &chat_id, &id, pin).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(order) => {
                    // The pins kept are the open chat's.
                    if this.rust().current_chat_id.to_string() == chat_id {
                        *pinned_order().lock().unwrap() = (chat_id.clone(), order);
                    }
                    this.as_mut().reload_where(&chat_id);
                }
                Err(e) => {
                    tracing::warn!("pin failed: {}", short_error(&e));
                    this.as_mut().update_shown(&id, |m| m.pinned = !pin);
                    let msg = if pin {
                        tr("Couldn't pin message")
                    } else {
                        tr("Couldn't unpin message")
                    };
                    core_status(QString::from(msg));
                }
            });
        });
    }

    pub fn load_message_readers(self: Pin<&mut Self>, message_id: &QString) {
        let (chat_id, id) = (
            self.rust().current_chat_id.to_string(),
            message_id.to_string(),
        );
        let Ok(arrival) = id.parse::<u64>() else {
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let (mris, total) = api::msgactions::readers(&client, &chat_id, arrival).await?;
                let mut readers = Vec::new();
                for mri in mris {
                    let name = api::messages::person_name(&client, &mri)
                        .await
                        .unwrap_or_else(|| tr("Unknown user"));
                    readers.push(json!({ "mri": mri, "name": name }));
                }
                anyhow::Ok(json!({ "message_id": id, "total": total, "readers": readers }))
            }
            .await;
            match result {
                Ok(v) => {
                    let text = v.to_string();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_message_readers_json(QString::from(text.as_str()))
                    });
                }
                Err(e) => tracing::warn!("read receipts unavailable: {}", short_error(&e)),
            }
        });
    }

    pub fn forward_message(
        self: Pin<&mut Self>,
        message_id: &QString,
        targets_json: &QString,
        note: &QString,
    ) {
        let ids = vec![message_id.to_string()];
        self.forward_ids(ids, targets_json, note);
    }

    pub fn forward_messages(
        self: Pin<&mut Self>,
        ids_json: &QString,
        targets_json: &QString,
        note: &QString,
    ) {
        let mut ids: Vec<String> = serde_json::from_str(&ids_json.to_string()).unwrap_or_default();
        // Teams sends the selection in message order.
        ids.sort_by_key(|i| i.parse::<u64>().unwrap_or(0));
        ids.dedup();
        if ids.is_empty() {
            return;
        }
        self.forward_ids(ids, targets_json, note);
    }

    pub(super) fn forward_ids(
        self: Pin<&mut Self>,
        ids: Vec<String>,
        targets_json: &QString,
        note: &QString,
    ) {
        let source = window_channel(&self.chat_of(&ids[0])).to_string();
        let note = note.to_string();
        let targets: Vec<serde_json::Value> =
            serde_json::from_str(&targets_json.to_string()).unwrap_or_default();
        let group_chats = group_chat_ids(&self.rust().chats_json.to_string());
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let target = picked_conversation(&client, &targets, &group_chats).await?;
                let note_html = if note.trim().is_empty() {
                    String::new()
                } else {
                    api::outbox::plain_html(&note)
                };
                api::msgactions::forward(&client, &source, &ids, &target, &note_html).await
            }
            .await;
            let _ = qt.queue(move |_| match result {
                Ok(_) => core_toast(&tr("Message forwarded"), "success"),
                Err(e) => {
                    tracing::warn!("forward failed: {}", short_error(&e));
                    core_toast(&tr("Failed to forward"), "error");
                }
            });
        });
    }

    pub fn report_message(mut self: Pin<&mut Self>, message_id: &QString, comment: &QString) {
        let (chat_id, id, comment) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
            comment.to_string(),
        );
        self.as_mut().set_report_result(QString::from("sending"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::report_security(&client, &chat_id, &id, &comment).await
            }
            .await;
            if let Err(e) = &result {
                tracing::warn!("report failed: {}", short_error(e));
            }
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .set_report_result(QString::from(if result.is_ok() { "ok" } else { "error" }))
            });
        });
    }

    pub fn report_meeting_chat(
        self: Pin<&mut Self>,
        thread: &QString,
        ical_uid: &QString,
        comment: &QString,
        reported_json: &QString,
    ) {
        CALL.with(|call| {
            call.send_meeting_report(
                thread.to_string(),
                Some(ical_uid.to_string()),
                comment.to_string(),
                reported_json.to_string(),
            )
        });
    }

    pub fn editor_set_text(self: Pin<&mut Self>, doc: &QString, text: &QString) {
        editor().set_text(&doc.to_string(), &text.to_string());
    }

    pub fn editor_close(self: Pin<&mut Self>, doc: &QString) {
        editor().close(&doc.to_string());
    }

    pub fn compose_copilot_rewrite(
        self: Pin<&mut Self>,
        request: &QString,
        rewrite_json: &QString,
    ) {
        if !teams_cli::policy::current().copilot_allowed() {
            return;
        }
        let request = request.to_string();
        let mut r: api::compose_copilot::Rewrite =
            serde_json::from_str(&rewrite_json.to_string()).unwrap_or_default();
        if r.tenant_id.is_empty() {
            r.tenant_id = TENANT_ID.get().cloned().unwrap_or_default();
        }
        compose_copilot().rewrite(&request, r);
    }

    pub fn editor_add_word(self: Pin<&mut Self>, word: &QString) {
        editor().add_to_dictionary(&word.to_string());
    }

    pub fn editor_ignore_word(self: Pin<&mut Self>, word: &QString) {
        editor().ignore_all(&word.to_string());
    }

    pub fn translate_message(mut self: Pin<&mut Self>, message_id: &QString, on: bool) {
        let (chat_id, id) = (
            self.chat_of(&message_id.to_string()),
            message_id.to_string(),
        );
        let key = (chat_id.clone(), id.clone());
        // See original only hides the translation; Translate re-shows a
        // cached one (Teams' TranslationJob).
        {
            let mut t = translations().lock().unwrap();
            if let Some(entry) = t.get_mut(&key) {
                entry.1 = on;
                drop(t);
                self.as_mut().refresh_lies();
                return;
            }
        }
        if !on {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                // Into "Translate messages into this language".
                let lang = translation_settings().target;
                api::msgactions::translate(&client, &chat_id, &id, &lang).await
            }
            .await;
            // Done shows the translation; a failure shows Teams' "Failed to
            // translate" by the time; "not needed" changes nothing.
            let tr = match result {
                Ok(tr) => tr,
                Err(e) => {
                    tracing::warn!("translation failed: {}", short_error(&e));
                    api::msgactions::Translation {
                        status: "UnknownError".into(),
                        ..Default::default()
                    }
                }
            };
            let _ = qt.queue(move |mut this| {
                if tr.status != "TranslationNotNeeded" {
                    translations().lock().unwrap().insert(key, (tr, true));
                    this.as_mut().refresh_lies();
                }
            });
        });
    }

    pub fn set_next_importance(mut self: Pin<&mut Self>, importance: &QString) {
        let v = importance.to_string();
        self.as_mut().rust_mut().next_importance = chat_logic::delivery_option(&v);
    }

    pub fn set_next_post(mut self: Pin<&mut Self>, post_json: &QString) {
        self.as_mut().rust_mut().next_post = NextPost::from_json(&post_json.to_string());
    }

    /// Put the post composer's fields on a new channel post.
    pub(super) fn apply_next_post(mut self: Pin<&mut Self>, o: &mut api::outbox::Outgoing) {
        let Some(p) = self.as_mut().rust_mut().next_post.take() else {
            return;
        };
        if !self.is_channel_conversation(&o.conversation_id)
            || o.conversation_id.contains(";messageid=")
        {
            return;
        }
        o.subject = p.subject.trim().chars().take(250).collect();
        o.threads_layout = p.threads;
        if !p.threads {
            o.reply_permission = p.reply_permission;
            o.cross_post_channels = p
                .cross_post
                .into_iter()
                .filter(|c| *c != o.conversation_id)
                .collect();
        }
        if !p.threads && !p.theme.is_empty() && p.theme.parse::<u8>().is_ok_and(|t| t < 12) {
            o.title = p.title.trim().chars().take(44).collect();
            o.banner_theme = Some(p.theme);
            if !p.image.is_empty() {
                o.banner_image = Some(api::outbox::BannerImage {
                    path: p.image,
                    width: p.image_w,
                    height: p.image_h,
                    ..Default::default()
                });
            }
        }
    }

    /// Send `o`: an announcement's picture goes to AMS first (readable in
    /// the channel), as Teams uploads it before posting.
    pub(super) fn submit_outgoing(self: Pin<&mut Self>, mut o: api::outbox::Outgoing) {
        let Some(img) = o.banner_image.clone().filter(|i| i.id.is_empty()) else {
            let _rt = runtime().enter();
            outbox().submit(o);
            return;
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let base = client.ams_url().context("No media store address")?;
                let bytes = std::fs::read(&img.path).context("Reading the banner picture")?;
                let id = client
                    .ams_upload_image(&o.conversation_id, bytes, "image.png")
                    .await?;
                anyhow::Ok((format!("{base}/v1/objects/{id}/views/imgpsh_fullsize"), id))
            }
            .await;
            let _ = qt.queue(move |_| match result {
                Ok((src, id)) => {
                    if let Some(i) = o.banner_image.as_mut() {
                        i.src = src;
                        i.id = id;
                    }
                    let _rt = runtime().enter();
                    outbox().submit(o);
                }
                Err(e) => core_status(QString::from(
                    tr("Couldn't upload the picture: %1")
                        .replace("%1", &short_error(&e))
                        .as_str(),
                )),
            });
        });
    }

    pub fn set_reply_quote(mut self: Pin<&mut Self>, quote_json: &QString) {
        self.as_mut().rust_mut().reply_quote = serde_json::from_str(&quote_json.to_string()).ok();
    }

    /// Redraw the open chat's messages being sent over its last timeline.
    pub(super) fn refresh_lies(mut self: Pin<&mut Self>) {
        self.as_mut().refresh_thread_windows();
        self.publish_open_timeline();
    }

    /// Retry a failed message (Teams: same clientmessageid, sent again).
    pub fn retry_failed_message(self: Pin<&mut Self>, client_message_id: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let last = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|t| t.iter().filter_map(|m| m.id.parse::<i64>().ok()).max());
        let _rt = runtime().enter();
        outbox().retry(&client_message_id.to_string(), last);
    }

    /// Delete a failed message (Teams: local only).
    pub fn delete_failed_message(self: Pin<&mut Self>, client_message_id: &QString) {
        outbox().delete(&client_message_id.to_string());
    }

    /// Scrolled to the top: load the page before (Teams pages back with the
    /// syncState of the page's backwardLink), then show the merged timeline.
    pub fn load_older_messages(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        let token = older_pages()
            .lock()
            .unwrap()
            .get(&chat_id)
            .and_then(|e| e.1.clone());
        let Some(token) = token else { return };
        if self.rust().messages_loading_older {
            return;
        }
        self.as_mut().set_messages_loading_older(true);
        crate::open_timing::mark("older: asked", 0.0, 0);
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                crate::open_timing::timed(
                    "req: older page",
                    api::messages::read_timeline_page(
                        &client,
                        &chat_id,
                        api::messages::PAGE_SIZE,
                        Some(&token),
                    ),
                )
                .await
            }
            .await;
            match result {
                Ok(page) => {
                    if let Some(entry) = older_pages().lock().unwrap().get_mut(&chat_id) {
                        entry.0 = api::messages::merge_pages(
                            &page.messages,
                            std::mem::take(&mut entry.0),
                        );
                        entry.1 = page.older;
                    }
                    let _ = qt.queue(|mut this| this.as_mut().reload_messages());
                }
                Err(e) => {
                    tracing::warn!("older messages: {}", short_error(&e));
                    let _ = qt.queue(|mut this| this.as_mut().set_messages_loading_older(false));
                }
            }
        });
    }

    /// Load the open chat's messages. One load of a chat runs at a time:
    /// asked again while it runs (a burst of pushes, a page of older
    /// messages), it runs once more when it's done (TASK-0457). Another
    /// chat's load starts at once.
    pub(super) fn reload_messages(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        self.start_messages_load(chat_id);
    }

    /// Load a chat's messages into the open chat's (applied only while it
    /// is the open one).
    pub(super) fn start_messages_load(mut self: Pin<&mut Self>, chat_id: String) {
        if self
            .rust()
            .messages_load
            .as_ref()
            .is_some_and(|(c, _)| *c == chat_id)
        {
            self.as_mut().rust_mut().messages_load_again = true;
            crate::open_timing::mark("reload: folded into the load running", 0.0, 0);
            return;
        }
        let seq = self.rust().messages_load_seq + 1;
        self.as_mut().rust_mut().messages_load_seq = seq;
        self.as_mut().rust_mut().messages_load = Some((chat_id.clone(), seq));
        self.as_mut().rust_mut().messages_load_again = false;
        let tombstones = channel_keeps_tombstones(&chat_id, self.channel_is_threads(&chat_id));
        let qt = self.qt_thread();
        crate::open_timing::mark("reload: spawn", 0.0, 0);
        runtime().spawn(async move {
            let wanted = chat_id.clone();
            let result = load_messages(chat_id, tombstones).await;
            tracing::info!(ok = result.is_ok(), "messages loaded");
            crate::open_timing::mark("load: done", 0.0, 0);
            let _ = qt.queue(move |mut this| {
                crate::open_timing::mark("gui: result applied", 0.0, 0);
                // A later load (of another chat) has taken over.
                if this.rust().messages_load.as_ref().map(|(_, n)| *n) != Some(seq) {
                    return;
                }
                this.as_mut().rust_mut().messages_load = None;
                let again = std::mem::take(&mut this.as_mut().rust_mut().messages_load_again);
                // Ignore a late answer for a chat the user has already left.
                if this.rust().current_chat_id.to_string() != wanted {
                    return;
                }
                if again {
                    this.as_mut().reload_messages();
                }
                if std::mem::take(&mut this.as_mut().rust_mut().scheduled_after_load) {
                    this.as_mut().load_scheduled();
                }
                match result {
                    Ok((json, last_id, has_older)) => {
                        let banner = pinned_banner_json(&wanted);
                        this.as_mut()
                            .set_pinned_json(QString::from(banner.as_str()));
                        this.as_mut().set_messages_has_older(has_older);
                        this.as_mut().set_messages_loading_older(false);
                        let watch = crate::open_timing::Watch::start();
                        let n = json.len() as i64;
                        this.as_mut()
                            .set_messages_json(QString::from(json.as_str()));
                        crate::open_timing::mark("gui: set messages_json", watch.ms(), n);
                        this.as_mut().recover_chat_details(&wanted);
                        // (A message shown from a push after this load kept
                        // its timeline is in the kept one, not in `json`.)
                        if has_pushed(&wanted) {
                            this.as_mut().publish_open_timeline();
                        }
                        this.as_mut().set_messages_cached(false);
                        let read_to = read_at_open()
                            .lock()
                            .unwrap()
                            .get(&wanted)
                            .copied()
                            .flatten()
                            .map(|h| h.to_string())
                            .unwrap_or_default();
                        if this.rust().chat_read_to.to_string() != read_to {
                            this.as_mut()
                                .set_chat_read_to(QString::from(read_to.as_str()));
                        }
                        // (The kept timeline: newer when a message was
                        // shown from a push meanwhile.)
                        this.as_mut().rust_mut().newest_message_id =
                            kept_newest_ids(&wanted).or(last_id);
                        this.as_mut().mark_current_read();
                    }
                    Err(e) => {
                        this.as_mut().set_messages_cached(false);
                        core_status(QString::from(short_error(&e).as_str()));
                    }
                }
            });
        });
    }

    /// Joined teams with their channels, for the chat pane.
    pub(super) fn load_teams(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let teams = api::teams::list_sidebar_teams(&client).await?;
                Ok::<_, anyhow::Error>((client, teams))
            }
            .await;
            match result {
                Ok((client, teams)) => {
                    // (As JSON here, off the GUI thread, and written out once.)
                    let mut v = serde_json::to_value(&teams).unwrap_or_else(|_| json!([]));
                    // A team picture whose ETag changed is fetched again (as
                    // Teams asks for it by ETag).
                    let changed: Vec<String> = teams
                        .iter()
                        .filter(|t| team_picture_changed(&t.id, &t.picture_etag))
                        .map(|t| format!("team:{}", t.id))
                        .collect();
                    let _ = qt.queue(move |mut this| {
                        for id in &changed {
                            with_core(|b| b.forget_photos(id));
                        }
                        // Layouts the chat service told us the list lacks.
                        let fixes = this.rust().channel_layouts.clone();
                        let gone = this.rust().deleted_teams.clone();
                        if let Some(a) = v.as_array_mut() {
                            a.retain(|t| {
                                !gone.contains(t["thread_id"].as_str().unwrap_or_default())
                            });
                        }
                        for t in v.as_array_mut().into_iter().flatten() {
                            for c in t["channels"].as_array_mut().into_iter().flatten() {
                                if let Some(l) = c["id"].as_str().and_then(|id| fixes.get(id)) {
                                    c["layout"] = json!(l);
                                }
                            }
                        }
                        this.as_mut()
                            .set_teams_json(QString::from(v.to_string().as_str()))
                    });
                    // Every team's tags: the @ picker offers them, and a
                    // mention of a tag you are in mentions you (as Teams'
                    // currentUserTagIds).
                    // (Four teams at once, not one after another.)
                    let tagged: Vec<_> = teams.iter().filter(|t| !t.thread_id.is_empty()).collect();
                    let mut read = Vec::new();
                    for group in tagged.chunks(4) {
                        let tags = futures::future::join_all(
                            group
                                .iter()
                                .map(|t| api::teams::team_tags(&client, &t.thread_id)),
                        )
                        .await;
                        read.extend(group.iter().copied().zip(tags));
                    }
                    let mut all = serde_json::Map::new();
                    for (t, tags) in read {
                        match tags {
                            Ok(tags) => {
                                all.insert(t.thread_id.clone(), json!(tags));
                            }
                            Err(e) => tracing::warn!("tags of {}: {}", t.name, short_error(&e)),
                        }
                    }
                    let text = serde_json::Value::Object(all).to_string();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_team_tags_json(QString::from(text.as_str()))
                    });
                }
                Err(e) => tracing::warn!("teams failed: {}", short_error(&e)),
            }
        });
    }

    /// Chats Teams considers unread (newer messages than our read horizon).
    pub(super) fn load_server_unread(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::unread_chat_ids(&client).await
            }
            .await;
            match result {
                Ok(ids) => {
                    let _ = qt.queue(move |mut this| {
                        let current = this.rust().current_chat_id.to_string();
                        for id in ids.into_iter().filter(|i| *i != current) {
                            this.as_mut().rust_mut().unread.insert(id);
                        }
                        this.as_mut().publish_chats();
                    });
                }
                Err(e) => tracing::warn!("unread state failed: {}", short_error(&e)),
            }
        });
    }

    /// Mark the open chat read up to its newest message, if the window has
    /// focus and we have not already done so.
    pub fn mark_current_read(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        let Some(last) = self.rust().newest_message_id.clone() else {
            return;
        };
        if chat_id.is_empty() || !core_window_active() {
            return;
        }
        if !self.as_mut().rust_mut().marked_read.take(&chat_id, &last.0) {
            return;
        }
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::messages::mark_read(&client, &chat_id, &last.0, &last.1).await
            }
            .await;
            match result {
                Ok(()) => tracing::info!("marked read"),
                Err(e) => tracing::warn!("mark read failed: {}", short_error(&e)),
            }
        });
    }

    pub(super) fn drafts_mut(self: Pin<&mut Self>) -> &mut HashMap<String, Draft> {
        self.rust_mut().get_mut().drafts.get_or_insert_with(|| {
            let all = load_drafts();
            // The roaming tasks start from the ids kept with the drafts.
            let mut slots = roam_slots().lock().unwrap();
            for (chat, d) in &all {
                if let Some(r) = d.roam.as_ref().filter(|r| !r.id.is_empty()) {
                    slots
                        .entry(chat.clone())
                        .or_default()
                        .id
                        .get_or_insert_with(|| r.id.clone());
                }
            }
            all
        })
    }

    pub fn set_draft(self: Pin<&mut Self>, chat_id: &QString, text: &QString) {
        self.store_draft(
            chat_id.to_string(),
            text.to_string(),
            String::new(),
            Vec::new(),
        );
    }

    pub fn save_draft(
        self: Pin<&mut Self>,
        chat_id: &QString,
        text: &QString,
        html: &QString,
        media_json: &QString,
    ) {
        let media = serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        self.store_draft(
            chat_id.to_string(),
            text.to_string(),
            html.to_string(),
            media,
        );
    }

    pub(super) fn store_draft(
        mut self: Pin<&mut Self>,
        id: String,
        text: String,
        html: String,
        media: Vec<serde_json::Value>,
    ) {
        if id.is_empty() {
            return;
        }
        let drafts = self.as_mut().drafts_mut();
        let changed = if text.trim().is_empty() {
            drafts.remove(&id).is_some()
        } else if drafts
            .get(&id)
            .is_none_or(|d| d.text != text || d.html != html || d.media != media)
        {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or_default();
            // Its roaming place and any other device's draft stay; the
            // box's own form replaces one taken from another device.
            let old = drafts.remove(&id).unwrap_or_default();
            drafts.insert(
                id.clone(),
                Draft {
                    text,
                    html,
                    media,
                    time: now,
                    roam: old.roam,
                    conflict: old.conflict,
                    ..Default::default()
                },
            );
            true
        } else {
            false
        };
        if changed {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
            self.as_mut().roam_draft(id);
        }
    }

    /// Teams' roamed drafts: after a save (400 ms later, Teams' compose
    /// debounce), the chat's draft goes to the chat service: POST when it
    /// has no id there yet, PUT when it has, DELETE once it is sent or
    /// cleared. Only where enableRoamMessageDraft is on, as in Teams.
    pub(super) fn roam_draft(mut self: Pin<&mut Self>, chat: String) {
        if !api::drafts::roaming_enabled() || chat.starts_with("48:") {
            return;
        }
        let now = teams_cli::clock::now_ms();
        let name = core_user_name();
        let draft = self.as_mut().drafts_mut().get(&chat).cloned();
        // A stable clientmessageid for the draft's life.
        let cmid = match draft
            .as_ref()
            .and_then(|d| d.roam.as_ref())
            .map(|r| r.client_message_id.clone())
            .filter(|c| !c.is_empty())
        {
            Some(c) => c,
            None => (uuid::Uuid::new_v4().as_u128() as u64 % 9_000_000_000_000_000_000
                + 1_000_000_000_000_000_000)
                .to_string(),
        };
        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
            let r = d.roam.get_or_insert_with(Default::default);
            r.client_message_id = cmid.clone();
        }
        let form = draft.as_ref().map(draft_teams_form);
        let (generation, busy) = {
            let mut slots = roam_slots().lock().unwrap();
            let slot = slots.entry(chat.clone()).or_default();
            slot.generation += 1;
            (slot.generation, slot.busy.clone())
        };
        let current = move |chat: &str| {
            roam_slots().lock().unwrap().get(chat).map(|s| s.generation) == Some(generation)
        };
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(400)).await;
            if !current(&chat) {
                return;
            }
            let _turn = busy.lock().await;
            if !current(&chat) {
                return;
            }
            let id = roam_slots()
                .lock()
                .unwrap()
                .get(&chat)
                .and_then(|s| s.id.clone());
            let result: anyhow::Result<Option<String>> = async {
                let client = TeamsClient::new().await?;
                match (&form, &id) {
                    (None, None) => Ok(None),
                    (None, Some(id)) => {
                        api::drafts::delete(&client, id).await?;
                        tracing::info!("DRAFT roam deleted {id} for {chat}");
                        Ok(None)
                    }
                    (Some((content, mentions)), id) => {
                        // A thread view's draft: the channel and its post.
                        let (conv, reply_to) = chat
                            .split_once(";messageid=")
                            .unwrap_or((chat.as_str(), ""));
                        let o = api::drafts::Outgoing {
                            chat: conv,
                            reply_to,
                            client_message_id: &cmid,
                            content,
                            mentions,
                            display_name: &name,
                            now_ms: now,
                            id: id.as_deref(),
                        };
                        let id = match id {
                            Some(id) => {
                                api::drafts::update(&client, &o).await?;
                                id.clone()
                            }
                            None => api::drafts::create(&client, &o).await?,
                        };
                        tracing::info!("DRAFT roam saved {id} for {chat}");
                        Ok(Some(id))
                    }
                }
            }
            .await;
            match result {
                Ok(id) => {
                    if let Some(slot) = roam_slots().lock().unwrap().get_mut(&chat) {
                        slot.id = id.clone();
                    }
                    let _ = qt.queue(move |mut this| {
                        let synced = teams_cli::clock::now_ms() as u64;
                        let drafts = this.as_mut().drafts_mut();
                        if let (Some(d), Some(id)) = (drafts.get_mut(&chat), id) {
                            let r = d.roam.get_or_insert_with(Default::default);
                            r.id = id;
                            r.synced = synced;
                            if let Err(e) = save_drafts(this.as_mut().drafts_mut()) {
                                tracing::warn!("saving drafts failed: {}", short_error(&e));
                            }
                        }
                    });
                }
                Err(e) => tracing::warn!("DRAFT roam failed for {chat}: {}", short_error(&e)),
            }
        });
    }

    /// Other devices' drafts from the chat service's drafts list, taken in
    /// as Teams does: one for a chat with no draft here becomes its draft;
    /// a change or a delete of the one this device shares replaces it
    /// unless it was edited here since; a different draft next to this
    /// device's own becomes its conflict ("There's a draft saved from
    /// another platform").
    pub(super) fn apply_roamed(mut self: Pin<&mut Self>, page: &serde_json::Value) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        let me = my_mri().unwrap_or_default();
        let name = core_user_name();
        let raw: HashMap<String, serde_json::Value> = page["drafts"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| Some((m["id"].as_str()?.to_string(), m.clone())))
            .collect();
        let mut roamed = api::drafts::roamed_from(page);
        // A channel reply's draft is kept as "{channel};messageid={post}"
        // (Teams' -4.{post} reply chain), as the thread view keeps it.
        for r in roamed.iter_mut().filter(|r| !r.reply_to.is_empty()) {
            r.chat = format!("{};messageid={}", r.chat, r.reply_to);
        }
        roamed.sort_by_key(|r| std::cmp::Reverse(r.time_ms));
        let now = teams_cli::clock::now_ms() as u64;
        let view = |r: &api::drafts::Roamed| -> Option<RemoteDraft> {
            let v = api::messages::message_view(raw.get(&r.id)?, &me, &name)?;
            Some(RemoteDraft {
                id: r.id.clone(),
                client_message_id: r.client_message_id.clone(),
                text: v.text.clone(),
                edit_html: v.edit_html.clone(),
                edit_media: v
                    .edit_media
                    .iter()
                    .filter_map(|m| serde_json::to_value(m).ok())
                    .collect(),
                time: r.time_ms.max(0) as u64,
            })
        };
        let mut chats: Vec<String> = roamed.iter().map(|r| r.chat.clone()).collect();
        chats.sort();
        chats.dedup();
        let mut arrived = Vec::new();
        for chat in chats {
            let known = roam_slots()
                .lock()
                .unwrap()
                .get(&chat)
                .and_then(|s| s.id.clone());
            let local = self.as_mut().drafts_mut().get(&chat).cloned();
            let untouched = local.as_ref().is_some_and(|d| {
                d.roam
                    .as_ref()
                    .is_some_and(|r| r.synced > 0 && d.time <= r.synced)
            });
            let mine = known
                .as_ref()
                .and_then(|k| roamed.iter().find(|r| &r.id == k && r.chat == chat));
            let adopt = |this: &mut Pin<&mut Self>, rd: RemoteDraft| {
                roam_slots()
                    .lock()
                    .unwrap()
                    .entry(chat.clone())
                    .or_default()
                    .id = Some(rd.id.clone());
                let old = this.as_mut().drafts_mut().remove(&chat).unwrap_or_default();
                this.as_mut().drafts_mut().insert(
                    chat.clone(),
                    Draft {
                        text: rd.text.clone(),
                        time: rd.time.min(now),
                        roam: Some(RoamState {
                            id: rd.id.clone(),
                            client_message_id: rd.client_message_id.clone(),
                            synced: now,
                        }),
                        edit_html: rd.edit_html.clone(),
                        edit_media: rd.edit_media.clone(),
                        conflict: old.conflict.filter(|c| c.id != rd.id),
                        ..Default::default()
                    },
                );
            };
            // The draft this device shares: deleted or changed elsewhere.
            if let Some(r) = mine {
                let synced = local
                    .as_ref()
                    .and_then(|d| d.roam.as_ref())
                    .map(|r| r.synced)
                    .unwrap_or_default();
                if r.deleted {
                    roam_slots()
                        .lock()
                        .unwrap()
                        .entry(chat.clone())
                        .or_default()
                        .id = None;
                    if local.is_some() && untouched {
                        self.as_mut().drafts_mut().remove(&chat);
                        tracing::info!("DRAFT cleared on another device: {chat}");
                        arrived.push(chat.clone());
                    }
                    continue;
                }
                let ours = local
                    .as_ref()
                    .map(|d| draft_teams_form(d).0)
                    .unwrap_or_default();
                if r.time_ms as u64 > synced
                    && !same_draft_html(&ours, &r.content)
                    && let Some(rd) = view(r)
                {
                    if local.is_none() || untouched {
                        adopt(&mut self, rd);
                        tracing::info!("DRAFT changed on another device: {chat}");
                    } else if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                        d.conflict = Some(rd);
                    }
                    arrived.push(chat.clone());
                    continue;
                }
            }
            // Another device's own draft for this chat (a different id).
            let local = self.as_mut().drafts_mut().get(&chat).cloned();
            let Some(r) = roamed
                .iter()
                .find(|r| r.chat == chat && !r.deleted && Some(&r.id) != known.as_ref())
            else {
                continue;
            };
            let Some(rd) = view(r) else { continue };
            match &local {
                None => {
                    adopt(&mut self, rd);
                    tracing::info!("DRAFT from another device: {chat}");
                    arrived.push(chat.clone());
                }
                Some(d) if same_draft_html(&draft_teams_form(d).0, &r.content) => {
                    if known.is_none() {
                        roam_slots()
                            .lock()
                            .unwrap()
                            .entry(chat.clone())
                            .or_default()
                            .id = Some(r.id.clone());
                        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                            d.roam = Some(RoamState {
                                id: r.id.clone(),
                                client_message_id: r.client_message_id.clone(),
                                synced: now,
                            });
                        }
                    }
                }
                Some(d) => {
                    if d.conflict.as_ref().map(|c| (&c.id, c.time)) != Some((&rd.id, rd.time)) {
                        if let Some(d) = self.as_mut().drafts_mut().get_mut(&chat) {
                            d.conflict = Some(rd);
                        }
                        tracing::info!("DRAFT conflict from another device: {chat}");
                        arrived.push(chat.clone());
                    }
                }
            }
        }
        if !arrived.is_empty() {
            if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
                tracing::warn!("saving drafts failed: {}", short_error(&e));
            }
            self.as_mut().publish_drafts();
            for chat in arrived {
                self.as_mut().draft_arrived(QString::from(chat.as_str()));
            }
        }
    }

    /// Read the chat service's drafts and take in other devices' (startup,
    /// and each time a chat opens, as Teams' drafts sync).
    pub(super) fn sync_roamed_drafts(self: Pin<&mut Self>) {
        if !api::drafts::roaming_enabled() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::drafts::page(&client).await
            }
            .await;
            let _ = qt.queue(move |this| match result {
                Ok(page) => this.apply_roamed(&page),
                Err(e) => tracing::debug!("drafts unavailable: {}", short_error(&e)),
            });
        });
    }

    pub fn resolve_draft_conflict(mut self: Pin<&mut Self>, chat_id: &QString, use_it: bool) {
        let chat = chat_id.to_string();
        let Some(conflict) = self
            .as_mut()
            .drafts_mut()
            .get_mut(&chat)
            .and_then(|d| d.conflict.take())
        else {
            return;
        };
        // Teams: "Use this version" makes the other device's draft this
        // chat's and deletes the one it replaces; Discard deletes it.
        let gone = if use_it {
            let old = roam_slots()
                .lock()
                .unwrap()
                .entry(chat.clone())
                .or_default()
                .id
                .replace(conflict.id.clone());
            let now = teams_cli::clock::now_ms() as u64;
            self.as_mut().drafts_mut().insert(
                chat.clone(),
                Draft {
                    text: conflict.text.clone(),
                    time: now,
                    roam: Some(RoamState {
                        id: conflict.id.clone(),
                        client_message_id: conflict.client_message_id.clone(),
                        synced: now,
                    }),
                    edit_html: conflict.edit_html.clone(),
                    edit_media: conflict.edit_media.clone(),
                    ..Default::default()
                },
            );
            old.filter(|o| *o != conflict.id)
        } else {
            Some(conflict.id.clone())
        };
        if let Err(e) = save_drafts(self.as_mut().drafts_mut()) {
            tracing::warn!("saving drafts failed: {}", short_error(&e));
        }
        self.as_mut().publish_drafts();
        self.as_mut().draft_arrived(QString::from(chat.as_str()));
        if let Some(id) = gone {
            runtime().spawn(async move {
                let result = async {
                    let client = TeamsClient::new().await?;
                    api::drafts::delete(&client, &id).await
                }
                .await;
                match result {
                    Ok(()) => tracing::info!("DRAFT roam deleted {id} (conflict resolved)"),
                    Err(e) => tracing::warn!("DRAFT conflict delete failed: {}", short_error(&e)),
                }
            });
        }
    }

    pub fn compose_too_large(&self, editor_html: &QString, media_json: &QString) -> bool {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let (html, _) = api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        html.len() > api::outbox::MAX_MESSAGE_CONTENT_SIZE
    }

    pub fn draft_for(mut self: Pin<&mut Self>, chat_id: &QString) -> QString {
        let id = chat_id.to_string();
        let text = self
            .as_mut()
            .drafts_mut()
            .get(&id)
            .map(|d| d.text.clone())
            .unwrap_or_default();
        QString::from(text.as_str())
    }

    pub fn draft_json(mut self: Pin<&mut Self>, chat_id: &QString) -> QString {
        let id = chat_id.to_string();
        let json = self
            .as_mut()
            .drafts_mut()
            .get(&id)
            .map(|d| {
                // (A GIF in a draft isn't loaded from Giphy while the
                // organization's policy turns connected experiences off.)
                let (html, media) = without_giphy(&d.html, &d.media);
                let (edit_html, edit_media) = without_giphy(&d.edit_html, &d.edit_media);
                json!({
                    "text": d.text, "html": html, "media": media,
                    "editHtml": edit_html, "editMedia": edit_media,
                    "conflict": d.conflict.as_ref().map(|c| json!({
                        "text": c.text, "editHtml": c.edit_html, "editMedia": c.edit_media, "time": c.time,
                    })),
                })
                .to_string()
            })
            .unwrap_or_default();
        QString::from(json.as_str())
    }

    /// The drafts list for Quick views > Drafts, newest first.
    pub(super) fn publish_drafts(mut self: Pin<&mut Self>) {
        let mut list: Vec<(String, String, u64)> = self
            .as_mut()
            .drafts_mut()
            .iter()
            .map(|(id, d)| (id.clone(), draft_preview(&d.text), d.time))
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.2));
        let chats = &self.rust().chats;
        let json: Vec<serde_json::Value> = list
            .into_iter()
            .map(|(id, text, t)| {
                let chat = chats.iter().find(|c| c["id"].as_str() == Some(id.as_str()));
                json!({
                    "id": id,
                    "name": chat.and_then(|c| c["name"].as_str()).unwrap_or(""),
                    "peerMri": chat.and_then(|c| c["peerMri"].as_str()).unwrap_or(""),
                    "text": text,
                    "time": t,
                })
            })
            .collect();
        let text = serde_json::to_string(&json).unwrap_or_else(|_| "[]".into());
        self.as_mut().set_drafts_json(QString::from(text.as_str()));
    }

    pub fn load_message_action_usage(self: Pin<&mut Self>) {
        if core_personal_account() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::compose_apps::action_usage(&client).await
            }
            .await;
            match result {
                Ok(keys) => {
                    let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into());
                    let _ = qt.queue(move |mut this| {
                        this.as_mut()
                            .set_message_action_usage_json(QString::from(json.as_str()));
                    });
                }
                Err(e) => tracing::debug!("message action usage unavailable: {}", short_error(&e)),
            }
        });
    }

    pub fn record_message_action(mut self: Pin<&mut Self>, action_id: &QString) {
        let id = action_id.to_string();
        if id.is_empty() || core_personal_account() {
            return;
        }
        // Shown at once: the picked action first.
        let mut keys: Vec<String> =
            serde_json::from_str(&self.rust().message_action_usage_json.to_string())
                .unwrap_or_default();
        keys.retain(|k| k != &id);
        keys.insert(0, id.clone());
        keys.truncate(75);
        let json = serde_json::to_string(&keys).unwrap_or_else(|_| "[]".into());
        self.as_mut()
            .set_message_action_usage_json(QString::from(json.as_str()));
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::compose_apps::record_action_usage(&client, &id).await
            }
            .await;
            if let Err(e) = result {
                tracing::debug!("message action usage not recorded: {}", short_error(&e));
            }
        });
    }

    pub fn create_group_chat(
        self: Pin<&mut Self>,
        oids: &QString,
        topic: &QString,
        first_message: &QString,
    ) {
        let Some(me) = teams_cli::config::Config::load()
            .ok()
            .and_then(|c| c.self_mri())
        else {
            return;
        };
        let mut members = vec![me];
        members.extend(
            oids.to_string()
                .split(',')
                .map(str::trim)
                .filter(|o| !o.is_empty())
                .map(teams_cli::identity::user_mri),
        );
        let (topic, text) = (topic.to_string(), first_message.to_string());
        with_core(|b| b.set_busy(true));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let id = api::create_group_chat(&client, &members, &topic).await?;
                if !text.trim().is_empty() {
                    api::send_message_with_client(&client, &id, &text).await?;
                }
                anyhow::Ok(id)
            }
            .await;
            let _ = qt.queue(move |mut this| {
                with_core(|b| b.set_busy(false));
                match result {
                    Ok(id) => {
                        tracing::info!("group chat created");
                        let name = if topic.trim().is_empty() {
                            tr("New group chat")
                        } else {
                            topic
                        };
                        this.as_mut().select_chat(
                            &QString::from(id.as_str()),
                            &QString::from(name.as_str()),
                        );
                        this.as_mut().group_chat_created(QString::from(id.as_str()));
                        this.as_mut().reload_chats();
                    }
                    Err(e) if api::is_chat_refused(&e) => this.as_mut().new_chat_refused(),
                    Err(e) => core_status(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn set_chat_hidden(mut self: Pin<&mut Self>, chat_id: &QString, hidden: bool) {
        let id = chat_id.to_string();
        // Show it at once, as Teams does.
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["hidden"] = json!(hidden);
        }
        self.as_mut().publish_chats();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::set_chat_hidden(&client, &id, hidden).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("hide chat failed: {}", short_error(e));
                }
                this.as_mut().reload_chats_soon();
            });
        });
    }

    pub fn remove_chat_history(mut self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        if let Some(c) = self
            .as_mut()
            .rust_mut()
            .chats
            .iter_mut()
            .find(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["hidden"] = json!(true);
        }
        self.as_mut().publish_chats();
        // Teams opens the next chat in the list.
        if self.rust().current_chat_id.to_string() == id {
            let next = self
                .rust()
                .chats
                .iter()
                .find(|c| {
                    let cid = c["id"].as_str().unwrap_or_default();
                    cid != id
                        && !cid.starts_with("48:")
                        && !c["hidden"].as_bool().unwrap_or(false)
                        && !c["empty"].as_bool().unwrap_or(false)
                })
                .map(|c| {
                    (
                        c["id"].as_str().unwrap_or_default().to_string(),
                        c["name"].as_str().unwrap_or_default().to_string(),
                    )
                });
            if let Some((nid, name)) = next {
                self.as_mut()
                    .select_chat(&QString::from(nid.as_str()), &QString::from(name.as_str()));
            }
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::msgactions::clear_chat_history(&client, &id).await
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("remove chat history failed: {}", short_error(e));
                    core_toast(
                        &tr("Something went wrong on our end. Please try again."),
                        "error",
                    );
                }
                this.as_mut().reload_chats();
            });
        });
    }

    pub fn leave_chat(self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let me = client.self_mri().context("not signed in")?;
                api::msgactions::leave_chat(&client, &id, &me).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                // Teams keeps a chat you left in your list ("This chat will
                // stay in your list"), read-only; its roster no longer has you.
                Ok(()) => {
                    this.as_mut().reload_chats();
                    if this.rust().current_chat_id.to_string() == id {
                        this.as_mut().load_chat_members();
                    }
                }
                Err(e) => {
                    tracing::warn!("leave chat failed: {}", short_error(&e));
                    core_toast(&tr("Unable to leave the chat"), "error");
                }
            });
        });
    }

    pub fn chat_member_counts_load(self: Pin<&mut Self>, chat_id: &QString) {
        let id = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                api::thread_member_ids(&client, &id).await
            }
            .await;
            if let Ok(members) = result {
                let n = members.len();
                let _ = qt.queue(move |mut this| {
                    let mut map: serde_json::Map<String, serde_json::Value> =
                        serde_json::from_str(&this.rust().chat_member_counts_json.to_string())
                            .unwrap_or_default();
                    map.insert(id, json!(n));
                    this.as_mut().set_chat_member_counts_json(QString::from(
                        serde_json::Value::Object(map).to_string().as_str(),
                    ));
                });
            }
        });
    }

    pub fn folders_load(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async { api::folders::folders(&TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(f) => {
                    let text = serde_json::to_string(&f).unwrap_or_default();
                    this.as_mut().rust_mut().folders = f;
                    this.as_mut().set_folders_json(QString::from(text.as_str()));
                }
                Err(e) => tracing::warn!("folders: {}", short_error(&e)),
            });
        });
    }

    pub fn communities_load(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async { api::engage_communities(&TeamsClient::new().await?).await }.await;
            let _ = qt.queue(move |mut this| match result {
                Ok(list) => {
                    let text = serde_json::to_string(&list).unwrap_or_default();
                    if this.rust().communities_json.to_string() != text {
                        this.as_mut()
                            .set_communities_json(QString::from(text.as_str()));
                    }
                }
                Err(e) => tracing::warn!("communities: {}", short_error(&e)),
            });
        });
    }

    pub fn community_action(self: Pin<&mut Self>, action: &QString, id: &QString) {
        let id = id.to_string();
        let list: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        let Some(c) = list.iter().find(|c| c["id"].as_str() == Some(id.as_str())) else {
            return;
        };
        let text = |k: &str| c[k].as_str().unwrap_or_default().to_string();
        let action = action.to_string();
        if action == "hide" || action == "leave" {
            let leave = action == "leave";
            let qt = self.qt_thread();
            runtime().spawn(async move {
                let result = async {
                    api::community_unfollow_or_leave(&TeamsClient::new().await?, &id, leave).await
                }
                .await;
                match result {
                    Ok(list) => {
                        let _ = qt.queue(move |mut this| {
                            let text = serde_json::to_string(&list).unwrap_or_default();
                            this.as_mut()
                                .set_communities_json(QString::from(text.as_str()));
                        });
                    }
                    Err(e) => tracing::warn!("community {action}: {}", short_error(&e)),
                }
            });
            return;
        }
        if action == "link" {
            // Teams puts the link and its HTML (no toast).
            let url = api::community_link(&id, &text("community_id"));
            let html = api::msgactions::copy_link_html(
                &url,
                &api::community_link_text(&text("name")),
                false,
            );
            if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
                // SAFETY: two NUL-terminated strings, copied by Qt before returning.
                unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
            }
        }
    }

    pub fn community_mark_read(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        // Read in the list at once (Teams' optimistic horizon).
        let mut list: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        for c in list
            .iter_mut()
            .filter(|c| c["id"].as_str() == Some(id.as_str()))
        {
            c["unread"] = json!(false);
        }
        let text = serde_json::Value::Array(list).to_string();
        self.as_mut()
            .set_communities_json(QString::from(text.as_str()));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result =
                async { api::mark_community_read(&TeamsClient::new().await?, &id).await }.await;
            if let Err(e) = result {
                tracing::warn!("community read: {}", short_error(&e));
            }
            // The list as the backend now keeps it (read either way).
            let list = api::known_communities();
            if !list.is_empty() {
                let _ = qt.queue(move |mut this| {
                    let text = serde_json::to_string(&list).unwrap_or_default();
                    if this.rust().communities_json.to_string() != text {
                        this.as_mut()
                            .set_communities_json(QString::from(text.as_str()));
                    }
                });
            }
        });
    }

    pub fn folder_action(mut self: Pin<&mut Self>, action: &QString, args: &QString) {
        use api::folders;
        let action = action.to_string();
        let args: serde_json::Value = serde_json::from_str(&args.to_string()).unwrap_or_default();
        let arg = |args: &serde_json::Value, k: &str| {
            args.get(k)
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string()
        };
        let current = self.rust().folders.clone();
        let version = current.version;
        // Expanding and collapsing show at once (Teams' optimistic update).
        if action == "expand"
            || action == "collapse"
            || action == "expandAll"
            || action == "collapseAll"
        {
            let open = action.starts_with("expand");
            let ids: Vec<String> = if action.ends_with("All") {
                current.folders.iter().map(|f| f.id.clone()).collect()
            } else {
                vec![arg(&args, "id")]
            };
            let mut next = current.clone();
            for f in next.folders.iter_mut().filter(|f| ids.contains(&f.id)) {
                f.expanded = open;
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
        // A new order shows at once too.
        let order: Vec<String> = args
            .get("order")
            .and_then(|o| o.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        // So do a section's View, Sort and Display, and a slice's Show.
        if action == "update" || action == "slice" {
            let mut next = current.clone();
            if let Some(f) = next.folders.iter_mut().find(|f| f.id == arg(&args, "id")) {
                if let Some(v) = args.get("sort").and_then(|v| v.as_str()) {
                    f.sort = v.to_string();
                }
                if let Some(v) = args.get("view").and_then(|v| v.as_str()) {
                    f.view = v.to_string();
                }
                if let Some(v) = args.get("hierarchical").and_then(|v| v.as_bool()) {
                    f.hierarchical = v;
                }
                if action == "slice" {
                    let item = arg(&args, "item");
                    let gesture = arg(&args, "gesture");
                    let nav = args.get("firstNav").and_then(|v| v.as_i64());
                    match f.slices.iter_mut().find(|x| x.id == item) {
                        Some(x) => {
                            x.gesture = gesture;
                            if let Some(t) = nav {
                                x.first_nav = t;
                            }
                        }
                        None => f.slices.push(api::folders::SliceItem {
                            id: item,
                            gesture,
                            first_seen: 0,
                            first_nav: nav.unwrap_or(0),
                        }),
                    }
                }
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
        if action == "reorder" {
            let mut next = current.clone();
            if let Some(f) = next.folders.iter_mut().find(|f| f.id == arg(&args, "id")) {
                f.items = order.clone();
            }
            let text = serde_json::to_string(&next).unwrap_or_default();
            self.as_mut().rust_mut().folders = next;
            self.as_mut().set_folders_json(QString::from(text.as_str()));
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let a = |k: &str| arg(&args, k);
            let find = |id: &str| current.folders.iter().find(|f| f.id == id).cloned();
            let result = async {
                let client = TeamsClient::new().await?;
                match action.as_str() {
                    "expand" | "collapse" => {
                        let f = find(&a("id")).context("No such section")?;
                        folders::set_expanded(&client, version, &f, action == "expand").await
                    }
                    "expandAll" | "collapseAll" => {
                        let ids: Vec<String> =
                            current.folders.iter().map(|f| f.id.clone()).collect();
                        folders::set_all_expanded(&client, version, &ids, action == "expandAll")
                            .await
                    }
                    "create" => {
                        let item = a("item");
                        let from = a("from");
                        folders::create(
                            &client,
                            version,
                            &a("name"),
                            (!item.is_empty()).then_some(item.as_str()),
                            (!from.is_empty()).then_some(from.as_str()),
                            args.get("emoji").and_then(|e| e.as_str()),
                        )
                        .await
                    }
                    "rename" => {
                        let f = find(&a("id")).context("No such section")?;
                        // (The icon only when the dialog changed it: "" takes it off.)
                        folders::rename(
                            &client,
                            version,
                            &f,
                            &a("name"),
                            args.get("emoji").and_then(|e| e.as_str()),
                        )
                        .await
                    }
                    "delete" => folders::delete(&client, version, &a("id")).await,
                    "move" => {
                        let from = a("from");
                        let index = args.get("index").and_then(|v| v.as_i64()).unwrap_or(0);
                        folders::move_item_at(
                            &client,
                            version,
                            &a("item"),
                            &a("to"),
                            (!from.is_empty()).then_some(from.as_str()),
                            index,
                        )
                        .await
                    }
                    // At the end, no index (a community's Move to section).
                    "add" => {
                        let from = a("from");
                        folders::add_item(
                            &client,
                            version,
                            &a("item"),
                            &a("to"),
                            (!from.is_empty()).then_some(from.as_str()),
                        )
                        .await
                    }
                    "remove" => {
                        folders::remove_item(&client, version, &a("item"), &a("from")).await
                    }
                    "reorder" => folders::reorder_items(&client, version, &a("id"), &order).await,
                    // The sections' order (a section header dragged).
                    "reorder-sections" => {
                        // The server's whole order: folders OST doesn't show
                        // (meeting chats, muted, …) too.
                        let all: Vec<String> = if current.order.is_empty() {
                            current
                                .folders
                                .iter()
                                .map(|f| f.id.clone())
                                .filter(|id| !id.is_empty())
                                .collect()
                        } else {
                            current.order.clone()
                        };
                        folders::reorder_folders(
                            &client,
                            version,
                            &folders::full_folder_order(&all, &order),
                        )
                        .await
                    }
                    "update" => {
                        let f = find(&a("id")).context("No such section")?;
                        folders::update_folder(
                            &client,
                            version,
                            &f,
                            args.get("sort").and_then(|v| v.as_str()),
                            args.get("view").and_then(|v| v.as_str()),
                            args.get("hierarchical").and_then(|v| v.as_bool()),
                        )
                        .await
                    }
                    "slice" => {
                        folders::set_slice_gesture(
                            &client,
                            version,
                            &a("id"),
                            &a("item"),
                            &a("gesture"),
                            args.get("firstNav").and_then(|v| v.as_i64()),
                        )
                        .await
                    }
                    _ => anyhow::bail!("Unknown section action"),
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("section action failed: {}", short_error(e));
                    let text = format!("{e:#}");
                    if let Some(code) = ["MaxFolderThreshold", "MaxItemsPerFolderThreshold"]
                        .into_iter()
                        .find(|c| text.contains(c))
                    {
                        let n = this
                            .rust()
                            .folder_limit
                            .to_string()
                            .split('|')
                            .next()
                            .and_then(|n| n.parse::<u32>().ok())
                            .unwrap_or(0)
                            + 1;
                        this.as_mut()
                            .set_folder_limit(QString::from(format!("{n}|{code}").as_str()));
                    }
                }
                // The server's state wins (and the next change needs its version).
                this.as_mut().folders_load();
            });
        });
    }

    pub fn reorder_teams(mut self: Pin<&mut Self>, thread_ids: &QString) {
        let order: Vec<String> = serde_json::from_str(&thread_ids.to_string()).unwrap_or_default();
        if order.is_empty() {
            return;
        }
        // Shown at once (Teams' optimistic update), the rest after them.
        let mut teams: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let rank = |t: &serde_json::Value| {
            order
                .iter()
                .position(|o| Some(o.as_str()) == t["thread_id"].as_str())
                .unwrap_or(usize::MAX)
        };
        teams.sort_by_key(rank);
        let all: Vec<String> = teams
            .iter()
            .filter_map(|t| t["thread_id"].as_str().map(str::to_string))
            .collect();
        self.as_mut().set_teams_json(QString::from(
            serde_json::Value::Array(teams).to_string().as_str(),
        ));
        runtime().spawn(async move {
            let result =
                async { api::teams::set_teams_order(&TeamsClient::new().await?, &all).await }.await;
            match result {
                Ok(()) => tracing::info!("team order saved"),
                Err(e) => tracing::warn!("team order failed: {}", short_error(&e)),
            }
        });
    }

    pub fn share_app(
        mut self: Pin<&mut Self>,
        app_id: &QString,
        targets_json: &QString,
        note: &QString,
        card: bool,
    ) {
        let app = app_id.to_string();
        let note = note.to_string();
        let targets: Vec<serde_json::Value> =
            serde_json::from_str(&targets_json.to_string()).unwrap_or_default();
        let group_chats = group_chat_ids(&self.rust().chats_json.to_string());
        self.as_mut().set_share_state(QString::from("sharing"));
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let details = api::app_details::details(&client, &app).await?;
                let target = picked_conversation(&client, &targets, &group_chats).await?;
                api::app_details::share(&client, &target, &note, &details, card).await?;
                anyhow::Ok(target)
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(target) => {
                    this.as_mut().rust_mut().shared_to = target;
                    this.as_mut().set_share_state(QString::from("shared"));
                }
                Err(e) => {
                    tracing::warn!("share app failed: {}", short_error(&e));
                    this.as_mut().set_share_state(QString::from("error"));
                }
            });
        });
    }

    pub fn shared_conversation(&self) -> QString {
        QString::from(self.shared_to.as_str())
    }

    pub fn channel_action(
        self: Pin<&mut Self>,
        op: &QString,
        team_id: &QString,
        channel_id: &QString,
        arg: &QString,
    ) {
        let (op, team, channel, arg) = (
            op.to_string(),
            team_id.to_string(),
            channel_id.to_string(),
            arg.to_string(),
        );
        // Your teams and channels' ops are about all your teams.
        // Hide/Show also applies to legacy IDs from the channel list.
        let visibility =
            matches!(op.as_str(), "hide" | "show") && self.is_channel_conversation(&channel);
        if !channel.ends_with("@thread.tacv2")
            && !visibility
            && !op.starts_with("chat-notify")
            && !matches!(
                op.as_str(),
                "quick-saved"
                    | "quick-followed"
                    | "quick-mentions"
                    | "quick-mention-read"
                    | "quick-unsave"
                    | "quick-unfollow"
                    | "notify-tagged"
                    | "notify-on"
                    | "notify-off"
                    | "people-list"
                    | "people-list-add"
                    | "people-list-remove"
                    | "meeting-chat-report-info"
                    | "chat-apps"
                    | "channel-apps"
                    | "chat-app-remove"
                    | "cross-team-analytics"
                    | "invitations"
                    | "invitation-answer"
                    | "create-team"
                    | "channel-agent-offered"
                    | "channel-agent-add"
                    | "channel-agent-wait"
                    | "group-people"
                    | "team-templates"
                    | "team-template"
                    | "my-groups"
                    | "teams-suggested"
                    | "teams-find"
                    | "team-join"
                    | "team-join-code"
                    | "discover-feed"
                    | "discover-feedback"
                    | "discover-exclude"
                    | "discover-include"
                    | "discover-excluded"
            )
        {
            return;
        }
        // The team's thread id and the channel's facts, from the list.
        let teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let team_entry = teams
            .as_array()
            .into_iter()
            .flatten()
            .find(|t| t["id"].as_str() == Some(team.as_str()))
            .cloned()
            .unwrap_or_default();
        let team_thread = team_entry["thread_id"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let general = team_entry["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| {
                c["id"].as_str() == Some(channel.as_str()) && c["general"].as_bool() == Some(true)
            });
        // Tags: a private or shared channel's own (Teams' tags in private and
        // shared channels, enableTagsInPrivateChannels / ...SharedChannels:
        // scoped to the channel's thread); a team's otherwise.
        let tag_thread = team_entry["channels"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| {
                c["id"].as_str() == Some(channel.as_str())
                    && c["channel_type"].as_u64().unwrap_or(0) != 0
            })
            .map(|_| channel.clone())
            .unwrap_or_else(|| team_thread.clone());
        if op == "copy-link" || op == "team-link" {
            let tenant = teams_cli::config::Config::load()
                .ok()
                .and_then(|c| c.tenant_id())
                .unwrap_or_default();
            let (url, html) = if op == "team-link" {
                // The team's thread (its General) and Teams' anchor text.
                let general = team_entry["channels"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|c| c["general"].as_bool() == Some(true))
                    .and_then(|c| c["name"].as_str())
                    .unwrap_or("General")
                    .to_string();
                api::channels::team_link(
                    &team_thread,
                    &general,
                    team_entry["name"].as_str().unwrap_or_default(),
                    &team,
                    &tenant,
                )
            } else {
                api::channels::channel_link(&channel, &arg, &team, &tenant)
            };
            if let (Ok(u), Ok(h)) = (std::ffi::CString::new(url), std::ffi::CString::new(html)) {
                // SAFETY: two NUL-terminated strings, copied by Qt before returning.
                unsafe { ost_set_clipboard(u.as_ptr(), h.as_ptr()) };
                let _ = self;
                core_toast(&tr("Copied to clipboard"), "success");
            }
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result: anyhow::Result<serde_json::Value> = async {
                let client = TeamsClient::new().await?;
                use api::channels::{Notify, NotifyMode};
                let mode = |m: &str| match m {
                    "all" => NotifyMode::All,
                    "mute" => NotifyMode::Mute,
                    _ => NotifyMode::Mentions,
                };
                match op.as_str() {
                    "notify-load" => {
                        let props = api::channels::properties(&client, &channel).await?;
                        Ok(serde_json::to_value(api::channels::notify_state_from(&props))?)
                    }
                    "notify" => {
                        let props = api::channels::properties(&client, &channel).await.unwrap_or_default();
                        let dsk = api::channels::notify_state_from(&props).notify.dsk;
                        api::channels::set_notify(&client, &channel, &Notify::for_mode(mode(&arg), dsk)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A group chat's Manage notifications (`channel` = the
                    // chat): its state; a preset from the flyout (arg
                    // all|mute: Everyone back to your global setting, the
                    // follow and desktop choices kept); Customize's Save (arg
                    // JSON {preset, follow, everyone, dsk: "On"|"Off"|null}).
                    "chat-notify-load" | "chat-notify" | "chat-notify-customize" => {
                        let ups = api::preferences::personal_settings(&client).await.unwrap_or_default();
                        let t = ups["toastSettings"]["MentionInChat_Everyone"].as_bool();
                        let a = ups["activityGenerationSettings"]["MentionInChat_Everyone"].as_bool();
                        let global_everyone = t == Some(true) || a != Some(false);
                        let desktop_off = ups["toastSettings"]["muteGenericNotifications"].as_str() == Some("On");
                        let conv = api::channels::chat_conversation(&client, &channel).await?;
                        let props = conv.get("properties").cloned().unwrap_or_default();
                        let state = api::channels::chat_notify_from(&props, global_everyone, desktop_off);
                        if op == "chat-notify-load" {
                            return Ok(serde_json::to_value(&state)?);
                        }
                        let existing = props["conversationNotificationSettings"].as_str().unwrap_or_default();
                        let rc = props["followAllRc"].as_str().unwrap_or_default();
                        let (preset, follow, everyone, dsk): (String, bool, bool, Option<Option<String>>) = if op == "chat-notify" {
                            (arg.clone(), state.follow_threads, global_everyone, None)
                        } else {
                            let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                            (
                                a["preset"].as_str().unwrap_or("all").to_string(),
                                a["follow"].as_bool().unwrap_or(false),
                                a["everyone"].as_bool().unwrap_or(global_everyone),
                                Some(a["dsk"].as_str().map(str::to_string)),
                            )
                        };
                        let follow = follow && preset != "mute";
                        let (settings, alerts) = api::channels::chat_notify_write(existing, &preset, Some(everyone), dsk.as_ref().map(|d| d.as_deref()));
                        let rc_new = api::channels::follow_all_rc_change(rc, &api::channels::follow_mark(&conv), follow);
                        api::channels::set_chat_notify(&client, &channel, &settings, alerts, rc_new.as_deref()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "customize" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let m = mode(a["mode"].as_str().unwrap_or("mentions"));
                        let n = Notify {
                            mode: m,
                            tag: a["tag"].as_bool().unwrap_or(true),
                            channel_team: a["channel_team"].as_bool().unwrap_or(true),
                            dsk: a["dsk"].as_str().map(str::to_string),
                        };
                        api::channels::set_notify(&client, &channel, &n).await?;
                        if let Some(follow) = a["follow_all"].as_bool() {
                            let props = api::channels::properties(&client, &channel).await.unwrap_or_default();
                            if api::channels::notify_state_from(&props).follow_all != follow {
                                let newest = a["newest"].as_str().filter(|s| !s.is_empty());
                                api::channels::set_follow_all(&client, &channel, if follow { newest.or(Some("0")) } else { None }).await?;
                            }
                        }
                        Ok(serde_json::Value::Null)
                    }
                    "hide" | "show" => {
                        api::channels::set_hidden(&client, &channel, general, op == "hide").await?;
                        Ok(serde_json::Value::Null)
                    }
                    "edit" => {
                        let change: api::channels::Edit = serde_json::from_str(&arg).context("Edit")?;
                        api::channels::edit(&client, &team_thread, &channel, &change).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "email" => Ok(serde_json::to_value(api::channels::email(&client, &channel).await?)?),
                    "email-senders" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let domains: Vec<String> = a["domains"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|d| d.as_str().map(str::to_string))
                            .collect();
                        let e = api::channels::set_email_senders(&client, &channel, a["allowed"].as_str().unwrap_or("members"), &domains).await?;
                        Ok(serde_json::to_value(e)?)
                    }
                    "email-remove" => {
                        api::channels::remove_email(&client, &channel).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "posts-at-top" | "posts-at-bottom" => {
                        api::channels::set_new_posts_at_bottom(&client, op == "posts-at-bottom").await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Create a channel: arg {name, description, type, layout, recommend}.
                    "create-channel" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let id = api::channels::create_channel(
                            &client,
                            &team_thread,
                            &team,
                            &f("name"),
                            &f("description"),
                            if f("type").is_empty() { "Standard" } else { a["type"].as_str().unwrap_or("Standard") },
                            if f("layout") == "PostReply" { "PostReply" } else { "Conversational" },
                            a["recommend"].as_bool().unwrap_or(false),
                        )
                        .await?;
                        Ok(json!({ "id": id, "name": f("name").trim(), "type": a["type"] }))
                    }
                    // A channel's Archive / Restore / Delete / Recommend.
                    "archive" | "restore" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        api::channels::archive_channel(&client, &team, &channel, op == "restore", a["readOnly"].as_bool().unwrap_or(false)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "delete-channel" => {
                        api::channels::delete_channel(&client, &team_thread, &team, &channel).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Leave channel (a private or shared channel's menu).
                    "leave-channel" => {
                        api::channels::leave_channel(&client, &team_thread, &team, &channel).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "recommend" | "unrecommend" => {
                        api::channels::recommend_channel(&client, &channel, op == "recommend").await?;
                        Ok(serde_json::Value::Null)
                    }
                    // The team row's Hide all channels.
                    "hide-all" => {
                        api::channels::hide_all_channels(&client, &team_thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage channel ▸ Settings ▸ Moderation (General).
                    "moderation-load" => {
                        let s = api::channels::space_admin_settings(&client, &team_thread).await?;
                        Ok(json!({ "general": api::channels::general_channel_setting(&s) }))
                    }
                    "moderation" => {
                        let value: u8 = arg.parse().context("Moderation")?;
                        api::channels::set_general_channel_setting(&client, &team_thread, value).await?;
                        Ok(json!({ "general": value }))
                    }
                    // Moderation for other channels: the settings, the team's
                    // owners and the added moderators.
                    "channel-settings-load" => {
                        let s = api::channels::channel_settings(&client, &channel).await?;
                        let owners = api::channels::team_owners(&client, &team_thread).await.unwrap_or_default();
                        let moderators = if s.moderated() {
                            api::channels::channel_moderators(&client, &channel).await.unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        Ok(json!({ "settings": s, "owners": owners, "moderators": moderators }))
                    }
                    // arg {post?, replies?, pins?, bots?, connectors?, reset}:
                    // the change on the channel's current settings, or on
                    // Teams' defaults when `reset` (turning moderation On or
                    // Off), written back whole.
                    "channel-settings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Settings")?;
                        let mut s = if a["reset"].as_bool() == Some(true) {
                            api::channels::ChannelSettings::default()
                        } else {
                            api::channels::channel_settings(&client, &channel).await?
                        };
                        if let Some(p) = a["post"].as_u64() {
                            s.post = p.min(2) as u8;
                        }
                        for (key, field) in [("replies", &mut s.replies), ("pins", &mut s.pins), ("bots", &mut s.bots), ("connectors", &mut s.connectors)] {
                            if let Some(b) = a[key].as_bool() {
                                *field = b;
                            }
                        }
                        api::channels::set_channel_settings(&client, &channel, &s).await?;
                        let moderators = if s.moderated() {
                            api::channels::channel_moderators(&client, &channel).await.unwrap_or_default()
                        } else {
                            Vec::new()
                        };
                        Ok(json!({ "settings": s, "moderators": moderators }))
                    }
                    // The team menu's Archive (arg {readOnly}) / Restore team,
                    // Leave and Delete.
                    "team-archive" | "team-restore" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        api::channels::archive_team(&client, &team, op == "team-restore", a["readOnly"].as_bool().unwrap_or(false)).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "team-leave" => {
                        let code = api::channels::leave_team(&client, &team_thread, &team).await?;
                        Ok(json!({ "code": code }))
                    }
                    // Manage team ▸ Members.
                    "team-roster" => {
                        let r = api::channels::team_roster(&client, &team_thread).await?;
                        Ok(json!({ "members": r }))
                    }
                    // arg {mri, update: Promoted | Demoted | Left}.
                    "team-membership" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Member")?;
                        let update = a["update"].as_str().unwrap_or_default();
                        anyhow::ensure!(matches!(update, "Promoted" | "Demoted" | "Left"), "Unknown change");
                        let code = api::channels::update_membership(&client, &team_thread, &team, a["mri"].as_str().unwrap_or_default(), update).await?;
                        Ok(json!({ "code": code, "mri": a["mri"], "update": update }))
                    }
                    // Manage team ▸ Settings: the team's admin settings, its
                    // tag settings and its code.
                    "team-settings-load" => {
                        let s = api::channels::space_admin_settings(&client, &team_thread).await?;
                        let settings: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
                        let tags = api::teams::tag_settings(&client, &team_thread).await.ok();
                        let code = api::channels::team_join_code(&client, &team_thread, reqwest::Method::GET).await.ok().flatten();
                        Ok(json!({ "settings": settings, "tags": tags, "code": code }))
                    }
                    // arg {userSettings: {…}, guestSettings: {…}}.
                    "team-settings" => {
                        let changes: serde_json::Value = serde_json::from_str(&arg).context("Settings")?;
                        let s = api::channels::set_team_settings(&client, &team_thread, &changes).await?;
                        let settings: serde_json::Value = serde_json::from_str(&s).unwrap_or_default();
                        Ok(json!({ "settings": settings }))
                    }
                    // arg {onlyOwners?, shifts?}.
                    "team-tag-settings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tags")?;
                        let mut t = api::teams::tag_settings(&client, &team_thread).await?;
                        if let Some(o) = a["onlyOwners"].as_bool() {
                            t.only_owners = o;
                        }
                        if let Some(on) = a["shifts"].as_bool() {
                            t.disallowed_sources.retain(|x| x != "Shifts");
                            if !on {
                                t.disallowed_sources.push("Shifts".into());
                            }
                        }
                        api::teams::set_tag_settings(&client, &team_thread, &t).await?;
                        let t = api::teams::tag_settings(&client, &team_thread).await?;
                        Ok(json!({ "tags": t }))
                    }
                    // arg {name?, description?, public?}.
                    "team-edit" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Team")?;
                        api::channels::edit_team(&client, &team_thread, a["name"].as_str(), a["description"].as_str(), a["public"].as_bool()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // arg {path}: a picture file, or none for Teams' default
                    // (Remove).
                    "team-picture" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let image = match a["path"].as_str().filter(|p| !p.is_empty()) {
                            Some(p) => std::fs::read(crate::link_gate::file_url_to_path(p)).context("Picture")?,
                            None => {
                                let name = team_entry["name"].as_str().unwrap_or_default().to_string();
                                api::channels::team_default_picture(&client, &name).await?
                            }
                        };
                        api::channels::set_team_picture(&client, &team, &team_thread, image).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // arg generate | remove.
                    "team-code" => {
                        let method = if arg == "remove" { reqwest::Method::DELETE } else { reqwest::Method::PUT };
                        let mut code = api::channels::team_join_code(&client, &team_thread, method).await?;
                        if arg != "remove" && code.is_none() {
                            code = api::channels::team_join_code(&client, &team_thread, reqwest::Method::GET).await?;
                        }
                        Ok(json!({ "code": if arg == "remove" { None } else { code } }))
                    }
                    // A private channel's member step: arg {channel, users: [{mri, owner}]}.
                    "channel-add-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Members")?;
                        let users: Vec<(String, bool)> = a["users"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|u| Some((u["mri"].as_str()?.to_string(), u["owner"].as_bool().unwrap_or(false))))
                            .collect();
                        let ch = a["channel"].as_str().unwrap_or_default().to_string();
                        api::channels::add_private_channel_members(&client, &team, &ch, &users).await?;
                        Ok(json!({ "added": users.len() }))
                    }
                    // Share channel ▸ Share with a team: arg {users: [owner mri]}.
                    "share-team-owner" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        let owners: Vec<String> = a["users"].as_array().into_iter().flatten().filter_map(|u| u.as_str().map(str::to_string)).collect();
                        let errors = api::channels::share_with_team_owner(&client, &channel, &owners).await?;
                        Ok(json!({ "errors": errors }))
                    }
                    // Share channel ▸ Share with a team you own: arg {team, thread}.
                    "share-own-team" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Team")?;
                        api::channels::share_with_own_team(&client, &channel, a["team"].as_str().unwrap_or_default(), a["thread"].as_str().unwrap_or_default()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "channel-members" => Ok(json!({ "members": api::channels::channel_members(&client, &team, &channel).await? })),
                    // The channel header's View meetings (Teams' Meetings
                    // pane): arg {from?, to? (UTC ms), organizer? (MRI)}.
                    "channel-meetings" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = api::channel_meetings::Filters {
                            from_ms: a["from"].as_i64(),
                            to_ms: a["to"].as_i64(),
                            organizer: a["organizer"].as_str().unwrap_or_default().to_string(),
                        };
                        let m = api::channel_meetings::channel_meetings(&client, &team, &channel, &f).await?;
                        // The pane's request number comes back, so a slower
                        // earlier answer can be told apart.
                        let mut out = json!(m);
                        out["gen"] = a["gen"].clone();
                        out["pane"] = a["pane"].clone();
                        Ok(out)
                    }
                    // The channel header's people button (Teams' channel
                    // audience): the channel's recent contributors (then
                    // its members) as People, the team's agents and bots
                    // as Teams lists them, and the team. arg {own: a
                    // private or shared channel, whose roster is its own}.
                    "channel-audience" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let own = a["own"].as_bool().unwrap_or(false);
                        let (people, apps) = tokio::join!(
                            api::channels::channel_people(&client, &team_thread, &channel, own),
                            api::store_content::team_apps(&client, &team_thread)
                        );
                        let people: Vec<serde_json::Value> = people?
                            .into_iter()
                            .map(|(mri, name)| json!({ "mri": mri, "name": name }))
                            .collect();
                        let mut bots = Vec::new();
                        for mut a in api::store_content::channel_agents(apps.unwrap_or_default()) {
                            // An https icon (from the cache when it loads);
                            // any other shows none.
                            a.icon = https_icon(&a.icon);
                            if !a.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &a.icon).await
                            {
                                a.icon = format!("file://{}", path.display());
                            }
                            bots.push(json!({ "id": a.id, "name": a.name, "icon": a.icon }));
                        }
                        Ok(json!({ "people": people, "bots": bots }))
                    }
                    // The Meetings pane's Organizer: the team's members in
                    // the roster's order (Teams reads 50), named, with
                    // their addresses.
                    "channel-organizers" => {
                        let mris = api::channels::thread_members_in_order(&client, &team_thread, 50).await?;
                        let records = api::directory::short_profile_records(&client, &mris).await.unwrap_or_default();
                        let people: Vec<serde_json::Value> = mris
                            .iter()
                            .map(|m| {
                                let r = records.iter().find(|r| r["mri"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(m)));
                                let s = |k: &str| r.and_then(|r| r[k].as_str()).unwrap_or_default().to_string();
                                let mail = Some(s("email")).filter(|x| !x.is_empty()).unwrap_or_else(|| s("userPrincipalName"));
                                json!({ "mri": m, "name": s("displayName"), "mail": mail })
                            })
                            .collect();
                        Ok(json!({ "people": people }))
                    }
                    // The channel header's Mark as unread / Mark as read
                    // (Teams' change read status: the bookmark at the
                    // channel's latest message).
                    "unread" => api::messages::mark_chat_unread_from_latest(&client, &channel).await.map(|_| serde_json::Value::Null),
                    "read" => api::messages::mark_chat_read_to_latest(&client, &channel).await.map(|_| serde_json::Value::Null),
                    "shared-with" => Ok(json!({
                        "teams": api::channels::shared_with_teams(&client, &channel).await?,
                        "invitations": api::channels::channel_invitations(&client, &channel).await.unwrap_or_default(),
                    })),
                    // arg: the team's group id.
                    "stop-sharing" => {
                        api::channels::stop_sharing_with_team(&client, &channel, &arg).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A sent invite: arg {id, action: approve | deny | remove}.
                    "channel-invitation" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        api::channels::answer_channel_invitation(&client, &channel, a["id"].as_str().unwrap_or_default(), a["action"].as_str().unwrap_or_default()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Pending invites: arg {id, thread} accepts for that team, {id} declines.
                    "invitation-answer" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Invite")?;
                        let thread = a["thread"].as_str().filter(|t| !t.is_empty());
                        api::channels::answer_invitation(&client, a["id"].as_str().unwrap_or_default(), thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Apps.
                    "team-apps" => {
                        let mut apps = api::store_content::team_apps(&client, &team_thread).await?;
                        // The app CDN sends icons as application/octet-stream,
                        // which Qt's network image loader won't decode: keep
                        // them in the private image cache and show the files.
                        // (Https icons only; any other shows none.)
                        for a in apps.iter_mut() {
                            a.icon = https_icon(&a.icon);
                            if !a.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &a.icon).await
                            {
                                a.icon = format!("file://{}", path.display());
                            }
                        }
                        Ok(json!({ "apps": apps }))
                    }
                    // Notify when available (Teams' contacts v3 "Tagged"):
                    // who is tagged, tag {mri}, untag {id, mri, email}.
                    "notify-tagged" => {
                        let t = api::contacts::tagged(&client).await?;
                        Ok(json!(t.iter().map(|(mri, id, email)| json!({ "mri": mri, "id": id, "email": email })).collect::<Vec<_>>()))
                    }
                    // A team folded or unfolded in the list (its General
                    // channel's thread is the team's): "true" / "false".
                    "team-collapsed" => {
                        api::channels::set_team_collapsed(&client, &channel, arg == "true").await?;
                        Ok(json!({ "collapsed": arg == "true" }))
                    }
                    "notify-on" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let mri = a["mri"].as_str().unwrap_or_default();
                        let id = api::contacts::notify_when_available(&client, mri).await?;
                        Ok(json!({ "mri": mri.to_lowercase(), "id": id }))
                    }
                    // Settings ▸ Privacy: blocked people and priority access
                    // ({list: "blocked"|"priority", mri}).
                    "people-list" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let list = if a["list"] == "blocked" { api::contacts::PeopleList::Blocked } else { api::contacts::PeopleList::Priority };
                        let mris = api::contacts::people_list(&client, list).await?;
                        Ok(json!({ "list": a["list"], "mris": mris }))
                    }
                    "people-list-add" | "people-list-remove" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let list = if a["list"] == "blocked" { api::contacts::PeopleList::Blocked } else { api::contacts::PeopleList::Priority };
                        api::contacts::manage_people_list(&client, list, a["mri"].as_str().unwrap_or_default(), op == "people-list-add").await?;
                        Ok(json!({ "list": a["list"] }))
                    }
                    "notify-off" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::contacts::stop_notify(&client, &f("id"), &f("mri"), &f("email")).await?;
                        Ok(json!({ "mri": f("mri").to_lowercase() }))
                    }
                    // Remove chat history (Teams' chat menu; it affects you
                    // only): `DELETE {chatsvc}/v1/threads/{chat}`.
                    // A meeting chat's Report a concern: its meeting
                    // {title, start, organizer, ical} and who can be
                    // reported (its members but you).
                    "meeting-chat-report-info" => {
                        let m = api::chat_meeting(&client, &channel).await?.unwrap_or_default();
                        let members = api::chat_members(&client, &channel).await.unwrap_or_default();
                        let org_mri = teams_cli::identity::user_mri(&m.organizer_id).to_ascii_lowercase();
                        let mut organizer = members
                            .iter()
                            .find(|p| p.mri.to_ascii_lowercase() == org_mri)
                            .map(|p| p.name.clone())
                            .unwrap_or_default();
                        if organizer.is_empty()
                            && m.organizer_id.len() == 36 && m.organizer_id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
                            && let Ok(resp) = client.graph_get(&format!("/users/{}?$select=displayName", m.organizer_id)).await
                            && let Ok(v) = resp.json::<serde_json::Value>().await
                        {
                            organizer = v["displayName"].as_str().unwrap_or_default().to_string();
                        }
                        let people: Vec<_> = members
                            .iter()
                            .filter(|p| !p.me && !p.mri.starts_with("28:"))
                            .map(|p| serde_json::json!({ "id": p.mri, "name": p.name }))
                            .collect();
                        Ok(serde_json::json!({ "title": m.subject, "start": m.start, "organizer": organizer, "ical": m.ical_uid, "people": people }))
                    }
                    // Quick views ▸ Saved and Followed threads (Teams'
                    // 48:saved / 48:threads); unsave {thread, chain, message};
                    // unfollow {thread, chain}.
                    "quick-saved" => Ok(serde_json::to_value(api::quick_views::saved(&client).await?)?),
                    "quick-followed" => Ok(serde_json::to_value(api::quick_views::followed(&client).await?)?),
                    // Quick views ▸ Discover (Teams' discover surface over
                    // CSA): a page of suggested posts (arg: the next page's
                    // token), "Is this useful?", and what's left out.
                    // (arg: {continuation, req}; the answer echoes req so the
                    // view can tell its own load from an older one. Channel
                    // "poll": Teams' New updates poll of the first page.)
                    "discover-feed" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let page = if channel == "poll" {
                            api::discover::feed_poll(&client).await?
                        } else {
                            api::discover::feed(&client, a["continuation"].as_str().unwrap_or_default()).await?
                        };
                        let mut v = serde_json::to_value(page)?;
                        v["req"] = a["req"].clone();
                        Ok(v)
                    }
                    "discover-feedback" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let item: api::discover::DiscoverItem = serde_json::from_value(a["item"].clone()).unwrap_or_default();
                        let page = api::discover::DiscoverPage {
                            trace_id: a["trace_id"].as_str().unwrap_or_default().to_string(),
                            logical_id: a["logical_id"].as_str().unwrap_or_default().to_string(),
                            ..Default::default()
                        };
                        let position = u32::try_from(a["position"].as_u64().unwrap_or(0)).unwrap_or(0);
                        let body = api::discover::feedback_body(&item, &page, a["useful"].as_bool().unwrap_or(false), position, &teams_cli::clock::now_iso_ms());
                        api::discover::feedback(&client, &body).await?;
                        Ok(serde_json::Value::Null)
                    }
                    "discover-exclude" | "discover-include" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let body = api::discover::preference_body(&f("kind"), &f("id"), &f("name"), &f("feedback_id"));
                        api::discover::set_excluded(&client, &body, op == "discover-exclude").await?;
                        // (Echoed so each answer is told apart from the last.)
                        Ok(serde_json::json!({ "req": a["req"] }))
                    }
                    "discover-excluded" => Ok(serde_json::to_value(api::discover::excluded(&client).await?)?),
                    "quick-unsave" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::msgactions::set_saved(&client, &f("thread"), &f("chain"), &f("message"), false).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Quick views ▸ Mentions (Teams' 48:mentions); read
                    // {record, activity, read}: the record's isread and its
                    // Activity record's, as Teams keeps them in step.
                    "quick-mentions" => Ok(serde_json::to_value(api::quick_views::mentions(&client).await?)?),
                    "quick-mention-read" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::quick_views::set_mention_read(&client, &f("record"), &f("activity"), a["read"].as_bool().unwrap_or(true)).await?;
                        Ok(serde_json::json!({ "record": f("record"), "read": a["read"] }))
                    }
                    "quick-unfollow" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        api::msgactions::set_following(&client, &f("thread"), &f("chain"), false).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // A chat's Manage apps: its installed apps with names,
                    // publishers and pictures from their definitions.
                    "chat-apps" | "channel-apps" => {
                        // A private or shared channel's own apps (Manage
                        // channel ▸ Apps, TASK-0640), else a chat's.
                        let ents = if op == "channel-apps" {
                            api::store_content::private_channel_apps(&client, &channel).await?
                        } else {
                            api::store_content::chat_apps(&client, &channel).await?
                        };
                        // Teams lists the apps added to the chat (Installed),
                        // not the built-in permanent ones.
                        let installed = ["Installed"];
                        let ids: Vec<String> = ents.iter().filter(|(_, st)| installed.contains(&st.as_str())).map(|(id, _)| id.clone()).collect();
                        let defs = api::team_create::definitions(&client, &ids).await.unwrap_or_default();
                        let mut apps = Vec::new();
                        for (id, state) in ents.iter().filter(|(_, st)| installed.contains(&st.as_str())) {
                            let Some(d) = defs.iter().find(|d| d["id"].as_str().is_some_and(|x| x.eq_ignore_ascii_case(id))) else { continue };
                            let found = [d["largeImageUrl"].as_str(), d["smallImageUrl"].as_str()].into_iter().flatten().find(|u| !u.is_empty()).unwrap_or_default();
                            // Only an https icon, from the cache; any other
                            // shows none.
                            let mut icon = String::new();
                            if !https_icon(found).is_empty()
                                && let Ok(path) = public_image_file(&client, found).await
                            {
                                icon = format!("file://{}", path.display());
                            }
                            apps.push(json!({ "id": id, "name": d["name"], "publisher": d["developerName"], "icon": icon, "state": state }));
                        }
                        apps.sort_by_key(|a| a["name"].as_str().unwrap_or_default().to_lowercase());
                        Ok(json!({ "apps": apps }))
                    }
                    "chat-app-remove" => {
                        api::store_content::remove_from_chat(&client, &channel, arg.trim()).await?;
                        Ok(json!({ "id": arg }))
                    }
                    "team-app-remove" => {
                        api::store_content::remove_from_team(&client, &team_thread, arg.trim()).await?;
                        Ok(json!({ "id": arg }))
                    }
                    // arg {name, description, url, icon}: icon a PNG file path.
                    "team-webhook" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Webhook")?;
                        let icon = a["icon"].as_str().filter(|p| !p.is_empty()).map(crate::link_gate::file_url_to_path_string);
                        api::store_content::create_outgoing_webhook(&client, &team_thread, a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default(), a["url"].as_str().unwrap_or_default(), icon.as_deref()).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Pending requests.
                    "join-requests" => {
                        let r = api::channels::join_requests(&client, &team).await?;
                        Ok(json!({ "requests": r }))
                    }
                    // arg {mris, accept}.
                    "join-answer" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Requests")?;
                        let mris: Vec<String> = a["mris"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        let accept = a["accept"].as_bool().unwrap_or(false);
                        api::channels::answer_join_requests(&client, &team, &mris, accept).await?;
                        Ok(json!({ "mris": mris, "accept": accept }))
                    }
                    "team-delete" => {
                        api::channels::delete_team(&client, &team_thread).await?;
                        Ok(serde_json::Value::Null)
                    }
                    // Manage team ▸ Tags.
                    "tags-load" => {
                        let list = api::teams::tag_list(&client, &tag_thread).await?;
                        Ok(json!(list))
                    }
                    // arg: the tag id → its people.
                    "tag-members" => {
                        let mris = api::teams::tag_members(&client, &tag_thread, arg.trim()).await?;
                        let people = api::teams::tag_people(&client, &mris).await;
                        Ok(json!({ "tag": arg, "people": people }))
                    }
                    "tag-member-search" => {
                        let people = api::channels::search_team_members(&client, &tag_thread, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": people }))
                    }
                    // arg {name, description, members}.
                    "tag-create" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::create_tag(&client, &tag_thread, a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default(), &members).await?;
                        Ok(json!({ "name": a["name"] }))
                    }
                    // arg {id, version, name, description}.
                    "tag-update" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        api::teams::update_tag(&client, &tag_thread, a["id"].as_str().unwrap_or_default(), a["version"].as_u64().unwrap_or(0), a["name"].as_str().unwrap_or_default(), a["description"].as_str().unwrap_or_default()).await?;
                        Ok(json!({ "id": a["id"] }))
                    }
                    "tag-delete" | "tag-restore" => {
                        api::teams::delete_tag(&client, &tag_thread, arg.trim(), op == "tag-restore").await?;
                        Ok(json!({ "id": arg }))
                    }
                    // arg {id, name, members}.
                    "tag-add-members" | "tag-remove-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Tag")?;
                        let members: Vec<String> = a["members"].as_array().into_iter().flatten().filter_map(|m| m.as_str().map(str::to_string)).collect();
                        api::teams::change_tag_members(&client, &tag_thread, a["id"].as_str().unwrap_or_default(), a["name"].as_str().unwrap_or_default(), &members, op == "tag-add-members").await?;
                        Ok(json!({ "id": a["id"] }))
                    }
                    // Add members to {team}: who is in it already.
                    "team-members-load" => {
                        let mris = api::channels::team_member_mris(&client, &team_thread).await?;
                        Ok(json!({ "members": mris }))
                    }
                    // Its search (people, groups, lists).
                    "add-member-search" => {
                        let found = api::channels::search_add_candidates(&client, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": found }))
                    }
                    // A picked group's people (arg: its object id).
                    "group-people" => {
                        let people = api::channels::group_people(&client, arg.trim()).await?;
                        Ok(json!({ "group": arg, "people": people }))
                    }
                    // arg {users: [{mri, owner}], guests: [{email, name}]}.
                    "add-members" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Members")?;
                        let group_id = team.clone();
                        let users: Vec<(String, u8)> = a["users"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|u| {
                                let role = api::channels::member_role(u["owner"].as_bool().unwrap_or(false), u["guest"].as_bool().unwrap_or(false));
                                Some((u["mri"].as_str()?.to_string(), role))
                            })
                            .collect();
                        let requested = users.len() + a["guests"].as_array().map(|g| g.len()).unwrap_or(0);
                        let mut outcome = match api::channels::add_team_members(&client, &team_thread, &group_id, &users).await {
                            Ok(o) => o,
                            Err(e) => {
                                tracing::warn!("add members failed: {e:#}");
                                api::channels::AddOutcome { added: 0, failed: users.len() }
                            }
                        };
                        for g in a["guests"].as_array().into_iter().flatten() {
                            let email = g["email"].as_str().unwrap_or_default();
                            match api::channels::invite_guest(&client, &team_thread, &group_id, email, g["name"].as_str().unwrap_or_default()).await {
                                Ok(()) => outcome.added += 1,
                                Err(e) => {
                                    tracing::warn!("guest invite failed: {e:#}");
                                    outcome.failed += 1;
                                }
                            }
                        }
                        Ok(json!({ "requested": requested, "added": outcome.added, "failed": outcome.failed }))
                    }
                    // Add or remove moderators: search the team's members.
                    "moderator-search" => {
                        let people = api::channels::search_team_members(&client, &team_thread, arg.trim()).await?;
                        Ok(json!({ "query": arg, "people": people }))
                    }
                    // arg {add: [mri], remove: [mri]}.
                    "moderators" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Moderators")?;
                        let list = |k: &str| -> Vec<String> {
                            a[k].as_array().into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect()
                        };
                        let (add, remove) = (list("add"), list("remove"));
                        let changed = api::channels::set_moderators(&client, &channel, &add, &remove).await;
                        let moderators = api::channels::channel_moderators(&client, &channel).await.unwrap_or_default();
                        match changed {
                            Ok(()) => Ok(json!({ "moderators": moderators })),
                            // Teams' toast for what failed.
                            Err(e) => {
                                tracing::warn!("moderators failed: {e:#}");
                                let msg = match (add.is_empty(), remove.is_empty()) {
                                    (false, false) => tr("There was an error adding or removing moderators."),
                                    (true, false) => tr("There was an error removing moderators."),
                                    _ => tr("There was an error adding moderators."),
                                };
                                Ok(json!({ "moderators": moderators, "error": msg }))
                            }
                        }
                    }
                    // Manage channel ▸ Analytics: arg {"period", "team": bool}.
                    "analytics" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let period = a["period"].as_str().unwrap_or("last-seven-days");
                        let scope = if a["team"].as_bool() == Some(true) { None } else { Some(channel.as_str()) };
                        let r = api::channels::analytics(&client, &team, scope, period).await?;
                        Ok(json!({ "period": api::channels::analytics_period(period), "team": scope.is_none(), "analytics": r }))
                    }
                    // Your teams and channels ▸ Analytics: arg {period, cursor}.
                    "cross-team-analytics" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let period = a["period"].as_str().unwrap_or("last-seven-days");
                        let cursor = a["cursor"].as_str().unwrap_or_default();
                        let r = api::channels::cross_team_analytics(&client, period, cursor).await?;
                        Ok(json!({ "period": api::channels::analytics_period(period), "cursor": cursor, "analytics": r }))
                    }
                    // Your teams and channels ▸ Pending invites.
                    "invitations" => Ok(serde_json::to_value(api::channels::invitations(&client).await?)?),
                    // Create team: arg {mode: scratch | template | clone |
                    // group, name, description, public, firstChannel,
                    // template: {id, locale, channels, appIds}, groupId,
                    // pick: {tabs, settings, members}, group: {…}}.
                    "create-team" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Create team")?;
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let public = a["public"].as_bool().unwrap_or(false);
                        let created = match a["mode"].as_str().unwrap_or("scratch") {
                            "template" => {
                                let t = &a["template"];
                                let channels: Vec<serde_json::Value> = t["channels"].as_array().cloned().unwrap_or_default();
                                let apps: Vec<String> = t["appIds"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect();
                                let body = api::team_create::template_body(
                                    t["id"].as_str().unwrap_or_default(),
                                    t["locale"].as_str().unwrap_or("en-US"),
                                    &f("name"),
                                    &f("description"),
                                    public,
                                    &channels,
                                    &apps,
                                );
                                api::team_create::create_from_template(&client, &body).await?
                            }
                            "clone" => {
                                let pick = api::team_create::ClonePick {
                                    tabs: a["pick"]["tabs"].as_bool().unwrap_or(true),
                                    settings: a["pick"]["settings"].as_bool().unwrap_or(true),
                                    members: a["pick"]["members"].as_bool().unwrap_or(false),
                                };
                                let owner = client.object_id().unwrap_or_default();
                                let body = api::team_create::clone_body(&f("groupId"), &owner, &f("name"), &f("description"), public, pick);
                                api::team_create::clone_team(&client, &f("groupId"), &body).await?
                            }
                            "group" => {
                                let g = &a["group"];
                                let group = api::team_create::Group {
                                    id: g["id"].as_str().unwrap_or_default().to_string(),
                                    name: g["name"].as_str().unwrap_or_default().to_string(),
                                    description: g["description"].as_str().unwrap_or_default().to_string(),
                                    mail: g["mail"].as_str().unwrap_or_default().to_string(),
                                    members: g["members"].as_u64().unwrap_or(0),
                                };
                                api::team_create::create_from_group(&client, &group).await?
                            }
                            _ => {
                                let body = api::team_create::scratch_body(&f("name"), &f("description"), public, &f("firstChannel"));
                                api::team_create::create_from_scratch(&client, &body).await?
                            }
                        };
                        Ok(serde_json::to_value(created)?)
                    }
                    // Create team's "Add Channel Agent": whether it is
                    // offered (ECS and a Copilot licence), and adding the
                    // agent to a new team's first channel as Teams does.
                    "channel-agent-offered" => {
                        let copilot = api::ecs::license(&client).await.and_then(|l| l["isCopilot"].as_bool()).unwrap_or(false);
                        let offered = api::project_agent::offered(|k| api::ecs::setting("messaging", k), copilot, &app_locale());
                        Ok(json!({ "offered": offered }))
                    }
                    "channel-agent-add" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).context("Channel Agent")?;
                        let f = |k: &str| a[k].as_str().unwrap_or_default().to_string();
                        let prompt = channel_agent_prompt();
                        let added = api::project_agent::add_to_new_team(&client, &f("channel"), &f("thread"), &f("group"), &prompt).await?;
                        Ok(json!({ "added": added, "channel": f("channel"), "thread": f("thread") }))
                    }
                    "channel-agent-wait" => {
                        let welcomed = api::project_agent::wait_for_welcome(&client, &arg).await?;
                        Ok(json!({ "welcomed": welcomed, "thread": arg }))
                    }
                    // Template and app pictures go through the private image
                    // cache (the CDN's content types don't suit Qt's loader).
                    "team-templates" => {
                        let mut list = api::team_create::templates(&client, "en-us").await?;
                        // (Https icons only; any other shows none.)
                        for t in list.iter_mut() {
                            t.icon = https_icon(&t.icon);
                            if !t.icon.is_empty()
                                && let Ok(path) = public_image_file(&client, &t.icon).await
                            {
                                t.icon = format!("file://{}", path.display());
                            }
                        }
                        Ok(serde_json::to_value(list)?)
                    }
                    "team-template" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let mut d = api::team_create::template_details(&client, a["path"].as_str().unwrap_or_default(), "en-US").await?;
                        for app in d.apps.iter_mut() {
                            // (Https icons only; any other shows none.)
                            let url = https_icon(app["icon"].as_str().unwrap_or_default());
                            if app.get("icon").is_some() {
                                app["icon"] = json!(url);
                            }
                            if !url.is_empty()
                                && let Ok(path) = public_image_file(&client, &url).await
                            {
                                app["icon"] = json!(format!("file://{}", path.display()));
                            }
                        }
                        Ok(serde_json::to_value(d)?)
                    }
                    "my-groups" => Ok(serde_json::to_value(api::team_create::my_groups(&client).await?)?),
                    // Join a team: suggestions, search {q, skip}, join
                    // {groupId}, join with a code {code}.
                    "teams-suggested" => Ok(serde_json::to_value(api::team_create::suggested(&client).await?)?),
                    "teams-find" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let q = a["q"].as_str().unwrap_or_default();
                        let (teams, skip) = api::team_create::find(&client, q, a["skip"].as_str().unwrap_or_default()).await?;
                        Ok(json!({ "q": q, "teams": teams, "skip": skip }))
                    }
                    "team-join" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        let g = a["groupId"].as_str().unwrap_or_default();
                        let r = api::team_create::join(&client, g).await?;
                        Ok(json!({ "groupId": g, "reply": r }))
                    }
                    "team-join-code" => {
                        let a: serde_json::Value = serde_json::from_str(&arg).unwrap_or_default();
                        Ok(api::team_create::join_by_code(&client, a["code"].as_str().unwrap_or_default()).await?)
                    }
                    // A cross-posted post's channels (its post composer's
                    // chips): {crossPostId, channels}.
                    "cross-post-channels" => {
                        let channels = api::messages::cross_post_channels(&client, &arg).await?;
                        Ok(json!({ "crossPostId": arg, "channels": channels }))
                    }
                    _ => anyhow::bail!("Unknown channel action"),
                }
            }
            .await;
            let _ = qt.queue(move |mut this| {
                if let Err(e) = &result {
                    tracing::warn!("channel {op} failed: {e:#}");
                }
                let outcome = channel_action_outcome(&op, &channel, &arg, &result);
                this.as_mut()
                    .set_channel_action_result(QString::from(outcome.to_string().as_str()));
                if result.is_ok() && op == "team-picture" {
                    with_core(|b| b.forget_photos(&format!("team:{team}")));
                }
                if result.is_ok() && op == "team-delete" {
                    this.as_mut().rust_mut().deleted_teams.insert(team_thread.clone());
                    let mut teams: serde_json::Value = serde_json::from_str(&this.rust().teams_json.to_string()).unwrap_or_default();
                    if let Some(a) = teams.as_array_mut() {
                        a.retain(|t| t["thread_id"].as_str() != Some(team_thread.as_str()));
                    }
                    this.as_mut().set_teams_json(QString::from(teams.to_string().as_str()));
                }
                if result.is_ok() && (op == "posts-at-top" || op == "posts-at-bottom") {
                    this.as_mut().set_channel_posts_at_top(op == "posts-at-top");
                }
                // Priority access or Notify when available changed: the
                // toast rule and the followed presence follow.
                if result.is_ok()
                    && matches!(op.as_str(), "notify-on" | "notify-off" | "people-list-add" | "people-list-remove")
                {
                    this.as_mut().load_presence_lists();
                }
                if op.starts_with("chat-notify") {
                    if op != "chat-notify-load" {
                        this.as_mut().reload_chats();
                    }
                    return;
                }
                if !matches!(op.as_str(), "notify-load" | "email" | "email-senders" | "email-remove" | "posts-at-top" | "posts-at-bottom" | "moderation-load" | "moderation" | "channel-settings-load" | "channel-settings" | "moderator-search" | "moderators" | "team-members-load" | "add-member-search" | "group-people" | "add-members" | "tags-load" | "tag-members" | "tag-member-search" | "tag-create" | "tag-update" | "tag-delete" | "tag-restore" | "tag-add-members" | "tag-remove-members" | "team-roster" | "team-membership" | "join-requests" | "join-answer" | "team-settings-load" | "team-settings" | "team-tag-settings" | "team-code" | "team-apps" | "team-app-remove" | "team-webhook" | "channel-add-members" | "analytics" | "cross-team-analytics" | "invitations" | "chat-apps" | "channel-apps" | "chat-app-remove" | "meeting-chat-report-info" | "notify-tagged" | "notify-on" | "notify-off" | "quick-saved" | "quick-followed" | "quick-mentions" | "quick-mention-read" | "quick-unsave" | "quick-unfollow" | "team-templates" | "team-template" | "my-groups" | "teams-suggested" | "teams-find" | "channel-meetings" | "channel-audience" | "channel-organizers") {
                    this.as_mut().load_teams();
                }
            });
        });
    }

    pub fn reload_teams(self: Pin<&mut Self>) {
        self.load_teams();
    }

    pub fn mark_all_read(mut self: Pin<&mut Self>, app_type: &QString) {
        let app_type = app_type.to_string();
        // Channels: the teams list's unread flags, and channel threads in
        // the unread set.
        let mut teams: serde_json::Value =
            serde_json::from_str(&self.rust().teams_json.to_string()).unwrap_or_default();
        let channel_ids = chat_logic::team_channel_ids(&teams);
        let unread =
            chat_logic::with_unread_channels(self.rust().unread.iter().cloned().collect(), &teams);
        let ids = mark_all_targets(&app_type, &unread, &channel_ids);
        // Communities: All, the Teams list's All and All communities mark
        // the unread ones read too (Teams' markAsReadEngageCommunity each).
        let mut communities: Vec<serde_json::Value> =
            serde_json::from_str(&self.rust().communities_json.to_string()).unwrap_or_default();
        let community_ids: Vec<String> = if marks_communities(&app_type) {
            chat_logic::unread_community_ids(&communities)
        } else {
            Vec::new()
        };
        if !community_ids.is_empty() {
            for c in communities.iter_mut() {
                c["unread"] = json!(false);
            }
            let text = serde_json::Value::Array(communities).to_string();
            self.as_mut()
                .set_communities_json(QString::from(text.as_str()));
            runtime().spawn(async move {
                let Ok(client) = TeamsClient::new().await else {
                    return;
                };
                for id in community_ids {
                    if let Err(e) = api::mark_community_read(&client, &id).await {
                        tracing::debug!("community read failed: {}", short_error(&e));
                    }
                }
            });
        }
        if ids.is_empty() {
            return;
        }
        if chat_logic::clear_channel_unread(&mut teams, &ids) {
            self.as_mut()
                .set_teams_json(QString::from(teams.to_string().as_str()));
        }
        for id in &ids {
            self.as_mut().rust_mut().unread.remove(id);
        }
        self.as_mut().publish_chats();
        tracing::info!(%app_type, count = ids.len(), "mark all as read");
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            for id in ids {
                if let Err(e) = api::messages::mark_chat_read_to_latest(&client, &id).await {
                    tracing::debug!("mark read failed: {}", short_error(&e));
                }
            }
            tracing::info!("marked all read");
        });
    }

    pub fn banner_reply(self: Pin<&mut Self>, chat_id: &QString, text: &QString) {
        let (chat, body) = (chat_id.to_string(), text.to_string());
        if chat.is_empty() || body.trim().is_empty() {
            return;
        }
        self.enqueue(chat, api::outbox::plain_html(&body));
    }

    pub fn banner_react(
        self: Pin<&mut Self>,
        chat_id: &QString,
        message_id: &QString,
        key: &QString,
    ) {
        let (chat, message, key) = (chat_id.to_string(), message_id.to_string(), key.to_string());
        if chat.is_empty() || message.is_empty() || key.is_empty() {
            return;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let wire = api::emoticons::server_key(&key);
                api::messages::set_reaction(&client, &chat, &message, wire, true).await
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok(()) => this.as_mut().reload_where(&chat),
                Err(e) => {
                    tracing::warn!("reaction from a notification not sent: {}", short_error(&e))
                }
            });
        });
    }

    pub fn fetch_url_preview(self: Pin<&mut Self>, url: &QString) {
        let url = url.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let found = async {
                let client = TeamsClient::new().await?;
                api::url_preview::fetch(&client, &url).await
            }
            .await;
            let json = match found {
                Ok(Some(p)) => serde_json::to_string(&p).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("no link preview: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .url_preview_fetched(QString::from(url.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn app_link_action(
        self: Pin<&mut Self>,
        op: &QString,
        url: &QString,
        chat_id: &QString,
        arg: &QString,
    ) {
        let (op, url, chat, arg) = (
            op.to_string(),
            url.to_string(),
            chat_id.to_string(),
            arg.to_string(),
        );
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let found = async {
                let client = TeamsClient::new().await?;
                if op == "install" {
                    // Teams' Show Preview: the app for you (Personal scope),
                    // then the link asked again.
                    api::store_content::add_app(&client, &arg, None).await?;
                    api::link_unfurl::forget_entitlements();
                    api::link_unfurl::unfurl(&client, &url, &chat).await
                } else {
                    api::link_unfurl::unfurl_with(&client, &url, &chat, Some(&arg)).await
                }
            }
            .await;
            let json = match found {
                Ok(Some(card)) => serde_json::to_string(&card).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("app link {op}: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().app_link_card_fetched(
                    QString::from(url.as_str()),
                    QString::from(json.as_str()),
                )
            });
        });
    }

    pub fn fetch_link_preview(self: Pin<&mut Self>, url: &QString, chat_id: &QString) {
        // Link previews are an optional connected experience: none while
        // the organization's policy turns them off (no app, no preview
        // service asked).
        if !teams_cli::policy::current().connected_experiences_allowed() {
            return;
        }
        let url = url.to_string();
        let chat = chat_id.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let Ok(client) = TeamsClient::new().await else {
                return;
            };
            // Teams asks the link's app first and makes a URL preview only
            // when no app unfurls it.
            match api::link_unfurl::unfurl(&client, &url, &chat).await {
                Ok(Some(card)) => {
                    let json = serde_json::to_string(&card).unwrap_or_default();
                    let _ = qt.queue(move |mut this| {
                        this.as_mut().app_link_card_fetched(
                            QString::from(url.as_str()),
                            QString::from(json.as_str()),
                        )
                    });
                    return;
                }
                Ok(None) => {}
                Err(e) => tracing::info!("no app link card: {}", short_error(&e)),
            }
            let json = match api::url_preview::fetch(&client, &url).await {
                Ok(Some(p)) => serde_json::to_string(&p).unwrap_or_default(),
                Ok(None) => String::new(),
                Err(e) => {
                    tracing::info!("no link preview: {}", short_error(&e));
                    String::new()
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut()
                    .url_preview_fetched(QString::from(url.as_str()), QString::from(json.as_str()))
            });
        });
    }

    pub fn set_next_app_card(mut self: Pin<&mut Self>, json: &QString) {
        self.as_mut().rust_mut().next_app_card = serde_json::from_str(&json.to_string()).ok();
    }

    pub fn set_next_loop(mut self: Pin<&mut Self>, json: &QString) {
        self.as_mut().rust_mut().next_loop = serde_json::from_str(&json.to_string()).ok();
    }

    pub fn set_next_url_preview(mut self: Pin<&mut Self>, json: &QString) {
        let json = json.to_string();
        self.as_mut().rust_mut().next_url_preview_on_send = json == "fetch";
        self.as_mut().rust_mut().next_url_preview = serde_json::from_str(&json).ok();
    }

    pub fn remove_url_preview(self: Pin<&mut Self>, message_json: &QString) {
        let m: serde_json::Value =
            serde_json::from_str(&message_json.to_string()).unwrap_or_default();
        let Some(preview) = m
            .get("url_preview")
            .cloned()
            .and_then(|p| serde_json::from_value::<api::url_preview::UrlPreview>(p).ok())
        else {
            return;
        };
        let id = m
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        let message_id = id.clone();
        self.message_action(&message_id, move |client, chat| {
            Box::pin(async move {
                api::url_preview::remove_from_message(&client, &chat, &id, &preview).await
            })
        });
    }

    pub fn send_files(self: Pin<&mut Self>, paths: &QString, text: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        self.send_files_in(chat_id.clone(), chat_id, paths, text, None);
    }

    pub fn send_files_html(self: Pin<&mut Self>, paths: &QString, editor_html: &QString) {
        let chat_id = self.rust().current_chat_id.to_string();
        let html = editor_html.to_string();
        self.send_files_in(
            chat_id.clone(),
            chat_id,
            paths,
            &QString::default(),
            Some(FilesText {
                html,
                media: Vec::new(),
                quote: None,
            }),
        );
    }

    /// Files into a thread window's thread: uploaded to the channel's
    /// folder, sent as a reply.
    pub fn send_thread_files(
        self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        paths: &QString,
        text: &QString,
    ) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let thread = format!("{channel};messageid={root}");
        self.send_files_in(channel, thread, paths, text, None);
    }

    /// Files into a post's thread with the reply box's formatted text (its
    /// mentions, emoticons and pictures too), as Teams' Reply in thread
    /// sends them.
    pub fn send_thread_files_html(
        mut self: Pin<&mut Self>,
        channel_id: &QString,
        root_id: &QString,
        paths: &QString,
        editor_html: &QString,
        media_json: &QString,
        quote_json: &QString,
    ) {
        let (channel, root) = (channel_id.to_string(), root_id.to_string());
        if !channel.ends_with("@thread.tacv2")
            || root.is_empty()
            || !root.bytes().all(|b| b.is_ascii_digit())
        {
            return;
        }
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        // Pasted pictures and captioned stickers go to the media store first.
        let (paths_in, html_in) = (paths.to_string(), editor_html.to_string());
        let (channel_in, root_in, quote_in) =
            (channel.clone(), root.clone(), quote_json.to_string());
        // (Its delivery option waits with it.)
        let importance = self.rust().next_importance.clone();
        if self.as_mut().upload_compose_pictures(
            channel.clone(),
            media.clone(),
            move |mut this, media| {
                let json = serde_json::to_string(&media).unwrap_or_default();
                this.as_mut().rust_mut().next_importance = importance;
                this.send_thread_files_html(
                    &QString::from(channel_in.as_str()),
                    &QString::from(root_in.as_str()),
                    &QString::from(paths_in.as_str()),
                    &QString::from(html_in.as_str()),
                    &QString::from(json.as_str()),
                    &QString::from(quote_in.as_str()),
                );
            },
        ) {
            return;
        }
        // (A message with files carries its pictures in its HTML only; the
        // references set for them mustn't go with the next message.)
        self.as_mut().rust_mut().next_ams_refs.clear();
        self.as_mut().rust_mut().next_blur_hash.clear();
        let thread = format!("{channel};messageid={root}");
        self.send_files_in(
            channel,
            thread,
            paths,
            &QString::default(),
            Some(FilesText {
                html: editor_html.to_string(),
                media,
                quote: serde_json::from_str(&quote_json.to_string()).ok(),
            }),
        );
    }

    /// Upload `paths` for `chat_id`'s files and send them, with `text`, to
    /// `conversation`.
    pub(super) fn send_files_in(
        mut self: Pin<&mut Self>,
        chat_id: String,
        conversation: String,
        paths: &QString,
        text: &QString,
        editor_html: Option<FilesText>,
    ) {
        let text = text.to_string();
        // Formatted text (the compose box's HTML) goes as Teams HTML, with
        // its mentions and the delivery option set for this message.
        let importance = std::mem::take(&mut self.as_mut().rust_mut().next_importance);
        // (A quoted message goes first, as Teams' reply with a quote.)
        let rich = editor_html
            .filter(|t| !t.html.trim().is_empty() || t.quote.is_some())
            .map(|t| {
                let (html, mentions) = api::messages::teams_html_with_media(&t.html, &t.media);
                let html = match &t.quote {
                    Some(q) => format!("{}{html}", api::messages::quote_html(q)),
                    None => html,
                };
                let mentions = if mentions.is_empty() {
                    String::new()
                } else {
                    serde_json::to_string(&mentions).unwrap_or_default()
                };
                (html, mentions)
            });
        // Each line is a local path (file:// tolerated) or, for a file
        // picked from OneDrive or SharePoint, "cloud:" and its CloudFile.
        #[allow(
            clippy::large_enum_variant,
            reason = "a short list of picked files, read once"
        )]
        enum Part {
            Local(std::path::PathBuf),
            Cloud(api::cloud_attach::CloudFile),
            // A personal account's Reshare older file instead: the older
            // file of that name in its chat files, by Graph id.
            Reshare(String),
        }
        let parts: Vec<Part> = paths
            .to_string()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .filter_map(|l| {
                if let Some(j) = l.strip_prefix("cloud:") {
                    return serde_json::from_str(j).ok().map(Part::Cloud);
                }
                if let Some(j) = l.strip_prefix("reshare:") {
                    let v: serde_json::Value = serde_json::from_str(j).ok()?;
                    return v["id"]
                        .as_str()
                        .filter(|i| !i.is_empty())
                        .map(|i| Part::Reshare(i.to_string()));
                }
                Some(Part::Local(crate::link_gate::file_url_to_path(l)))
            })
            .collect();
        if chat_id.is_empty() || parts.is_empty() {
            return;
        }
        with_core(|b| b.set_busy(true));
        let names: Vec<String> = parts
            .iter()
            .filter_map(|p| match p {
                Part::Local(p) => p.file_name().and_then(|n| n.to_str()).map(str::to_string),
                Part::Cloud(_) | Part::Reshare(_) => None,
            })
            .collect();
        let shared: Vec<String> = parts
            .iter()
            .filter_map(|p| {
                if let Part::Cloud(f) = p {
                    Some(f.name.clone())
                } else {
                    None
                }
            })
            .collect();
        if !names.is_empty() {
            core_status(QString::from(
                tr("Uploading %1").replace("%1", &names.join(", ")).as_str(),
            ));
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let mut files = Vec::new();
                for p in &parts {
                    files.push(match p {
                        Part::Local(p) => api::files::upload_for_chat(&client, &chat_id, p).await?,
                        // Shared with the chat as Teams does (a channel
                        // post invites no one).
                        Part::Cloud(f) => {
                            api::cloud_attach::send_record(&client, &conversation, f).await?
                        }
                        Part::Reshare(id) => {
                            api::personal_files::reshare_record(&client, id).await?
                        }
                    });
                }
                match &rich {
                    Some((html, mentions)) => {
                        api::files::send_html_with_files_as(
                            &client,
                            &conversation,
                            html,
                            files,
                            &importance,
                            mentions,
                        )
                        .await
                    }
                    None if !importance.is_empty() => {
                        api::files::send_with_files_marked(
                            &client,
                            &conversation,
                            &text,
                            files,
                            &importance,
                        )
                        .await
                    }
                    None => api::files::send_with_files(&client, &conversation, &text, files).await,
                }
            }
            .await;
            let sent_to = chat_id.clone();
            let _ = qt.queue(move |mut this| {
                with_core(|b| b.set_busy(false));
                match result {
                    Ok(()) => {
                        core_status(QString::default());
                        this.as_mut().reload_where(&sent_to);
                        // Teams' toast after sending a cloud file.
                        if let Some(name) = shared.first() {
                            core_toast(&tr("You've shared %1").replace("%1", name), "success");
                        }
                    }
                    // A full OneDrive: Teams free's compose banner.
                    Err(e) if api::personal_files::is_storage_full(&e) => {
                        core_status(QString::default());
                        FILES.with(|f| {
                            f.drive_action_done(
                                QString::from("personal-storage-full"),
                                QString::from(json!({ "chat": sent_to }).to_string().as_str()),
                                QString::default(),
                            )
                        });
                    }
                    Err(e) => core_status(QString::from(short_error(&e).as_str())),
                }
            });
        });
    }

    pub fn send_rich(self: Pin<&mut Self>, editor_html: &QString) {
        self.send_rich_media(editor_html, &QString::default());
    }

    /// Captioned stickers are pictures we drew, and pasted pictures are the
    /// clipboard's: they go to the media store (for `chat_id`) before the
    /// message. When the box holds any, they are uploaded and `then` runs
    /// with them resolved (Teams' amsreferences and BlurHash set for the
    /// next message), and this answers true; else false and the caller
    /// sends at once.
    pub(super) fn upload_compose_pictures<F>(
        self: Pin<&mut Self>,
        chat_id: String,
        mut media: Vec<api::messages::ComposeMedia>,
        then: F,
    ) -> bool
    where
        F: FnOnce(Pin<&mut Self>, Vec<api::messages::ComposeMedia>) + Send + 'static,
    {
        let pending = |m: &api::messages::ComposeMedia| {
            (m.kind == "image" || m.kind == "pasted") && m.id.is_empty()
        };
        if !media.iter().any(pending) {
            return false;
        }
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let result = async {
                let client = TeamsClient::new().await?;
                let base = client.ams_url().context("No media store address")?;
                let mut hashes = Vec::new();
                for m in media.iter_mut().filter(|m| pending(m)) {
                    let path = crate::link_gate::file_url_to_path_string(&m.path);
                    let bytes = std::fs::read(&path).context("Reading the picture")?;
                    m.file_size = bytes.len() as u64;
                    let pasted = m.kind == "pasted";
                    let id = client
                        .ams_upload_image(
                            &chat_id,
                            bytes,
                            if pasted { "image.png" } else { "sticker.png" },
                        )
                        .await?;
                    m.url = format!("{base}/v1/objects/{id}/views/imgo");
                    if pasted && let Some(h) = picture_blur_hash(&path) {
                        hashes.push((h, id.clone()));
                    }
                    m.id = id;
                    let _ = std::fs::remove_file(&path);
                }
                anyhow::Ok((media, hashes))
            }
            .await;
            let _ = qt.queue(move |mut this| match result {
                Ok((media, hashes)) => {
                    // Teams lists the pasted pictures in amsreferences
                    // with their BlurHash.
                    let pasted: Vec<String> = media
                        .iter()
                        .filter(|m| m.kind == "pasted")
                        .map(|m| m.id.clone())
                        .collect();
                    if !pasted.is_empty() {
                        this.as_mut().rust_mut().next_ams_refs = pasted;
                        this.as_mut().rust_mut().next_blur_hash = hashes;
                    }
                    then(this, media);
                }
                Err(e) => core_status(QString::from(
                    tr("Couldn't send the picture: %1")
                        .replace("%1", &short_error(&e))
                        .as_str(),
                )),
            });
        });
        true
    }

    pub fn send_rich_media(mut self: Pin<&mut Self>, editor_html: &QString, media_json: &QString) {
        let media: Vec<api::messages::ComposeMedia> =
            serde_json::from_str(&media_json.to_string()).unwrap_or_default();
        let chat_id = self.rust().current_chat_id.to_string();
        let html_in = editor_html.to_string();
        if self
            .as_mut()
            .upload_compose_pictures(chat_id, media.clone(), move |this, media| {
                let json = serde_json::to_string(&media).unwrap_or_default();
                this.send_rich_media(
                    &QString::from(html_in.as_str()),
                    &QString::from(json.as_str()),
                );
            })
        {
            return;
        }
        let (html, mentions) =
            api::messages::teams_html_with_media(&editor_html.to_string(), &media);
        let chat_id = self.rust().current_chat_id.to_string();
        // A Loop component goes even without text.
        if chat_id.is_empty() || (html.trim().is_empty() && self.rust().next_loop.is_none()) {
            return;
        }
        let mentions = if mentions.is_empty() {
            String::new()
        } else {
            serde_json::to_string(&mentions).unwrap_or_default()
        };
        self.enqueue_with(chat_id, html, mentions);
    }

    pub fn refresh_receipts(self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        let shown = self.rust().messages_json.to_string();
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let horizon = async {
                let client = TeamsClient::new().await?;
                api::messages::peer_read_horizon(&client, &chat_id).await
            }
            .await;
            let horizon = match horizon {
                Ok(h) => h,
                Err(e) => {
                    tracing::debug!("read horizons unavailable: {}", short_error(&e));
                    return;
                }
            };
            let Ok(mut timeline) = serde_json::from_str::<Vec<api::messages::MessageView>>(&shown)
            else {
                return;
            };
            api::messages::apply_seen(&mut timeline, horizon);
            let Ok(json) = serde_json::to_string(&timeline) else {
                return;
            };
            if json == shown {
                return;
            }
            tracing::info!("read receipts changed");
            let _ = qt.queue(move |mut this| {
                // The kept timeline too: a message shown from a push
                // redraws from it (TASK-0546).
                if let Some(t) = server_timelines().lock().unwrap().get_mut(&chat_id) {
                    api::messages::apply_seen(t, horizon);
                }
                // Only if the same chat is still open and unchanged meanwhile.
                if this.rust().current_chat_id.to_string() == chat_id
                    && this.rust().messages_json.to_string() == shown
                {
                    this.as_mut()
                        .set_messages_json(QString::from(json.as_str()));
                }
            });
        });
    }
}

/// The last meeting-started notification shown by the system (Teams'
/// toast keys act on it while it is up).
struct MeetingToast {
    at: std::time::Instant,
    chat_id: String,
    chat_name: String,
    join_url: String,
    scheduled: bool,
}

fn last_meeting_toast() -> &'static std::sync::Mutex<Option<MeetingToast>> {
    static LAST: OnceLock<std::sync::Mutex<Option<MeetingToast>>> = OnceLock::new();
    LAST.get_or_init(|| std::sync::Mutex::new(None))
}
