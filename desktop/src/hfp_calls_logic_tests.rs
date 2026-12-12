//! The headset call service's decisions (hfp_calls_logic.rs).

use super::*;

#[test]
fn only_this_users_gateway_controls_calls() {
    assert!(is_gateway(1000, "wireplumber\n", Some(1000)));
    assert!(is_gateway(1000, "pipewire", Some(1000)));
    // Another user's gateway, and other programs of this user (Plasma's
    // modem watcher, a script), don't.
    assert!(!is_gateway(1001, "wireplumber", Some(1000)));
    assert!(!is_gateway(1000, "kded6", Some(1000)));
    assert!(!is_gateway(0, "NetworkManager", Some(1000)));
    assert!(!is_gateway(1000, "wireplumber", None));
}

/// A bus's refused update is logged and the service goes on.
#[test]
fn a_refused_update_is_logged_not_fatal() {
    assert!(logged(BusKind::System, "add call", Ok(())));
    assert!(!logged(
        BusKind::Session,
        "end call",
        Err(zbus::Error::Failure("timed out".into()))
    ));
}

#[test]
fn caller_id_is_safe_for_clip() {
    assert_eq!(caller_id("OST \"Test\" 1\n"), "OST Test 1");
    assert_eq!(caller_id(&"x".repeat(40)).len(), 32);
}

#[test]
fn blocked_reasons_point_to_the_setup() {
    assert!(
        Blocked::NotAllowed
            .describe(BusKind::System)
            .contains("install-hfp-calls.sh")
    );
    assert!(
        Blocked::HeldBy("ModemManager (pid 9)".into())
            .describe(BusKind::System)
            .contains("ModemManager (pid 9)")
    );
}

/// OST's call as ModemManager's: a ringing call added incoming, answered
/// (accepted), held and ended; a placed one added outgoing.
#[test]
fn osts_call_becomes_modemmanagers_call_states() {
    assert_eq!(call_step(None, None, true), CallStep::Nothing);
    assert_eq!(
        call_step(None, Some(mm::CALL_STATE_RINGING_IN), true),
        CallStep::Add {
            state: mm::CALL_STATE_RINGING_IN,
            direction: mm::CALL_DIRECTION_INCOMING,
            reason: mm::REASON_INCOMING_NEW,
        }
    );
    assert_eq!(
        call_step(None, Some(mm::CALL_STATE_DIALING), false),
        CallStep::Add {
            state: mm::CALL_STATE_DIALING,
            direction: mm::CALL_DIRECTION_OUTGOING,
            reason: mm::REASON_OUTGOING_STARTED,
        }
    );
    assert_eq!(
        call_step(
            Some(mm::CALL_STATE_RINGING_IN),
            Some(mm::CALL_STATE_ACTIVE),
            true
        ),
        CallStep::Change {
            old: mm::CALL_STATE_RINGING_IN,
            state: mm::CALL_STATE_ACTIVE,
            reason: mm::REASON_ACCEPTED,
        }
    );
    assert_eq!(
        call_step(Some(mm::CALL_STATE_ACTIVE), Some(mm::CALL_STATE_HELD), true),
        CallStep::Change {
            old: mm::CALL_STATE_ACTIVE,
            state: mm::CALL_STATE_HELD,
            reason: 0,
        }
    );
    assert_eq!(
        call_step(
            Some(mm::CALL_STATE_ACTIVE),
            Some(mm::CALL_STATE_ACTIVE),
            true
        ),
        CallStep::Nothing
    );
    assert_eq!(
        call_step(Some(mm::CALL_STATE_ACTIVE), None, false),
        CallStep::End {
            old: mm::CALL_STATE_ACTIVE
        }
    );
}

/// The modem the gateway reads: registered, OST's, with Voice.
#[test]
fn the_modem_is_osts() {
    let ifaces = modem_interfaces();
    assert_eq!(ifaces.len(), 3);
    let modem = &ifaces["org.freedesktop.ModemManager1.Modem"];
    assert_eq!(
        i32::try_from(modem["State"].try_clone().unwrap()).unwrap(),
        mm::MODEM_STATE_REGISTERED
    );
    assert_eq!(
        String::try_from(modem["Manufacturer"].try_clone().unwrap()).unwrap(),
        "OST"
    );
    assert_eq!(modem.len(), 7);
    let gpp = &ifaces["org.freedesktop.ModemManager1.Modem.Modem3gpp"];
    assert_eq!(
        u32::try_from(gpp["RegistrationState"].try_clone().unwrap()).unwrap(),
        mm::REGISTRATION_HOME
    );
    assert!(ifaces["org.freedesktop.ModemManager1.Modem.Voice"].is_empty());
}

/// Asking for ModemManager's name: ours, someone else's, refused by the
/// bus's policy, or failed.
#[test]
fn what_asking_for_the_name_came_to() {
    use zbus::fdo::RequestNameReply as R;
    assert_eq!(name_outcome(Ok(R::PrimaryOwner)), NameOutcome::Owned);
    assert_eq!(name_outcome(Ok(R::AlreadyOwner)), NameOutcome::Owned);
    assert_eq!(name_outcome(Ok(R::Exists)), NameOutcome::Held);
    assert_eq!(name_outcome(Ok(R::InQueue)), NameOutcome::Held);
    let denied = zbus::Error::FDO(Box::new(zbus::fdo::Error::AccessDenied("no".into())));
    assert!(access_denied(&denied));
    assert_eq!(
        name_outcome(Err(denied)),
        NameOutcome::Blocked(Blocked::NotAllowed)
    );
    assert_eq!(
        name_outcome(Err(zbus::Error::Failure("bus gone".into()))),
        NameOutcome::Blocked(Blocked::Failed("bus gone".into()))
    );
    assert!(!access_denied(&zbus::Error::Failure("x".into())));
}

/// Why the headset's buttons aren't offered, bus by bus.
#[test]
fn why_the_buttons_arent_offered() {
    assert!(not_offered(None, BusKind::System).contains("bluez5.hfphsp-backend-native-modem"));
    assert!(not_offered(None, BusKind::Session).contains("contrib/pipewire"));
    assert_eq!(
        not_offered(Some(&Blocked::NotAllowed), BusKind::Session),
        "Session bus: the session bus refused the name"
    );
    assert_eq!(
        not_offered(Some(&Blocked::Failed("boom".into())), BusKind::System),
        "System bus: boom"
    );
    assert!(
        Blocked::HeldBy("x (pid 1)".into())
            .describe(BusKind::Session)
            .contains("session bus")
    );
}
