//! Whether the machine is online, as Teams' offline banner reads the OS's
//! network state (its `isOnline()`): NetworkManager's connectivity (none
//! or portal-free "limited" without a route counts as offline). Without
//! NetworkManager the machine counts as online.

use futures::StreamExt;

#[zbus::proxy(
    interface = "org.freedesktop.NetworkManager",
    default_service = "org.freedesktop.NetworkManager",
    default_path = "/org/freedesktop/NetworkManager"
)]
trait NetworkManager {
    /// NM_STATE: 70 connected global, 60 site, 50 local, 40 connecting,
    /// 30 disconnecting, 20 disconnected, 10 asleep, 0 unknown.
    #[zbus(property)]
    fn state(&self) -> zbus::Result<u32>;
}

/// Offline for Teams' banner: NetworkManager says disconnected or asleep
/// (a local-only or connecting network still counts as online, as the
/// browser's `navigator.onLine` does).
pub(crate) fn offline_state(state: u32) -> bool {
    matches!(state, 10 | 20)
}

/// Follow the network state until the app exits; `changed(offline)` on
/// each change (and once at the start).
pub(crate) async fn watch(changed: impl Fn(bool)) {
    let run = async {
        let bus = zbus::Connection::system().await?;
        let nm = NetworkManagerProxy::new(&bus).await?;
        changed(offline_state(nm.state().await?));
        let mut states = nm.receive_state_changed().await;
        while let Some(s) = states.next().await {
            if let Ok(v) = s.get().await {
                changed(offline_state(v));
            }
        }
        zbus::Result::Ok(())
    };
    if let Err(e) = run.await {
        tracing::info!("network state unavailable: {e:#}");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    #[test]
    fn only_a_disconnected_or_sleeping_machine_is_offline() {
        for (s, off) in [
            (70, false),
            (60, false),
            (50, false),
            (40, false),
            (30, false),
            (20, true),
            (10, true),
            (0, false),
        ] {
            assert_eq!(super::offline_state(s), off, "{s}");
        }
    }
}
