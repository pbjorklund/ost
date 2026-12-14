//! Teams' Share button: when it is disabled, and the tooltip that says why
//! (ShareButton `dk` and its container `mk` in Teams' bundle
//! unified-bar-container-manager, Teams desktop 26304).
//!
//! Disabled (`isScreenShareDisabled`) when any of these holds:
//! - an end-to-end encrypted call or meeting on a client that can't share
//!   under E2EE (`enableVdiE2eeVbssCheck`, VDI only),
//! - the bar's forced disable (on hold, in the lobby…, TASK-0600),
//! - the meeting server-muted our sharing (`isSharingMuted`, only with
//!   `disableShareButtonIfServerMuted`),
//! - the meeting is watermarked or prevents screen capture and this client
//!   can't enforce it (Teams' "audio-only" participants),
//! - the call isn't connected,
//! - we're an attendee and not sharing,
//! - a share started from a chat while the meeting policy's ScreenSharingMode
//!   is Disabled and PowerPoint or document sharing isn't allowed either,
//! - a BYOD room is popped out (`disableShareButtonInBYOD`),
//! - the meeting's organizer is in another organization that blocks
//!   content sharing (`isExternalTenantContentSharingDisabled`),
//! - the policy blocks every way to share (screens, PowerPoint, documents,
//!   Whiteboard and content from camera).
//!
//! The tooltip, first match wins: E2EE (call or meeting), server-muted,
//! attendee, audio-only, external organization, admin-disabled, then "Stop
//! sharing" or "Share content". The other disabled cases keep the plain
//! tooltip (the bar's forced-disable reason replaces it, TASK-0600).
//!
//! Teams' production defaults (config-prod): `disableShareButtonIfServerMuted`
//! false, `enableVdiE2eeVbssCheck` only in VDI, the three camera-sharing
//! flags on for desktop. ECS can change them, so they're inputs here.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What the meeting itself says about sharing
/// (`meetingDetails.meetingCapability` in a join response or update).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MeetingShare {
    /// `enableAppDesktopSharing` is "Disabled" (the organizer's meeting
    /// policy ScreenSharingMode).
    pub screen_sharing_disabled: bool,
    /// `allowPowerPointSharing` (true unless it says false).
    pub ppt_allowed: bool,
    /// `allowWhiteboard` (true unless it says false).
    pub whiteboard_allowed: bool,
    /// `allowDocumentCollaboration` (true unless it says false).
    pub document_collaboration_allowed: bool,
    /// The meeting watermarks shared content or video
    /// (`watermarkScreenShareEnabled`, `watermarkVideoEnabled`).
    pub watermarked: bool,
    /// The meeting prevents screen capture (`preventScreenCapture`).
    pub prevent_screen_capture: bool,
}

impl Default for MeetingShare {
    fn default() -> Self {
        Self {
            screen_sharing_disabled: false,
            ppt_allowed: true,
            whiteboard_allowed: true,
            document_collaboration_allowed: true,
            watermarked: false,
            prevent_screen_capture: false,
        }
    }
}

impl MeetingShare {
    /// From a `meetingCapability` object.
    pub fn from_capability(cap: &serde_json::Map<String, Value>) -> Self {
        let flag = |k: &str| cap.get(k).and_then(Value::as_bool);
        Self {
            screen_sharing_disabled: cap
                .get("enableAppDesktopSharing")
                .and_then(Value::as_str)
                .is_some_and(|m| m.eq_ignore_ascii_case("Disabled")),
            ppt_allowed: flag("allowPowerPointSharing") != Some(false),
            whiteboard_allowed: flag("allowWhiteboard") != Some(false),
            document_collaboration_allowed: flag("allowDocumentCollaboration") != Some(false),
            watermarked: flag("watermarkScreenShareEnabled") == Some(true)
                || flag("watermarkVideoEnabled") == Some(true),
            prevent_screen_capture: flag("preventScreenCapture") == Some(true),
        }
    }
}

/// Teams' calling settings that change the rules (ECS, with the production
/// defaults).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareFlags {
    /// `disableShareButtonIfServerMuted` (false).
    pub disable_if_server_muted: bool,
    /// `enableVdiE2eeVbssCheck` (VDI only: false on desktop).
    pub vdi_e2ee_check: bool,
    /// `enableVideoCameraSharing`, `enableDocumentCameraSharing`,
    /// `enableWhiteboardCameraSharing`: any of them on (desktop: all on).
    pub camera_sharing: bool,
}

impl Default for ShareFlags {
    fn default() -> Self {
        Self {
            disable_if_server_muted: false,
            vdi_e2ee_check: false,
            camera_sharing: true,
        }
    }
}

