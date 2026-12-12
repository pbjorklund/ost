//! Room audio's and the proximity checks' Bluetooth decisions
//! (room_ble.rs), apart from the system bus I/O that runs them, so they're
//! measured and unit-tested: who wants a scan and when the scan task
//! starts or stops, the rooms and phones heard and how long they're kept,
//! BlueZ's answers read (its adapters, their power, a device's signal and
//! manufacturer data) and the room beacon's data.

use super::*;
use std::sync::Mutex;
use teams_cli::api::better_together::{Companion, parse_companion};
use teams_cli::api::rooms::{Beacon, parse_beacon};

/// A companion's user id and endpoint bytes.
type CompanionKey = (String, Option<[u8; 2]>);

pub(super) struct Shared {
    pub(super) state: BleState,
    pub(super) seen: std::collections::BTreeMap<String, (Beacon, Instant)>,
    /// Teams phones heard (Better Together's companion discovery), by
    /// user and endpoint bytes.
    pub(super) companions: std::collections::BTreeMap<CompanionKey, (Companion, Instant)>,
    pub(super) scanning: bool,
    /// Better Together proximity checks running (Teams subscribes to its
    /// companion discovery for each).
    pub(super) companion_scans: u32,
    /// Room remote proximity checks running (Teams' checkRoomProximity
    /// subscribes to its nearby rooms for each).
    pub(super) remote_scans: u32,
    pub(super) task: bool,
}

pub(super) static SHARED: Mutex<Shared> = Mutex::new(Shared {
    state: BleState {
        supported: false,
        radio_on: false,
    },
    seen: std::collections::BTreeMap::new(),
    companions: std::collections::BTreeMap::new(),
    scanning: false,
    companion_scans: 0,
    remote_scans: 0,
    task: false,
});

fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn scanning_wanted() -> bool {
    let s = shared();
    s.scanning || s.companion_scans > 0 || s.remote_scans > 0
}

pub(super) fn note_companion(c: Companion, now: Instant) {
    shared()
        .companions
        .insert((c.oid.clone(), c.tail), (c, now));
}

/// The Teams phones heard in the last 30 s, with when each was last heard.
pub fn companions() -> Vec<(Companion, Instant)> {
    let mut s = shared();
    s.companions.retain(|_, (_, at)| at.elapsed() < KEEP);
    s.companions.values().cloned().collect()
}

/// Note a scan wanted or not by `change`; whether the scan task is to
/// start (none runs yet).
fn want_scan(on: bool, change: impl FnOnce(&mut Shared)) -> bool {
    let mut s = shared();
    change(&mut s);
    let start = on && !s.task;
    if start {
        s.task = true;
    }
    start
}

/// Scan for Teams phones while a Better Together proximity check runs.
pub fn set_companion_scanning(on: bool) {
    let start = want_scan(on, |s| {
        s.companion_scans = if on {
            s.companion_scans + 1
        } else {
            s.companion_scans.saturating_sub(1)
        };
    });
    if start {
        spawn_scan();
    }
}

/// Scan for Teams Rooms while a room remote's proximity check runs.
pub fn set_remote_scanning(on: bool) {
    let start = want_scan(on, |s| {
        s.remote_scans = if on {
            s.remote_scans + 1
        } else {
            s.remote_scans.saturating_sub(1)
        };
    });
    if start {
        spawn_scan();
    }
}

/// Scan while Room audio is looking for rooms (Teams subscribes to its
/// MTR discovery then); stop when it isn't.
pub fn set_scanning(on: bool) {
    if want_scan(on, |s| s.scanning = on) {
        spawn_scan();
    }
}

/// The scan task stopped: it is cleared, unless scanning was asked for
/// again meanwhile (that request saw the task still running and left the
/// scan to it), when it scans again (true). (Review M7a.)
pub(super) fn scan_task_ended() -> bool {
    let mut s = shared();
    let again = s.scanning || s.companion_scans > 0 || s.remote_scans > 0;
    if !again {
        s.task = false;
    }
    again
}

/// Which proximity check a [`ScanGuard`] scans for.
#[derive(Clone, Copy)]
pub enum ScanFor {
    /// A room remote's (set_remote_scanning).
    Remote,
    /// Better Together's (set_companion_scanning).
    Companion,
}

/// Scanning for one proximity check, until dropped: a check cancelled
/// midway (its connect timed out) still stops its scan (review M7a).
pub struct ScanGuard(ScanFor);

impl ScanGuard {
    pub fn start(kind: ScanFor) -> Self {
        match kind {
            ScanFor::Remote => set_remote_scanning(true),
            ScanFor::Companion => set_companion_scanning(true),
        }
        Self(kind)
    }
}

impl Drop for ScanGuard {
    fn drop(&mut self) {
        match self.0 {
            ScanFor::Remote => set_remote_scanning(false),
            ScanFor::Companion => set_companion_scanning(false),
        }
    }
}

pub(super) fn set_state(state: BleState) {
    shared().state = state;
}

pub(super) fn note_beacon(b: Beacon, now: Instant) {
    let mut s = shared();
    if !s.seen.contains_key(&b.mri) {
        tracing::info!(room = %b.mri, rssi = b.rssi, adjacent = b.adjacent, "Teams Rooms device nearby");
    }
    s.seen.insert(b.mri.clone(), (b, now));
}

/// Teams keeps a room for 30 s after its last advertisement.
pub(super) const KEEP: Duration = Duration::from_secs(30);

