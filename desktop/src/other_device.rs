//! "You're in <title> on another device. Want to join on this one?"
//! (TASK-0399): the account's calls on its other devices, read from Teams'
//! user call store (api::active_calls), and the one call every window's
//! banner offers (other_device_call_json).
//!
//! Teams reads the store at start, when the app becomes active again and
//! on SlimCore's ActiveCallStart / ActiveCallEnd pushes. OST reads it at
//! sign-in, when its main window is activated, when a chat push says a
//! call started or ended (event_hub::call_activity), when its own call
//! starts or ends, and once a minute while signed in (the main window's
//! timer), as OST gets no SlimCore pushes.

use super::*;

// Which calls are this device's, apart from the QObject's invokables, so
// it's measured and unit-tested.
#[path = "other_device_logic.rs"]
mod logic;
use logic::*;

impl calling::qobject::CallBackend {
    pub fn refresh_other_device_calls(mut self: Pin<&mut Self>) {
        if !core_signed_in() || self.rust().other_device_reading {
            return;
        }
        self.as_mut().rust_mut().other_device_reading = true;
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let calls = match async {
                let client = TeamsClient::new().await?;
                api::active_calls::user_calls(&client).await
            }
            .await
            {
                Ok(c) => Some(c),
                Err(e) => {
                    tracing::debug!("calls on other devices: {}", short_error(&e));
                    None
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().other_device_reading = false;
                let Some(calls) = calls else { return };
                tracing::info!(calls = calls.len(), "calls on this account's devices");
                this.as_mut().rust_mut().other_device_calls = calls;
                this.as_mut().update_other_device_banner();
            });
        });
    }

    /// A call started or ended somewhere: read the store again shortly
    /// (the push comes before the store has the call).
    pub fn other_device_calls_changed(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let _ = qt.queue(|this| this.refresh_other_device_calls());
        });
    }

    pub fn dismiss_other_device_call(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        if id.is_empty() {
            return;
        }
        self.as_mut().rust_mut().other_device_dismissed.insert(id);
        self.as_mut().update_other_device_banner();
    }

    /// Whether a join of `join_url`'s meeting joins a call this account is
    /// in on another device (Teams' companion selection). A short link
    /// (`…/meet/<ID>`) names no chat: its calendar event's does.
    pub fn in_meeting_elsewhere(self: Pin<&mut Self>, join_url: &QString) -> bool {
        let url = join_url.to_string();
        let (thread, message) = match outgoing::MeetingLink::parse(&url) {
            Some(link) if !link.thread_id.is_empty() => (link.thread_id, link.message_id),
            _ => {
                let events = serde_json::from_str(&calendar::events_json())
                    .unwrap_or(serde_json::Value::Null);
                match api::active_calls::chat_of_link(&events, &url) {
                    Some(chat) => (chat, "0".to_string()),
                    None => return false,
                }
            }
        };
        let (ids, threads) = self.as_ref().own_calls();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        let threads: Vec<&str> = threads.iter().map(String::as_str).collect();
        let found = api::active_calls::call_elsewhere(
            &self.rust().other_device_calls,
            &ids,
            &threads,
            &thread,
            &message,
        )
        .is_some();
        tracing::info!(found, "join: in this meeting on another device?");
        found
    }

    /// This device's calls: their ids (one we placed or joined, one we
    /// answered: a 1:1 call has no thread to tell it by, the main meeting
    /// held while we're in one of its breakout rooms, and the call held
    /// for a waiting one) and the chat
    /// of the call we're in.
    fn own_calls(self: Pin<&Self>) -> (Vec<String>, Vec<String>) {
        // Mirrored from the call slot: a request in flight under its lock
        // doesn't hold up the window.
        let in_call = !calling::call_state().is_empty();
        (
            own_call_ids(&self.rust().call_ids),
            own_threads(in_call, || calling::call_thread_id().to_string()),
        )
    }

    /// The banner's call: the first call in the store that isn't ours here
    /// and wasn't dismissed.
    pub fn update_other_device_banner(self: Pin<&mut Self>) {
        let (ids, threads) = self.as_ref().own_calls();
        let own_ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        let own_threads: Vec<&str> = threads.iter().map(String::as_str).collect();
        let json = api::active_calls::banner_call(
            &self.rust().other_device_calls,
            &own_ids,
            &own_threads,
            &self.rust().other_device_dismissed,
        )
        .and_then(|c| serde_json::to_string(c).ok())
        .unwrap_or_default();
        if calling::other_device_call_json().to_string() != json {
            calling::set_other_device_call_json(QString::from(json.as_str()));
        }
    }
}