/// Teams' calling settings as ECS sets them, with the production defaults.
/// (`enableVdiE2eeVbssCheck` applies to VDI clients only, which OST never
/// is.)
pub fn ecs_flags() -> ShareFlags {
    let on = |k: &str, d: bool| {
        crate::api::ecs::setting("calling", k)
            .and_then(|v| v.as_bool())
            .unwrap_or(d)
    };
    ShareFlags {
        disable_if_server_muted: on("disableShareButtonIfServerMuted", false),
        vdi_e2ee_check: false,
        camera_sharing: on("enableVideoCameraSharing", true)
            || on("enableDocumentCameraSharing", true)
            || on("enableWhiteboardCameraSharing", true),
    }
}

/// Everything the Share button's state depends on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShareFacts {
    /// The call is connected.
    pub connected: bool,
    /// We're sharing now.
    pub sharing: bool,
    /// A 1:1 call (Teams' callType "oneToOneCall"), not a meeting.
    pub one_to_one: bool,
    /// Our meeting role is Attendee.
    pub attendee: bool,
    /// The bar disables every control now (on hold, in the lobby…).
    pub force_disabled: bool,
    /// The meeting server-muted our sharing.
    pub sharing_server_muted: bool,
    /// The call or meeting is end-to-end encrypted.
    pub e2ee: bool,
    /// The meeting's organizer is in another organization that blocks
    /// content sharing.
    pub external_tenant_blocked: bool,
    /// The share was started from a chat (Teams' `isScreenshareFromChat`).
    pub from_chat: bool,
    /// A BYOD room is popped out.
    pub byod_popped_out: bool,
    /// The meeting's own sharing settings.
    pub meeting: MeetingShare,
    /// Our meeting policy's ScreenSharingMode is Disabled (Teams'
    /// `screenSharingModePolicy`; the meeting's own value counts too).
    pub policy_screen_sharing_disabled: bool,
    pub flags: ShareFlags,
}

/// Why the Share button says what it says (Teams' string, in its order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShareTip {
    /// "Sharing is not available for VDI E2EE calls."
    E2eeCall,
    /// "Sharing is not available for VDI E2EE meetings."
    E2eeMeeting,
    /// "You don't have permission to share content in this meeting."
    ServerMuted,
    /// "Only meeting organizers and presenters can share"
    AttendeeNotAllowed,
    /// "Screensharing is unavailable for audio-only participants"
    AudioOnly,
    /// "Content sharing isn't available in meetings hosted by another org"
    ExternalTenant,
    /// "Your admin has disabled sharing."
    AdminDisabled,
    /// "Stop sharing"
    StopSharing,
    /// "Share content"
    ShareContent,
}

/// The Share button's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareGate {
    pub disabled: bool,
    pub tip: ShareTip,
}

impl ShareFacts {
    /// Teams' `sharingDisabledForE2eeVDI`.
    fn e2ee_blocked(&self) -> bool {
        self.flags.vdi_e2ee_check && self.e2ee
    }

    /// Teams' `isScreenSharingDisabledFromServerMuted`.
    fn server_muted(&self) -> bool {
        self.flags.disable_if_server_muted && self.sharing_server_muted
    }

    /// Teams' `isScreenSharingDisabledForAudioOnly`: watermarked or capture
    /// protected, and this client can't enforce either.
    fn audio_only(&self) -> bool {
        self.meeting.watermarked || self.meeting.prevent_screen_capture
    }

    /// Teams' `isScreenSharingBlockedByPolicy` (`J`): screens off and
    /// PowerPoint or documents off too.
    fn screens_blocked(&self) -> bool {
        self.screen_sharing_disabled()
            && (!self.meeting.ppt_allowed || !self.meeting.document_collaboration_allowed)
    }

    fn screen_sharing_disabled(&self) -> bool {
        self.policy_screen_sharing_disabled || self.meeting.screen_sharing_disabled
    }

    /// Teams' `isShareTrayBlockedByPolicy` (`ut`): nothing at all to share.
    fn tray_blocked(&self) -> bool {
        self.screen_sharing_disabled()
            && !self.meeting.document_collaboration_allowed
            && !self.meeting.ppt_allowed
            && !self.meeting.whiteboard_allowed
            && !self.flags.camera_sharing
    }

    /// The attendee rule: Teams lets an attendee stop a share they still
    /// have (a role change mid-share).
    fn attendee_blocked(&self) -> bool {
        !self.sharing && self.attendee
    }
}

