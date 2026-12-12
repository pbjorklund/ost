//! Room audio's Bluetooth decisions (room_ble_logic.rs): the scans
//! wanted, BlueZ's adapters, a device's signal, what's heard, the beacon's
//! data.

use super::*;
use std::future::Future;

fn counts() -> (u32, u32, bool) {
    let s = SHARED.lock().unwrap_or_else(|e| e.into_inner());
    (s.remote_scans, s.companion_scans, s.task)
}

// One test: the counts are process-wide.
#[test]
fn a_cancelled_check_stops_its_scan_and_a_late_start_rescans() {
    let _scans = SCANS_LOCK.blocking_lock();
    // A scan task is "running", so the guards start none of their own.
    SHARED.lock().unwrap_or_else(|e| e.into_inner()).task = true;
    let (remote, companion, _) = counts();
    {
        let _scan = ScanGuard::start(ScanFor::Remote);
        let _phone = ScanGuard::start(ScanFor::Companion);
        assert_eq!(counts(), (remote + 1, companion + 1, true));
        // The task stopping now, with checks still running (they asked
        // while it was stopping): it scans again for them.
        assert!(scan_task_ended());
        assert!(counts().2);
    }
    assert_eq!(counts(), (remote, companion, true));

    // A check cancelled midway (its connect timed out: the future is
    // dropped) stops its scan too.
    let check = async {
        let _scan = ScanGuard::start(ScanFor::Remote);
        std::future::pending::<()>().await;
    };
    let mut check = Box::pin(check);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(check.as_mut().poll(&mut cx).is_pending());
    assert_eq!(counts().0, remote + 1);
    drop(check);
    assert_eq!(counts().0, remote);

    // Nothing wants a scan: the task is cleared.
    if remote == 0 && companion == 0 {
        SHARED.lock().unwrap_or_else(|e| e.into_inner()).scanning = false;
        assert!(!scan_task_ended());
        assert!(!counts().2);
    }
}

fn path(p: &str) -> OwnedObjectPath {
    OwnedObjectPath::try_from(p).unwrap()
}

fn var<'a>(v: impl Into<Variant<'a>>) -> OwnedVariant {
    OwnedVariant::try_from(v.into()).unwrap()
}

/// BlueZ's objects: adapters (`powered`, whether they can advertise) and
/// devices' properties.
fn adapter(
    powered: Option<bool>,
    advertises: bool,
) -> HashMap<String, HashMap<String, OwnedVariant>> {
    let mut props = HashMap::new();
    if let Some(p) = powered {
        props.insert("Powered".to_string(), var(p));
    }
    let mut i = HashMap::new();
    i.insert("org.bluez.Adapter1".to_string(), props);
    if advertises {
        i.insert(
            "org.bluez.LEAdvertisingManager1".to_string(),
            HashMap::new(),
        );
    }
    i
}

/// An adapter's power is Teams' radio state; none is no Bluetooth.
#[test]
fn the_adapter_says_whether_bluetooth_is_there_and_on() {
    // OST_BT_ADAPTER picks another adapter than the first: these
    // fixtures have hci0 and hci1 only (pick_adapter_named is checked
    // with each name below).
    if std::env::var("OST_BT_ADAPTER").is_ok_and(|a| !a.trim().is_empty()) {
        return;
    }
    let mut objs: Objects = HashMap::new();
    let (p, s) = adapter_state(&objs);
    assert!(p.is_none() && !s.supported && !s.radio_on);
    assert_eq!(advertising_adapter(&objs), Err("no Bluetooth adapter"));
    objs.insert(path("/org/bluez/hci0"), adapter(None, false));
    let (p, s) = adapter_state(&objs);
    assert_eq!(p.map(|p| p.to_string()), Some("/org/bluez/hci0".into()));
    assert!(s.supported && !s.radio_on);
    assert_eq!(
        advertising_adapter(&objs),
        Err("the adapter can't advertise")
    );
    objs.insert(path("/org/bluez/hci0"), adapter(Some(true), true));
    let (_, s) = adapter_state(&objs);
    assert!(s.supported && s.radio_on);
    assert_eq!(
        advertising_adapter(&objs).unwrap().as_str(),
        "/org/bluez/hci0"
    );
    // OST_BT_ADAPTER's name picks one (blank: the first).
    objs.insert(path("/org/bluez/hci1"), adapter(Some(false), false));
    let named = |w: Option<&str>| pick_adapter_named(&objs, w).map(|(p, _)| p.to_string());
    assert_eq!(named(Some(" hci1 ")), Some("/org/bluez/hci1".into()));
    assert_eq!(named(Some("")), Some("/org/bluez/hci0".into()));
    assert_eq!(named(None), Some("/org/bluez/hci0".into()));
    assert_eq!(named(Some("hci7")), None);
}

