//! PipeWire's sink and source nodes as audio endpoints.

use super::*;
use std::collections::HashMap;

fn props(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn nodes_become_endpoints_with_their_devices_usb_properties() {
    let mut devices = HashMap::new();
    devices.insert(
        42,
        props(&[
            ("device.bus", "usb"),
            ("device.vendor.id", "0x0b0e"),
            ("device.product.id", "0x24c9"),
            ("device.product.name", "Jabra Speak"),
            ("device.form-factor", "speaker"),
        ]),
    );
    let speaker = props(&[
        ("node.name", "alsa_output.jabra"),
        ("node.description", "Jabra Speak 750"),
        ("media.class", "Audio/Sink"),
        ("device.id", "42"),
        ("audio.channels", "2"),
    ]);
    let nodes = vec![
        speaker.clone(),
        // Its info again: once.
        speaker,
        props(&[
            ("node.name", "bt_input"),
            ("node.description", "Headset mic"),
            ("media.class", "Audio/Source"),
            ("device.vendor.id", "046d"),
            ("device.product.id", "0a8f"),
            ("device.product.name", "Logi"),
        ]),
        // No name, or no description: not an endpoint.
        props(&[("node.description", "nameless")]),
        props(&[("node.name", "no-description")]),
    ];
    let eps = endpoints_from(&nodes, &devices);
    assert_eq!(eps.len(), 2);
    let s = &eps[0];
    assert!(s.sink);
    assert_eq!(s.device_key, "pw:42");
    assert_eq!(s.name, "Jabra Speak 750");
    assert_eq!((s.vendor_id, s.product_id), (Some(0x0b0e), Some(0x24c9)));
    assert_eq!(s.bus, "usb");
    assert_eq!(s.form_factor, "speaker");
    assert_eq!(s.product_name, "Jabra Speak");
    assert_eq!(s.channels, 2);
    let m = &eps[1];
    assert!(!m.sink);
    assert_eq!(m.device_key, "usb:046d:0a8f:Logi", "no PipeWire device");
    assert_eq!((m.vendor_id, m.product_id), (Some(0x046d), Some(0x0a8f)));
    assert_eq!(m.channels, 0);
    assert!(endpoints_from(&[], &devices).is_empty());
}