/// The Share button as Teams decides it.
pub fn gate(f: &ShareFacts) -> ShareGate {
    let disabled = f.e2ee_blocked()
        || f.force_disabled
        || f.server_muted()
        || f.audio_only()
        || !f.connected
        || f.attendee_blocked()
        || (f.from_chat && f.screens_blocked())
        || f.byod_popped_out
        || f.external_tenant_blocked
        || f.tray_blocked();
    let tip = if f.e2ee_blocked() {
        if f.one_to_one {
            ShareTip::E2eeCall
        } else {
            ShareTip::E2eeMeeting
        }
    } else if f.server_muted() {
        ShareTip::ServerMuted
    } else if f.attendee_blocked() {
        ShareTip::AttendeeNotAllowed
    } else if f.audio_only() {
        ShareTip::AudioOnly
    } else if f.external_tenant_blocked {
        ShareTip::ExternalTenant
    } else if f.tray_blocked() {
        ShareTip::AdminDisabled
    } else if f.sharing {
        ShareTip::StopSharing
    } else {
        ShareTip::ShareContent
    };
    ShareGate { disabled, tip }
}

/// The meeting's sharing settings in a join response or update, if it
/// carries its `meetingCapability`.
pub fn meeting_share(json: &Value) -> Option<MeetingShare> {
    [
        "/meetingDetails/meetingCapability",
        "/conversationResponse/meetingDetails/meetingCapability",
        "/conversationUpdate/meetingDetails/meetingCapability",
        "/conversation/meetingDetails/meetingCapability",
        "/body/meetingDetails/meetingCapability",
        "/body/conversationUpdate/meetingDetails/meetingCapability",
    ]
    .iter()
    .find_map(|p| json.pointer(p))
    .and_then(Value::as_object)
    .map(MeetingShare::from_capability)
}

