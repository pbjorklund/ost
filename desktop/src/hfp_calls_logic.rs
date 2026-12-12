//! The headset call service's decisions (hfp_calls.rs), apart from the
//! D-Bus I/O on the system and session buses that runs them, so they're
//! measured and unit-tested: whose commands count, the caller id, what the
//! modem shows, how OST's call becomes ModemManager's call states, what
//! asking for ModemManager's name came to, and why the headset's buttons
//! aren't offered.

use super::*;

/// The processes PipeWire's bluez5 plugin (the HFP gateway) runs in:
/// WirePlumber's Bluetooth monitor, PipeWire itself in custom setups, or
/// the old media session.
const GATEWAY_PROCESSES: &[&str] = &["wireplumber", "pipewire", "pipewire-media-session"];

/// Whether `uid` and the process name `comm` are this user's PipeWire
/// gateway.
pub(super) fn is_gateway(uid: u32, comm: &str, own: Option<u32>) -> bool {
    own == Some(uid) && GATEWAY_PROCESSES.contains(&comm.trim())
}

/// The headset's caller id: PipeWire passes it on in +CLIP, quoted.
pub(super) fn caller_id(peer: &str) -> String {
    peer.chars()
        .filter(|c| *c != '"' && !c.is_control())
        .take(32)
        .collect()
}

/// ModemManager's object list as the gateway reads it: OST's modem with
/// its Modem, Modem3gpp and (call-less) Voice interfaces.
pub(super) fn modem_interfaces() -> HashMap<String, HashMap<String, OwnedVariant>> {
    fn v<'a>(x: impl Into<zbus::Variant<'a>>) -> Option<OwnedVariant> {
        OwnedVariant::try_from(x.into()).ok()
    }
    let props = |list: Vec<(&str, Option<OwnedVariant>)>| -> HashMap<String, OwnedVariant> {
        list.into_iter()
            .filter_map(|(k, x)| Some((k.to_string(), x?)))
            .collect()
    };
    let mut ifaces = HashMap::new();
    ifaces.insert(
        "org.freedesktop.ModemManager1.Modem".to_string(),
        props(vec![
            ("State", v(mm::MODEM_STATE_REGISTERED)),
            ("Manufacturer", v("OST")),
            ("Model", v("OST calls")),
            ("Revision", v(env!("CARGO_PKG_VERSION"))),
            ("EquipmentIdentifier", v("ost")),
            ("Device", v("ost")),
            ("OwnNumbers", v(Vec::<String>::new())),
        ]),
    );
    ifaces.insert(
        "org.freedesktop.ModemManager1.Modem.Modem3gpp".to_string(),
        props(vec![
            ("RegistrationState", v(mm::REGISTRATION_HOME)),
            ("OperatorName", v("OST")),
        ]),
    );
    ifaces.insert(
        "org.freedesktop.ModemManager1.Modem.Voice".to_string(),
        HashMap::new(),
    );
    ifaces
}

/// Which bus a gateway looks for the modem on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum BusKind {
    /// Stock PipeWire (WirePlumber's `bluez5.hfphsp-backend-native-modem`).
    System,
    /// PipeWire with contrib/pipewire's patch
    /// (`bluez5.hfphsp-backend-native-modem-bus = "session"`).
    Session,
}

/// Why OST can't have ModemManager's name on a bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Blocked {
    /// No D-Bus policy lets this user own it (the system bus without
    /// desktop/packaging/install-hfp-calls.sh).
    NotAllowed,
    /// Another program holds it: on the system bus, the system's
    /// ModemManager (it never gives the name up).
    HeldBy(String),
    Failed(String),
}

impl Blocked {
    pub(super) fn describe(&self, kind: BusKind) -> String {
        match (self, kind) {
            (Blocked::NotAllowed, BusKind::System) => {
                "OST's D-Bus policy isn't installed (desktop/packaging/install-hfp-calls.sh)".into()
            }
            (Blocked::NotAllowed, BusKind::Session) => "the session bus refused the name".into(),
            (Blocked::HeldBy(who), BusKind::System) => {
                format!(
                    "{who} holds org.freedesktop.ModemManager1 on the system bus (ModemManager runs; see desktop/packaging/install-hfp-calls.sh)"
                )
            }
            (Blocked::HeldBy(who), BusKind::Session) => {
                format!("{who} holds org.freedesktop.ModemManager1 on the session bus")
            }
            (Blocked::Failed(e), _) => e.clone(),
        }
    }
}

