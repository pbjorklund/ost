//! Better Together's decisions (better_together.rs), apart from the
//! commands sent over the service, the phone scans and the Qt-thread glue
//! that run them, so they're measured and unit-tested: the Manage devices
//! list, what a command's answer is, a pairing kept or moved or forgotten,
//! a phone's status, and what the keep-alive does with an answer or a miss.

use super::*;

/// The paired phones for Manage devices: [{endPointId, deviceName,
/// clientType, clientVersion, connectionType, connectionStatus}].
pub(super) fn devices_json_of(devices: &[PairedDevice]) -> String {
    let v: Vec<serde_json::Value> = devices
        .iter()
        .map(|d| {
            let mut j = serde_json::to_value(d).unwrap_or_default();
            j["connectionStatus"] = d.connection_status.into();
            j
        })
        .collect();
    serde_json::Value::Array(v).to_string()
}

/// A phone's status set; its previous one (None: not paired here).
pub(super) fn set_status_in(devices: &mut [PairedDevice], id: &str, status: u8) -> Option<u8> {
    let d = devices.iter_mut().find(|d| d.end_point_id == id)?;
    let was = d.connection_status;
    d.connection_status = status;
    Some(was)
}

/// The answer's salt (Teams' currentSalt), and its error code when it has one.
pub(super) fn salt_answer(salt: u16, error: Option<&str>) -> serde_json::Value {
    let mut r = serde_json::json!({ "salt": [salt] });
    if let Some(e) = error {
        r["errorCode"] = e.into();
    }
    r
}

/// A command's details as sent to `id`: its target, and whether the
/// phone answers it (Teams' outgoing command classes mark keep-alive and
/// unlock).
pub(super) fn outgoing_details(
    mut details: serde_json::Value,
    id: &str,
    name: &str,
) -> serde_json::Value {
    details["targetEndpointId"] = id.into();
    details["companionResponseRequired"] =
        matches!(name, command::KEEP_ALIVE | command::UNLOCK).into();
    details
}

/// A phone's response to a command: its details when it says OK.
pub(super) fn response_result(v: serde_json::Value) -> Result<serde_json::Value, String> {
    if v.get("statusCode").and_then(|c| c.as_u64()) == Some(u64::from(bt::STATUS_OK)) {
        Ok(v)
    } else {
        Err(v.to_string())
    }
}

/// The phone answered that it no longer knows this PC (Teams'
/// remove-out-of-sync pairing).
pub(super) fn not_paired_answer(e: &str) -> bool {
    e.contains("\"NotPaired\"")
}

/// The status a phone's `locked` or `unlocked` sets.
pub(super) fn lock_status(locked: bool) -> u8 {
    if locked {
        bt::STATUS_LOCKED
    } else {
        bt::STATUS_CONNECTED
    }
}

/// Whether a command's salt shows the phone is near without a scan: it
/// carries the salt last heard from the phone's beacon. 0 is what the
/// desktop knows before it has heard one, so it proves nothing.
pub(super) fn salt_proves_near(details: &serde_json::Value, current: u16) -> bool {
    current != 0 && bt::salt_matches(details, current)
}

/// Whether `sender` may move a pairing from `prev` to `new_id`: it is one
/// of the two (the phone before or after it re-registered).
pub(super) fn endpoint_update_allowed(sender: &str, prev: &str, new_id: &str) -> bool {
    !sender.is_empty() && (sender == prev || sender == new_id)
}

/// Move the pairing `prev` to `new_id` (never onto another paired phone's
/// id), with the phone's new details when it sent them. Whether it moved.
pub(super) fn move_pairing(
    devices: &mut [PairedDevice],
    prev: &str,
    new_id: &str,
    new_details: Option<&serde_json::Value>,
) -> bool {
    let taken = new_id != prev && devices.iter().any(|d| d.end_point_id == new_id);
    match devices
        .iter_mut()
        .find(|d| d.end_point_id == prev)
        .filter(|_| !taken)
    {
        Some(d) => {
            d.end_point_id = new_id.to_string();
            if let Some(n) = new_details {
                let fresh = PairedDevice::from_pair(&d.end_point_id, n);
                d.device_name = fresh.device_name;
                d.client_type = fresh.client_type;
                d.client_version = fresh.client_version;
                d.endpoint_signature = fresh.endpoint_signature;
            }
            true
        }
        None => false,
    }
}

/// What the user's answer to the pairing prompt came to: None accepted,
/// else why not.
pub(super) fn pair_outcome<E, T>(answer: Result<Result<bool, E>, T>) -> Option<&'static str> {
    match answer {
        Ok(Ok(true)) => None,
        Ok(_) => Some(bt::REJECTED_BY_USER),
        Err(_) => Some(bt::REJECTED_BY_TIMEOUT),
    }
}

/// A phone paired: kept (in place of an earlier pairing of it), its misses
/// cleared and where its commands come from kept.
pub(super) fn keep_paired(s: &mut State, device: PairedDevice, url: &str) {
    let id = device.end_point_id.clone();
    s.devices.retain(|d| d.end_point_id != id);
    s.devices.push(device);
    s.misses.remove(&id);
    if !url.is_empty() {
        s.urls.insert(id, url.to_string());
    }
}

/// A phone forgotten (Teams' onDeviceUnpaired). Whether it was paired.
pub(super) fn forget_in(s: &mut State, id: &str) -> bool {
    let before = s.devices.len();
    s.devices.retain(|d| d.end_point_id != id);
    s.misses.remove(id);
    s.devices.len() != before
}

/// What a keep-alive round does for a connected phone.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum KeepAlive {
    /// It answered: its misses are cleared.
    Alive,
    /// It missed, not for the second time in a row yet.
    Missed,
    /// Two misses: proximity lost (Teams' disconnect).
    Lost,
}

/// A connected phone's keep-alive answered or missed (its misses noted).
pub(super) fn keep_alive(s: &mut State, id: &str, alive: bool) -> KeepAlive {
    if alive {
        s.misses.remove(id);
        return KeepAlive::Alive;
    }
    let n = s.misses.entry(id.to_string()).or_insert(0);
    *n += 1;
    if *n >= 2 {
        s.misses.remove(id);
        KeepAlive::Lost
    } else {
        KeepAlive::Missed
    }
}

/// The status a phone whose proximity was lost gets: Locked once it has
/// the lock command, else paired and not connected.
pub(super) fn lost_status(locked: bool) -> u8 {
    if locked {
        bt::STATUS_LOCKED
    } else {
        bt::STATUS_PAIRED_NOT_CONNECTED
    }
}

#[cfg(test)]
#[path = "better_together_logic_tests.rs"]
mod tests;
