// An Activity item's ··· menu, as Teams 26304's feed processors build it
// (worker getSupportedActions and Fu; measured on testpc2 2026-12-09).
// ActivityView.qml words the keys. `node --test desktop/tests/`.

/// The menu's rows for an item (ActivityItem JSON): keys in order, a
/// divider as "-".
///  - every item: "read" (Mark as unread / read) and "remove";
///  - a missed call: "callBack" and "chat" before "remove", and no read row;
///  - a reaction: | "settings", "offReactions";
///  - an @mention of a channel or a team: | "settings", "offMentions";
///  - an app's activity (Calendar's too): | "settings", "offApp".
export function menuFor(item) {
    const type = String(item.activity_type || "");
    const sub = String(item.activity_subtype || "").toLowerCase();
    if (item.kind === "missedCall") return ["callBack", "chat", "remove"];
    const rows = ["read", "remove"];
    if (type === "reaction" || type === "reactionInChat") rows.push("-", "settings", "offReactions");
    else if (type === "mention" && (sub === "channel" || sub === "team")) rows.push("-", "settings", "offMentions");
    else if (type === "msGraph" && item.app_name) rows.push("-", "settings", "offApp");
    return rows;
}

/// The Settings ▸ Notifications and activity keys a turn-off sets to Off
/// (Teams' muteContextualSettings: Like and LikeInChat_v2; the channel and
/// team mentions).
export function turnOffKeys(key) {
    return key === "offReactions" ? ["Like", "LikeInChat_v2"]
        : key === "offMentions" ? ["Mention_Team", "Visible_ChannelMention_v2"] : [];
}