/// The bus's policy refused the request.
pub(super) fn access_denied(e: &zbus::Error) -> bool {
    match e {
        zbus::Error::MethodError(name, _, _) => {
            name.as_str() == "org.freedesktop.DBus.Error.AccessDenied"
        }
        zbus::Error::FDO(f) => matches!(**f, zbus::fdo::Error::AccessDenied(_)),
        _ => false,
    }
}

/// What asking for ModemManager's name came to.
#[derive(Debug, PartialEq)]
pub(super) enum NameOutcome {
    Owned,
    /// Someone else has it (who: asked of the bus).
    Held,
    Blocked(Blocked),
}

pub(super) fn name_outcome(r: zbus::Result<zbus::fdo::RequestNameReply>) -> NameOutcome {
    use zbus::fdo::RequestNameReply as R;
    match r {
        Ok(R::PrimaryOwner | R::AlreadyOwner) => NameOutcome::Owned,
        Ok(R::Exists | R::InQueue) => NameOutcome::Held,
        Err(e) if access_denied(&e) => NameOutcome::Blocked(Blocked::NotAllowed),
        Err(e) => NameOutcome::Blocked(Blocked::Failed(e.to_string())),
    }
}

/// Why the gateway doesn't take call commands from OST on a bus.
pub(super) fn not_offered(blocked: Option<&Blocked>, kind: BusKind) -> String {
    match (blocked, kind) {
        (Some(blocked), kind) => format!("{kind:?} bus: {}", blocked.describe(kind)),
        (None, BusKind::System) => "System bus: the gateway doesn't read the modem (WirePlumber's bluez5.hfphsp-backend-native-modem is \"none\", the default)".into(),
        (None, BusKind::Session) => "Session bus: the gateway doesn't read the modem (stock PipeWire; contrib/pipewire's patch)".into(),
    }
}

/// What OST's call (as ModemManager states: `current` reported, `target`
/// now) comes to for the headset.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum CallStep {
    Nothing,
    /// A new call object, ringing in or placed.
    Add {
        state: i32,
        direction: i32,
        reason: u32,
    },
    /// Its state changed (answered, when it was ringing in).
    Change {
        old: i32,
        state: i32,
        reason: u32,
    },
    /// It ended.
    End {
        old: i32,
    },
}

pub(super) fn call_step(current: Option<i32>, target: Option<i32>, incoming: bool) -> CallStep {
    match (current, target) {
        (None, None) => CallStep::Nothing,
        (None, Some(state)) => {
            let (direction, reason) = if incoming {
                (mm::CALL_DIRECTION_INCOMING, mm::REASON_INCOMING_NEW)
            } else {
                (mm::CALL_DIRECTION_OUTGOING, mm::REASON_OUTGOING_STARTED)
            };
            CallStep::Add {
                state,
                direction,
                reason,
            }
        }
        (Some(old), Some(state)) if old != state => CallStep::Change {
            old,
            state,
            reason: if old == mm::CALL_STATE_RINGING_IN {
                mm::REASON_ACCEPTED
            } else {
                0
            },
        },
        (Some(_), Some(_)) => CallStep::Nothing,
        (Some(old), None) => CallStep::End { old },
    }
}

/// Log a call update one bus refused, and go on: a D-Bus timeout or a
/// restarted bus fails that update on that bus only, not the call service
/// for the rest of the session (start() runs it once), and the other bus
/// still gets its updates. Whether it went through.
pub(super) fn logged(kind: BusKind, what: &str, r: zbus::Result<()>) -> bool {
    match r {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(bus = ?kind, "hfp: {what} failed: {e}");
            false
        }
    }
}

#[cfg(test)]
#[path = "hfp_calls_logic_tests.rs"]
mod tests;
