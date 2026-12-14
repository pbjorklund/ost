//! Teams' OS-wide call keys (docs/spec/call-and-meeting-window.md §13,
//! TASK-0620). Teams desktop registers a few of its call shortcuts with the
//! system so they work while another application has the keyboard: go to
//! the sharing toolbar, accept or decline a call ringing in, and join a
//! meeting (or open its chat) from the "meeting started" notification. On
//! Linux the way to do that is the desktop portal's GlobalShortcuts
//! interface: [`listen`] registers OST as its app id, opens a session,
//! binds the keys with Teams' preferred triggers (the desktop may ask the
//! user once, and the user may change them) and reports each activation.
//! Where the portal is missing (or refuses) the keys stay what they always
//! were: application shortcuts, working while an OST window has the
//! keyboard.

use anyhow::{Context, Result};
use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
use futures::StreamExt;

/// A call key Teams makes global: the id OST acts on, the portal's
/// description (shown in the desktop's shortcut settings) and its preferred
/// trigger in the XDG shortcuts notation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CallKey {
    pub id: &'static str,
    pub description: &'static str,
    pub trigger: &'static str,
    /// The key as Qt writes it (the application shortcut it stands for).
    pub sequence: &'static str,
}

/// Teams' global call keys (its Windows key map: class `P` in 504800,
/// marked global): ToggleSharingToolbar, AcceptIncomingCallWithVideo,
/// AcceptIncomingCallWithAudio, RejectIncomingCall, JoinMeetingFromToast
/// and the toast's chat.
pub const CALL_KEYS: &[CallKey] = &[
    CallKey {
        id: "sharing-toolbar",
        description: "Go to the sharing toolbar",
        trigger: "CTRL+SHIFT+space",
        sequence: "Ctrl+Shift+Space",
    },
    CallKey {
        id: "accept-video",
        description: "Accept video call",
        trigger: "CTRL+SHIFT+a",
        sequence: "Ctrl+Shift+A",
    },
    CallKey {
        id: "accept-audio",
        description: "Accept audio call",
        trigger: "CTRL+SHIFT+s",
        sequence: "Ctrl+Shift+S",
    },
    CallKey {
        id: "decline",
        description: "Decline call",
        trigger: "CTRL+SHIFT+d",
        sequence: "Ctrl+Shift+D",
    },
    CallKey {
        id: "join-from-toast",
        description: "Join meeting from meeting started notification",
        trigger: "CTRL+SHIFT+j",
        sequence: "Ctrl+Shift+J",
    },
    CallKey {
        id: "chat-from-toast",
        description: "Open meeting chat from meeting started notification",
        trigger: "CTRL+SHIFT+r",
        sequence: "Ctrl+Shift+R",
    },
];

/// The app id the portal knows OST by (its .desktop file).
pub const APP_ID: &str = "io.github.RandyNorthrup.ost";

/// Bind [`CALL_KEYS`] with the portal and call `activated` with a key's id
/// each time the desktop reports it, until the session ends. `bound` gets
/// the ids the desktop actually bound (the user may have refused some, or
/// given them other keys) once binding is done. Fails when there is no
/// GlobalShortcuts portal.
pub async fn listen(
    bound: impl FnOnce(Vec<String>) + Send,
    activated: impl Fn(String) + Send,
) -> Result<()> {
    // A host (not sandboxed) app names itself first; an older portal
    // without the registry still knows it from its .desktop file.
    if let Ok(id) = ashpd::AppID::try_from(APP_ID) {
        let _ = ashpd::register_host_app(id).await;
    }
    let portal = GlobalShortcuts::new()
        .await
        .context("No GlobalShortcuts portal")?;
    let session = portal
        .create_session(Default::default())
        .await
        .context("GlobalShortcuts session")?;
    let keys: Vec<NewShortcut> = CALL_KEYS
        .iter()
        .map(|k| NewShortcut::new(k.id, k.description).preferred_trigger(k.trigger))
        .collect();
    let reply = portal
        .bind_shortcuts(&session, &keys, None, BindShortcutsOptions::default())
        .await
        .context("BindShortcuts")?
        .response()
        .context("BindShortcuts refused")?;
    bound(
        reply
            .shortcuts()
            .iter()
            .map(|s| s.id().to_string())
            .collect(),
    );
    let mut stream = portal
        .receive_activated()
        .await
        .context("GlobalShortcuts Activated")?;
    // The session lives as long as this loop; its activations are the only
    // ones this connection gets.
    while let Some(a) = stream.next().await {
        activated(a.shortcut_id().to_string());
    }
    drop(session);
    Ok(())
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// Teams' keys, with unique ids and triggers in the XDG notation
    /// (upper-case modifiers joined by "+", then the key's keysym name).
    #[test]
    fn call_keys_are_teams_global_keys() {
        let seqs: Vec<&str> = CALL_KEYS.iter().map(|k| k.sequence).collect();
        assert_eq!(
            seqs,
            [
                "Ctrl+Shift+Space",
                "Ctrl+Shift+A",
                "Ctrl+Shift+S",
                "Ctrl+Shift+D",
                "Ctrl+Shift+J",
                "Ctrl+Shift+R"
            ]
        );
        let mut ids: Vec<&str> = CALL_KEYS.iter().map(|k| k.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CALL_KEYS.len());
        for k in CALL_KEYS {
            let (mods, key) = k.trigger.rsplit_once('+').unwrap();
            assert_eq!(mods, "CTRL+SHIFT");
            assert_eq!(key, key.to_lowercase());
            assert_eq!(key, k.sequence.rsplit('+').next().unwrap().to_lowercase());
        }
    }
}
