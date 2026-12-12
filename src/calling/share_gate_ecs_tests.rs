//! Share's ECS flags with nothing from ECS: Teams' production defaults.

use super::*;

#[test]
fn share_flags_default_to_teams_production_values() {
    // No test sets these calling flags in ECS.
    let f = ecs_flags();
    assert!(!f.disable_if_server_muted);
    assert!(!f.vdi_e2ee_check, "OST is never a VDI client");
    assert!(f.camera_sharing);
    assert_eq!(f, ShareFlags::default());
}
