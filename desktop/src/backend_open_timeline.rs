use super::*;

impl qobject::ChatBackend {
    /// Draw the open chat's timeline as kept (`server_timelines`), with
    /// what is being sent over it; nothing when that changes nothing.
    pub(in crate::backend) fn publish_open_timeline(mut self: Pin<&mut Self>) {
        let chat_id = self.rust().current_chat_id.to_string();
        if chat_id.is_empty() {
            return;
        }
        // A chat whose timeline could not load still shows what is being sent.
        let timeline = server_timelines()
            .lock()
            .unwrap()
            .get(&chat_id)
            .cloned()
            .unwrap_or_default();
        let Ok(json) = serde_json::to_string(&with_lies(&chat_id, timeline)) else {
            return;
        };
        if self.rust().messages_json.to_string() != json {
            self.as_mut()
                .set_messages_json(QString::from(json.as_str()));
        }
    }

    pub(super) fn recover_chat_details(mut self: Pin<&mut Self>, chat: &str) {
        use chat_logic::details;
        let timelines = server_timelines().lock().unwrap();
        let Some(messages) = timelines.get(chat) else {
            return;
        };
        let preview_changed = !chat.starts_with("48:")
            && self
                .as_mut()
                .rust_mut()
                .chats
                .iter_mut()
                .find(|row| row["id"] == chat)
                .is_some_and(|row| details::fill_preview(row, messages));
        let title = my_mri().and_then(|owner| details::from_timeline(chat, &owner, messages));
        drop(timelines);
        let title_changed = title.as_deref().is_some_and(|title| {
            details::fill_unresolved(&mut self.as_mut().rust_mut().chats, chat, title)
        });
        if title_changed && details::unresolved(&self.rust().current_chat_name.to_string()) {
            self.as_mut()
                .set_current_chat_name(QString::from(title.as_deref().unwrap_or_default()));
        }
        if title_changed || preview_changed {
            self.publish_chats();
        }
    }
}