/// The adapter's state and the Teams Rooms heard lately, strongest first.
pub fn snapshot() -> (BleState, Vec<Beacon>) {
    let mut s = shared();
    s.seen.retain(|_, (_, at)| at.elapsed() < KEEP);
    let mut rooms: Vec<Beacon> = s.seen.values().map(|(b, _)| b.clone()).collect();
    rooms.sort_by_key(|b| -b.rssi);
    (s.state, rooms)
}

/// A device's Microsoft manufacturer data, if it has any.
pub(super) fn manufacturer_data(props: &HashMap<String, OwnedVariant>) -> Vec<(u16, Vec<u8>)> {
    fn bytes_of(v: &Variant) -> Option<Vec<u8>> {
        match v {
            Variant::Variant(inner) => bytes_of(inner),
            Variant::Array(a) => a.iter().map(|x| u8::try_from(x).ok()).collect(),
            _ => None,
        }
    }
    let Some(Ok(v)) = props.get("ManufacturerData").map(|v| v.try_clone()) else {
        return Vec::new();
    };
    let Ok(map) = HashMap::<u16, OwnedVariant>::try_from(v) else {
        return Vec::new();
    };
    map.into_iter()
        .filter_map(|(company, data)| bytes_of(&data).map(|b| (company, b)))
        .collect()
}

/// The adapter OST's Bluetooth uses: `OST_BT_ADAPTER` (such as `hci1`) when
/// set, otherwise the first one BlueZ has (by name, so always the same).
#[allow(clippy::type_complexity)]
pub(super) fn pick_adapter(
    objs: &Objects,
) -> Option<(
    &OwnedObjectPath,
    &HashMap<String, HashMap<String, OwnedVariant>>,
)> {
    let wanted = std::env::var("OST_BT_ADAPTER").ok();
    pick_adapter_named(objs, wanted.as_deref())
}

/// The adapter named `wanted` (blank: the first by name).
#[allow(clippy::type_complexity)]
pub(super) fn pick_adapter_named<'a>(
    objs: &'a Objects,
    wanted: Option<&str>,
) -> Option<(
    &'a OwnedObjectPath,
    &'a HashMap<String, HashMap<String, OwnedVariant>>,
)> {
    let wanted = wanted.map(str::trim).filter(|a| !a.is_empty());
    let mut adapters: Vec<_> = objs
        .iter()
        .filter(|(_, i)| i.contains_key("org.bluez.Adapter1"))
        .collect();
    adapters.sort_by(|a, b| a.0.as_str().cmp(b.0.as_str()));
    match wanted {
        Some(name) => adapters
            .into_iter()
            .find(|(p, _)| p.as_str().rsplit('/').next() == Some(name)),
        None => adapters.into_iter().next(),
    }
}

/// The adapter used and Teams' state from it: supported when there is
/// one, its radio on when it's powered.
pub(super) fn adapter_state(objs: &Objects) -> (Option<OwnedObjectPath>, BleState) {
    let found = pick_adapter(objs);
    let powered = found
        .and_then(|(_, i)| i["org.bluez.Adapter1"].get("Powered"))
        .and_then(|v| bool::try_from(v).ok())
        .unwrap_or(false);
    let path = found.map(|(p, _)| p.clone());
    let state = BleState {
        supported: path.is_some(),
        radio_on: powered,
    };
    (path, state)
}

/// The adapter a room's beacon is advertised on, or why there's none.
pub(super) fn advertising_adapter(objs: &Objects) -> Result<OwnedObjectPath, &'static str> {
    let (adapter, ifaces) = pick_adapter(objs).ok_or("no Bluetooth adapter")?;
    if !ifaces.contains_key("org.bluez.LEAdvertisingManager1") {
        return Err("the adapter can't advertise");
    }
    Ok(adapter.clone())
}

/// An emulated radio (btvirt) reports no signal strength:
/// OST_BT_ASSUMED_RSSI stands in for it on such test rigs.
pub(super) fn assumed_rssi() -> Option<i16> {
    std::env::var("OST_BT_ASSUMED_RSSI")
        .ok()
        .and_then(|v| v.parse().ok())
}

/// A device's signal strength (`assumed` when BlueZ has none: 127 is
/// HCI's "not available", what btvirt reports).
pub(super) fn device_rssi(
    props: &HashMap<String, OwnedVariant>,
    assumed: Option<i16>,
) -> Option<i16> {
    props
        .get("RSSI")
        .and_then(|v| i16::try_from(v).ok())
        .filter(|r| *r != 127)
        .or(assumed)
}

/// The advertisements heard: each device's Teams Rooms beacon and Teams
/// phone, noted at `now`; a device with no signal strength is skipped.
pub(super) fn hear(objs: &Objects, assumed: Option<i16>, now: Instant) {
    for props in objs.values().filter_map(|i| i.get("org.bluez.Device1")) {
        let Some(rssi) = device_rssi(props, assumed) else {
            continue;
        };
        for (company, data) in manufacturer_data(props) {
            if let Some(b) = parse_beacon(company, &data, rssi) {
                note_beacon(b, now);
            }
            if let Some(c) = parse_companion(company, &data, rssi) {
                note_companion(c, now);
            }
        }
    }
}

/// The room beacon's ManufacturerData: Microsoft's company id with `data`.
pub(super) fn advert_data(data: &[u8]) -> HashMap<u16, OwnedVariant> {
    let mut m = HashMap::new();
    if let Ok(v) = OwnedVariant::try_from(Variant::from(data.to_vec())) {
        m.insert(teams_cli::api::rooms::BEACON_COMPANY, v);
    }
    m
}

#[cfg(test)]
#[path = "room_ble_logic_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "room_ble_more_tests.rs"]
mod more_tests;
