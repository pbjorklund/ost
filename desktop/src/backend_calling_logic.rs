//! The Calling domain's decisions, apart from its Qt glue
//! (backend_calling.rs), so they're unit-tested.

use serde_json::Value;
use teams_cli::calling::webrtc_audio::Reoffer;

/// What the answer to a re-offer of ours does (`reoffer_reply`), from what
/// it changed, whether the call took it and the share that waited for it
/// (`S`: its capture, kept whole to start it).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ReofferStep<S> {
    /// Our screen: start the share that waited; sharing shows on.
    StartShare(S),
    /// Our camera: start it; camera shows on (one that doesn't start counts
    /// as Teams counts a busy camera: `camera_start_failed`).
    StartCamera,
    /// Nothing to start; what the window shows now: (camera, sharing).
    Show(Option<bool>, Option<bool>),
    /// The call didn't take what we asked for: the window says so.
    Refused(&'static str),
    /// Spatial audio's renegotiation (each speaker's own audio asked for or
    /// given up): logged, nothing shown.
    Unmixed { asked: bool, taken: bool },
}

/// [`ReofferStep`] for an answer: `taken` whether the call took the change,
/// `share` the share waiting for it, if any.
pub(crate) fn reoffer_step<S>(reoffer: Reoffer, taken: bool, share: Option<S>) -> ReofferStep<S> {
    match (reoffer, taken, share) {
        (Reoffer::Share(true), true, Some(share)) => ReofferStep::StartShare(share),
        (Reoffer::Share(true), _, _) => ReofferStep::Refused("The call didn't take your screen"),
        (Reoffer::Share(false), _, _) => ReofferStep::Show(None, Some(false)),
        (Reoffer::Camera(true), true, _) => ReofferStep::StartCamera,
        (Reoffer::Camera(true), false, _) => {
            ReofferStep::Refused("The call didn't take your camera")
        }
        (Reoffer::Camera(false), _, _) => ReofferStep::Show(Some(false), None),
        (Reoffer::Unmixed(asked), taken, _) => ReofferStep::Unmixed { asked, taken },
    }
}

/// Spatial audio's placements: each tile QML placed ([{id, x, y}]) as
/// (its audio source, x, y), for the people whose source `source_of`
/// knows; tiles without one, or without both coordinates, are left out.
pub(crate) fn spatial_placements(
    tiles: &[Value],
    source_of: impl Fn(&str) -> Option<u32>,
) -> Vec<(u32, f32, f32)> {
    tiles
        .iter()
        .filter_map(|p| {
            let id = p.get("id")?.as_str()?;
            let source = source_of(id)?;
            let num = |k: &str| p.get(k).and_then(Value::as_f64).map(|v| v as f32);
            Some((source, num("x")?, num("y")?))
        })
        .collect()
}

/// Teams' code for a transfer's completion link: the transferred call
/// connected.
pub(crate) const TRANSFER_CONNECTED: u64 = 0;
/// Teams' code for a transfer's completion link: placing the call failed.
pub(crate) const TRANSFER_FAILED: u64 = 500;

/// The call a transfer to us places (Teams' transfer request, a call event
/// naming the target): in our 1:1 chat with the target (`my_oid` ours), with
/// the transferor and its transfer context, which the new call's invitation
/// carries back.
pub(crate) fn transfer_call(
    my_oid: &str,
    request: &teams_cli::calling::incoming::TransferRequest,
) -> (String, teams_cli::calling::signaling::CallExtras) {
    let target_oid = teams_cli::identity::work_object_id(&request.target_mri).unwrap_or_default();
    let chat =
        teams_cli::calling::outgoing::one_to_one_chat_id(my_oid, target_oid).unwrap_or_default();
    let extras = teams_cli::calling::signaling::CallExtras {
        transferor: Some(request.transferor.clone()),
        transfer_context: request.transfer_context.clone(),
        unpark_code: None,
        voicemail: None,
        personal_attendant: false,
    };
    (chat, extras)
}