/// A device's signal: BlueZ's, unless it's HCI's "not available" (127) or
/// missing, when the assumed one stands in.
#[test]
fn a_devices_signal_or_the_assumed_one() {
    let mut props = HashMap::new();
    assert_eq!(device_rssi(&props, None), None);
    assert_eq!(device_rssi(&props, Some(-60)), Some(-60));
    props.insert("RSSI".to_string(), var(-48i16));
    assert_eq!(device_rssi(&props, Some(-60)), Some(-48));
    props.insert("RSSI".to_string(), var(127i16));
    assert_eq!(device_rssi(&props, None), None);
    assert_eq!(device_rssi(&props, Some(-70)), Some(-70));
    props.insert("RSSI".to_string(), var("loud"));
    assert_eq!(device_rssi(&props, None), None);
    // (Unset on test machines: no assumed signal.)
    if std::env::var("OST_BT_ASSUMED_RSSI").is_err() {
        assert_eq!(assumed_rssi(), None);
    }
}

/// A room's beacon heard is kept with its signal; a device without a
/// signal, or without Microsoft's data, isn't.
#[test]
fn a_rooms_beacon_heard_is_kept() {
    let oid = "0b9e5d3c-1a2b-4c5d-8e9f-0123456789ab";
    let data = teams_cli::api::rooms::beacon_data(oid, 4242).unwrap();
    let device = |rssi: Option<i16>, data: &[u8]| {
        let mut md: HashMap<u16, OwnedVariant> = HashMap::new();
        md.insert(teams_cli::api::rooms::BEACON_COMPANY, var(data.to_vec()));
        let mut props = HashMap::new();
        props.insert("ManufacturerData".to_string(), var(md));
        if let Some(r) = rssi {
            props.insert("RSSI".to_string(), var(r));
        }
        let mut i = HashMap::new();
        i.insert("org.bluez.Device1".to_string(), props);
        i
    };
    let mut objs: Objects = HashMap::new();
    objs.insert(path("/org/bluez/hci0/dev_1"), device(Some(-41), &data));
    objs.insert(path("/org/bluez/hci0/dev_2"), device(None, &data));
    objs.insert(path("/org/bluez/hci0/dev_3"), device(Some(-30), &[1, 2]));
    objs.insert(path("/org/bluez/hci0"), adapter(Some(true), false));
    hear(&objs, None, Instant::now());
    let (_, rooms) = snapshot();
    let room = rooms
        .iter()
        .find(|b| b.mri.ends_with(oid))
        .expect("the room heard");
    assert_eq!(room.rssi, -41);
    assert_eq!(room.code, Some(4242));
}

/// The room's beacon: Microsoft's company id with its data.
#[test]
fn the_beacons_data_is_microsofts() {
    let m = advert_data(&[7, 8]);
    assert_eq!(m.len(), 1);
    let v = m.get(&teams_cli::api::rooms::BEACON_COMPANY).unwrap();
    assert_eq!(Vec::<u8>::try_from(v.try_clone().unwrap()).unwrap(), [7, 8]);
}