/// Whether a roster update says the meeting server-muted our sharing (our
/// endpoint's `applicationsharing-video` stream is serverMuted); None when
/// the update doesn't list that stream of ours.
pub fn own_sharing_server_muted(json: &Value, endpoint_id: &str) -> Option<bool> {
    if !json
        .get("callAgentPath")?
        .as_str()?
        .starts_with("conversation/rosterUpdate")
    {
        return None;
    }
    json.pointer("/body/participants")?
        .as_object()?
        .values()
        .filter_map(|p| p.pointer(&format!("/endpoints/{endpoint_id}/call/mediaStreams")))
        .filter_map(Value::as_array)
        .flatten()
        .find(|m| m.get("type").and_then(Value::as_str) == Some("applicationsharing-video"))
        .map(|m| {
            m.get("serverMuted")
                .and_then(Value::as_bool)
                .unwrap_or(false)
        })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use serde_json::json;

    fn live() -> ShareFacts {
        ShareFacts {
            connected: true,
            ..Default::default()
        }
    }

    fn check(f: &ShareFacts, disabled: bool, tip: ShareTip) {
        assert_eq!(gate(f), ShareGate { disabled, tip }, "{f:?}");
    }

    #[test]
    fn a_connected_presenter_can_share_and_stop() {
        check(&live(), false, ShareTip::ShareContent);
        let mut f = live();
        f.sharing = true;
        check(&f, false, ShareTip::StopSharing);
    }

    #[test]
    fn not_connected_or_forced_off_keeps_the_plain_tip() {
        check(&ShareFacts::default(), true, ShareTip::ShareContent);
        let mut f = live();
        f.force_disabled = true;
        check(&f, true, ShareTip::ShareContent);
        let mut f = live();
        f.byod_popped_out = true;
        check(&f, true, ShareTip::ShareContent);
    }

    #[test]
    fn attendees_cant_share_but_can_stop_a_share_they_have() {
        let mut f = live();
        f.attendee = true;
        check(&f, true, ShareTip::AttendeeNotAllowed);
        f.sharing = true;
        check(&f, false, ShareTip::StopSharing);
    }

    #[test]
    fn server_mute_counts_only_with_its_flag() {
        let mut f = live();
        f.sharing_server_muted = true;
        check(&f, false, ShareTip::ShareContent);
        f.flags.disable_if_server_muted = true;
        check(&f, true, ShareTip::ServerMuted);
        // Ahead of the attendee reason.
        f.attendee = true;
        check(&f, true, ShareTip::ServerMuted);
    }

    #[test]
    fn e2ee_counts_only_with_the_vdi_check_and_comes_first() {
        let mut f = live();
        f.e2ee = true;
        check(&f, false, ShareTip::ShareContent);
        f.flags.vdi_e2ee_check = true;
        f.attendee = true;
        f.flags.disable_if_server_muted = true;
        f.sharing_server_muted = true;
        check(&f, true, ShareTip::E2eeMeeting);
        f.one_to_one = true;
        check(&f, true, ShareTip::E2eeCall);
    }

    #[test]
    fn watermark_or_capture_protection_is_audio_only_after_the_attendee_rule() {
        let mut f = live();
        f.meeting.watermarked = true;
        check(&f, true, ShareTip::AudioOnly);
        let mut f = live();
        f.meeting.prevent_screen_capture = true;
        check(&f, true, ShareTip::AudioOnly);
        f.attendee = true;
        check(&f, true, ShareTip::AttendeeNotAllowed);
    }

    #[test]
    fn another_orgs_block_comes_after_audio_only() {
        let mut f = live();
        f.external_tenant_blocked = true;
        check(&f, true, ShareTip::ExternalTenant);
        f.meeting.watermarked = true;
        check(&f, true, ShareTip::AudioOnly);
    }

    #[test]
    fn policy_blocks_the_tray_only_when_nothing_is_left_to_share() {
        let mut f = live();
        f.policy_screen_sharing_disabled = true;
        // PowerPoint, documents, Whiteboard and the camera remain.
        check(&f, false, ShareTip::ShareContent);
        f.meeting.ppt_allowed = false;
        f.meeting.document_collaboration_allowed = false;
        f.meeting.whiteboard_allowed = false;
        // Content from camera remains (desktop's default).
        check(&f, false, ShareTip::ShareContent);
        f.flags.camera_sharing = false;
        check(&f, true, ShareTip::AdminDisabled);
        // The meeting's own setting counts like the policy.
        f.policy_screen_sharing_disabled = false;
        f.meeting.screen_sharing_disabled = true;
        check(&f, true, ShareTip::AdminDisabled);
    }

    #[test]
    fn a_share_from_chat_is_blocked_with_screens_and_ppt_or_documents_off() {
        let mut f = live();
        f.from_chat = true;
        f.policy_screen_sharing_disabled = true;
        check(&f, false, ShareTip::ShareContent);
        f.meeting.ppt_allowed = false;
        check(&f, true, ShareTip::ShareContent);
        f.meeting.ppt_allowed = true;
        f.meeting.document_collaboration_allowed = false;
        check(&f, true, ShareTip::ShareContent);
        // Not from a chat: the same policy doesn't block it.
        f.from_chat = false;
        check(&f, false, ShareTip::ShareContent);
    }

    #[test]
    fn reads_the_meetings_sharing_settings() {
        let j = json!({"meetingDetails": {"meetingCapability": {
            "enableAppDesktopSharing": "Disabled", "allowPowerPointSharing": false,
            "allowWhiteboard": true, "watermarkScreenShareEnabled": true}}});
        let m = meeting_share(&j).unwrap();
        assert!(m.screen_sharing_disabled && !m.ppt_allowed && m.whiteboard_allowed);
        assert!(m.document_collaboration_allowed && m.watermarked && !m.prevent_screen_capture);
        let j = json!({"body": {"conversationUpdate": {"meetingDetails": {"meetingCapability": {
            "enableAppDesktopSharing": "Desktop", "preventScreenCapture": true}}}}});
        let m = meeting_share(&j).unwrap();
        assert!(!m.screen_sharing_disabled && m.prevent_screen_capture && !m.watermarked);
        assert_eq!(meeting_share(&json!({"body": {}})), None);
        assert_eq!(
            MeetingShare::from_capability(&serde_json::Map::new()),
            MeetingShare::default()
        );
    }

    #[test]
    fn reads_our_sharing_server_mute_from_a_roster_update() {
        let j = json!({"callAgentPath": "conversation/rosterUpdate", "body": {"participants": {
            "8:orgid:a": {"endpoints": {"ep1": {"call": {"mediaStreams": [
                {"type": "audio", "serverMuted": false},
                {"type": "applicationsharing-video", "serverMuted": true}]}}}}}}});
        assert_eq!(own_sharing_server_muted(&j, "ep1"), Some(true));
        assert_eq!(own_sharing_server_muted(&j, "ep2"), None);
        let other = json!({"callAgentPath": "conversation/update", "body": {}});
        assert_eq!(own_sharing_server_muted(&other, "ep1"), None);
    }

    #[test]
    fn facts_round_trip_through_json_with_defaults() {
        let f: ShareFacts = serde_json::from_str(r#"{"connected":true,"attendee":true}"#).unwrap();
        assert!(
            f.meeting.ppt_allowed && f.flags.camera_sharing && !f.flags.disable_if_server_muted
        );
        assert_eq!(gate(&f).tip, ShareTip::AttendeeNotAllowed);
        assert_eq!(
            serde_json::to_string(&gate(&f)).unwrap(),
            r#"{"disabled":true,"tip":"attendeeNotAllowed"}"#
        );
    }
}

#[cfg(test)]
#[path = "share_gate_ecs_tests.rs"]
mod ecs_tests;