/// Who the window names for the call we were transferred into: the target
/// the request names, else (Teams' request may not name it) who answered,
/// else nobody.
pub(crate) fn transferred_peer(target_name: &str, answered_by: Option<&str>) -> String {
    Some(target_name)
        .filter(|n| !n.trim().is_empty())
        .or(answered_by)
        .unwrap_or_default()
        .to_string()
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn a_reoffers_answer_starts_what_the_call_took_and_shows_the_rest() {
        use ReofferStep::*;
        // Our screen: the share that waited starts only when the call took
        // it; without one waiting, or not taken, it's refused.
        assert_eq!(
            reoffer_step(Reoffer::Share(true), true, Some(7)),
            StartShare(7)
        );
        let screen = Refused("The call didn't take your screen");
        assert_eq!(reoffer_step(Reoffer::Share(true), true, None::<u8>), screen);
        assert_eq!(reoffer_step(Reoffer::Share(true), false, Some(7)), screen);
        // Sharing off shows off, taken or not (a share waiting is let go).
        assert_eq!(
            reoffer_step(Reoffer::Share(false), false, Some(7)),
            Show(None, Some(false))
        );
        assert_eq!(
            reoffer_step(Reoffer::Share(false), true, None::<u8>),
            Show(None, Some(false))
        );
        // Our camera: started only when taken; off shows off.
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), true, Some(7)),
            StartCamera
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(true), false, None::<u8>),
            Refused("The call didn't take your camera")
        );
        assert_eq!(
            reoffer_step(Reoffer::Camera(false), false, None::<u8>),
            Show(Some(false), None)
        );
        // Spatial audio: as asked and taken, nothing started.
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(true), false, Some(7)),
            Unmixed {
                asked: true,
                taken: false
            }
        );
        assert_eq!(
            reoffer_step(Reoffer::Unmixed(false), true, None::<u8>),
            Unmixed {
                asked: false,
                taken: true
            }
        );
    }
    use serde_json::json;

    #[test]
    fn placements_need_a_source_and_both_coordinates() {
        let tiles = [
            json!({"id": "8:orgid:a", "x": -0.5, "y": 0.25}),
            json!({"id": "8:orgid:b", "x": 0.5}),
            json!({"id": "8:orgid:c", "x": 0.0, "y": 0.0}),
            json!({"x": 1.0, "y": 1.0}),
        ];
        let source = |id: &str| match id {
            "8:orgid:a" => Some(7),
            "8:orgid:b" => Some(8),
            _ => None,
        };
        assert_eq!(spatial_placements(&tiles, source), [(7, -0.5, 0.25)]);
        assert!(spatial_placements(&[], source).is_empty());
    }

    fn request(target: &str, name: &str) -> teams_cli::calling::incoming::TransferRequest {
        teams_cli::calling::incoming::TransferRequest {
            target_mri: target.into(),
            target_name: name.into(),
            transferor: json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}),
            transfer_context: Some(json!({"replaces": "call-1"})),
            park_type: None,
            acceptance_link: None,
            completion_link: None,
        }
    }

    #[test]
    fn a_transfer_calls_the_target_in_our_chat_with_the_transferor() {
        let me = "11111111-2222-3333-4444-555555555555";
        let target = "66666666-7777-8888-9999-000000000000";
        let (chat, extras) = transfer_call(me, &request(&format!("8:orgid:{target}"), "Ann"));
        assert_eq!(
            chat,
            teams_cli::calling::outgoing::one_to_one_chat_id(me, target).unwrap()
        );
        assert_eq!(
            extras.transferor,
            Some(json!({"details": {"id": "8:orgid:t"}, "authorizationToken": "tok"}))
        );
        assert_eq!(extras.transfer_context, Some(json!({"replaces": "call-1"})));
        assert!(extras.unpark_code.is_none() && extras.voicemail.is_none());
        assert!(!extras.personal_attendant);
        // A target that isn't a work account (a phone number): no chat.
        let (chat, _) = transfer_call(me, &request("4:+15551234567", ""));
        assert_eq!(chat, "");
    }

    #[test]
    fn the_transferred_call_is_named_for_its_target_else_who_answered() {
        assert_eq!(transferred_peer("Ann Lee", Some("Bob")), "Ann Lee");
        assert_eq!(transferred_peer("  ", Some("Bob")), "Bob");
        assert_eq!(transferred_peer("", None), "");
        assert_eq!((TRANSFER_CONNECTED, TRANSFER_FAILED), (0, 500));
    }
}
