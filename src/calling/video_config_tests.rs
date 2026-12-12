//! A packetizer made with its own SVC configuration describes it.

use super::*;

#[test]
fn a_packetizers_own_config_is_in_its_pacsi() {
    let cfg = SvcConfig {
        coded_width: 1280,
        coded_height: 720,
        display_width: 1280,
        display_height: 720,
        ..SvcConfig::default()
    };
    let mut p = VideoPacketizer::with_config(0x01020304, cfg);
    let nal = vec![0x65, 0x00, 0x01, 0x02];
    let packets = p.packetize_frame(std::slice::from_ref(&nal));
    assert_eq!(packets.len(), 3);
    assert_eq!(&packets[0][8..12], &[1, 2, 3, 4], "its SSRC");
    assert_eq!(packets[0][12] & 0x1F, NAL_TYPE_PACSI);
    let has = |hay: &[u8], needle: &[u8]| hay.windows(needle.len()).any(|w| w == needle);
    let wide = [&1280u16.to_be_bytes()[..], &720u16.to_be_bytes()[..]].concat();
    assert!(has(&packets[0], &wide), "1280x720 in the PACSI");
    // The default packetizer describes 320x240 instead.
    let mut d = VideoPacketizer::new(0x01020304);
    let pd = d.packetize_frame(std::slice::from_ref(&nal));
    assert!(!has(&pd[0], &wide));
    assert_eq!(&packets[2][12..], &nal[..]);
}
