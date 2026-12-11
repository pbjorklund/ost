use serde_json::Value;
use teams_cli::{api::messages::MessageView, calling::outgoing};

pub(in crate::backend) fn unresolved(name: &str) -> bool {
    name == teams_cli::i18n::tr_id("Unknown", "messaging:k7k6gmhup")
}

/// The peer's most recent usable byline, not simply the last person to speak.
/// Match the participant encoded in the direct chat ID before trusting a name.
pub(in crate::backend) fn from_timeline(
    chat: &str,
    owner: &str,
    messages: &[MessageView],
) -> Option<String> {
    let oid = teams_cli::identity::work_object_id(owner)?;
    let peer = outgoing::callee_mri_for_chat(chat, oid)?;
    if peer.eq_ignore_ascii_case(owner) {
        return None;
    }
    messages.iter().rev().find_map(|m| {
        let name = m.sender.trim();
        (!m.deleted
            && !m.mine
            && m.kind == "message"
            && m.sender_mri.eq_ignore_ascii_case(&peer)
            && !name.is_empty()
            && !unresolved(name))
        .then(|| name.to_owned())
    })
}

pub(in crate::backend) fn fill_unresolved(rows: &mut [Value], chat: &str, title: &str) -> bool {
    let Some(row) = rows.iter_mut().find(|row| {
        row["id"] == chat && row["isGroup"] == false && row["name"].as_str().is_some_and(unresolved)
    }) else {
        return false;
    };
    row["name"] = Value::String(title.to_owned());
    true
}

/// Do not replace intentional system previews or show deleted messages.
fn preview_missing(row: &Value) -> bool {
    row["previewSystem"] != true && row["preview"].as_str().is_none_or(|s| s.trim().is_empty())
}

pub(in crate::backend) fn fill_preview(row: &mut Value, messages: &[MessageView]) -> bool {
    if !preview_missing(row) {
        return false;
    }
    let Some(m) = messages
        .iter()
        .rev()
        .find(|m| m.kind == "message" && !m.deleted && !m.text.trim().is_empty())
    else {
        return false;
    };
    row["preview"] = Value::String(m.text.chars().take(80).collect());
    row["sender"] = Value::String(m.sender.clone());
    row["time"] = Value::String(m.time.clone());
    true
}

/// Keep a verified title across relaunches without a separate name cache.
pub(in crate::backend) fn from_cache(
    client: &teams_cli::api::client::TeamsClient,
    chat: &str,
    title: &str,
) -> String {
    if !chat.ends_with("@unq.gbl.spaces") || !unresolved(title) {
        return title.to_owned();
    }
    let Some(owner) = client.self_mri() else {
        return title.to_owned();
    };
    crate::timeline_cache::load(chat, &owner)
        .and_then(|timeline| from_timeline(chat, &owner, &timeline))
        .unwrap_or_else(|| title.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ME: &str = "8:orgid:11111111-2222-3333-4444-555555555555";
    const PEER: &str = "8:orgid:aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    const CHAT: &str = "19:11111111-2222-3333-4444-555555555555_aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee@unq.gbl.spaces";

    fn message(sender_mri: &str, sender: &str) -> MessageView {
        MessageView {
            sender_mri: sender_mri.into(),
            sender: sender.into(),
            kind: "message".into(),
            ..Default::default()
        }
    }

    #[test]
    fn direct_chat_learns_the_verified_peer_even_if_you_spoke_last() {
        let timeline = [
            message(PEER, "Other Person"),
            MessageView {
                deleted: true,
                ..message(PEER, "Deleted")
            },
            message("8:orgid:unrelated", "Not a participant"),
            message(ME, "Your Name"),
        ];
        assert_eq!(
            from_timeline(CHAT, ME, &timeline).as_deref(),
            Some("Other Person")
        );
        assert_eq!(from_timeline(CHAT, ME, &timeline[1..]), None);
        assert_eq!(from_timeline(CHAT, PEER, &[message(PEER, "My Name")]), None);
        assert_eq!(from_timeline("19:group@thread.v2", ME, &timeline), None);
    }

    #[test]
    fn a_missing_preview_uses_the_last_visible_message_and_its_timestamp() {
        let history = [
            MessageView {
                text: "Previous message".into(),
                time: "earlier".into(),
                ..message(PEER, "Peer")
            },
            MessageView {
                deleted: true,
                text: "Never display deleted text".into(),
                ..message(ME, "You")
            },
        ];
        let mut row = json!({"preview": null, "time": "later"});
        assert!(fill_preview(&mut row, &history));
        assert_eq!(row["preview"], "Previous message");
        assert_eq!(row["sender"], "Peer");
        assert_eq!(row["time"], "earlier");
        assert!(!fill_preview(&mut row, &history));
        let mut suppressed = json!({"previewSystem": true, "preview": ""});
        assert!(!fill_preview(&mut suppressed, &history));
    }

    #[test]
    fn a_recovered_name_only_replaces_an_unresolved_direct_chat_title() {
        let unknown = teams_cli::i18n::tr_id("Unknown", "messaging:k7k6gmhup");
        let mut rows = [json!({"id": CHAT, "isGroup": false, "name": unknown})];
        assert!(fill_unresolved(&mut rows, CHAT, "Other Person"));
        assert!(!fill_unresolved(&mut rows, CHAT, "Do not overwrite"));
        assert_eq!(rows[0]["name"], "Other Person");
    }
}
