//! The call bar's controls in the cases the bar's tests don't reach: a
//! personal account's hidden controls, a 1:1 call on hold or parkable,
//! raise hands in the reactions menu, a personal 1:1 recording, the green
//! room's buttons.

use super::*;

fn facts() -> Facts {
    Facts::default()
}

#[test]
fn a_personal_accounts_hidden_controls_stay_hidden() {
    let f = Facts {
        personal: true,
        scheduled: true,
        organizer: true,
        ..facts()
    };
    assert!(!f.shows("OrganizerControlButton"));
    assert!(!f.shows("MeetingDetailsButton"));
    assert!(f.shows("ChatButton"), "a control a personal account has");
    // Teams for personal use offers Record in 1:1 calls.
    let p2p = Facts {
        personal: true,
        p2p: true,
        ..facts()
    };
    assert!(p2p.shows("RecordingButton"));
    assert!(
        !Facts {
            p2p: true,
            ..facts()
        }
        .shows("RecordingButton")
    );
}

#[test]
fn a_one_to_one_call_holds_resumes_transfers_and_parks() {
    let on = Facts {
        p2p: true,
        can_park: true,
        ..facts()
    };
    assert!(on.shows("HoldButton"));
    assert!(!on.shows("ResumeButton"));
    assert!(on.shows("CallParkButton"));
    assert!(on.shows("CallTransferButtonV2"));
    let held = Facts {
        on_hold: true,
        ..on.clone()
    };
    assert!(held.shows("ResumeButton"));
    assert!(!held.shows("HoldButton"));
    assert!(!held.shows("CallParkButton"));
    let no_park = Facts {
        can_park: false,
        ..on.clone()
    };
    assert!(!no_park.shows("CallParkButton"));
    // Not a 1:1 call: none of them.
    let group = facts();
    for c in [
        "HoldButton",
        "ResumeButton",
        "CallParkButton",
        "CallTransferButtonV2",
    ] {
        assert!(!group.shows(c), "{c}");
    }
}

#[test]
fn raise_hands_moves_into_the_reactions_menu_with_the_new_controls() {
    let meeting = Facts {
        scheduled: true,
        reactions: true,
        ..facts()
    };
    assert!(meeting.shows("RaiseHandsButton"));
    assert!(meeting.shows("ReactionButton"));
    let centered = Facts {
        centered: true,
        ..meeting.clone()
    };
    assert!(!centered.shows("RaiseHandsButton"));
    let no_reactions = Facts {
        centered: true,
        reactions: false,
        ..meeting
    };
    assert!(no_reactions.shows("RaiseHandsButton"));
}

#[test]
fn the_green_rooms_start_and_end_are_for_presenters() {
    let prelive = Facts {
        event_phase: "prelive".into(),
        green_room: true,
        ..facts()
    };
    assert!(prelive.shows("StagingRoomStartMeetingButton"));
    assert!(!prelive.shows("StagingRoomEndMeetingButton"));
    let attendee = Facts {
        attendee: true,
        ..prelive.clone()
    };
    assert!(!attendee.shows("StagingRoomStartMeetingButton"));
    let no_green = Facts {
        green_room: false,
        ..prelive
    };
    assert!(!no_green.shows("StagingRoomStartMeetingButton"));
    let live = Facts {
        event_phase: "active".into(),
        ..facts()
    };
    assert!(live.shows("StagingRoomEndMeetingButton"));
    assert!(
        !Facts {
            attendee: true,
            ..live
        }
        .shows("StagingRoomEndMeetingButton")
    );
}
