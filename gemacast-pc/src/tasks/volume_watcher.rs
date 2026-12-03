use std::sync::Arc;
use std::time::Duration;

use gemacast_core::control::{ControlEventBus, types::WsEvent};
use gemacast_core::ports::output_volume::{OutputVolumeState, OutputVolumeStateReader};
use tao::event_loop::EventLoopProxy;
use tokio::task::JoinSet;

use crate::adapters::device::WsConnectionMap;
use crate::events::TrayEvent;
use crate::traits::DeviceRegistry;

const POLL_INTERVAL: Duration = Duration::from_millis(250);
const EPSILON: f32 = 0.004;

pub fn is_mute_state_change(previous: Option<bool>, current: bool) -> bool {
    previous != Some(current)
}

pub fn is_meaningful_change(
    previous: Option<OutputVolumeState>,
    current: OutputVolumeState,
) -> bool {
    match previous {
        None => true,
        Some(previous) => {
            (previous.level - current.level).abs() >= EPSILON || previous.muted != current.muted
        }
    }
}

async fn broadcast_if_changed(
    state: OutputVolumeState,
    registry: &dyn DeviceRegistry,
    ws_connections: &WsConnectionMap,
    last_sent: &mut Option<OutputVolumeState>,
) -> bool {
    if registry.all_devices().is_empty() {
        *last_sent = None;
        return false;
    }
    if !is_meaningful_change(*last_sent, state) {
        return false;
    }

    *last_sent = Some(state);
    ControlEventBus::broadcast(
        ws_connections,
        WsEvent::VolumeChanged {
            level: state.level,
            muted: state.muted,
        },
    )
    .await;
    true
}

pub async fn poll_once(
    reader: &dyn OutputVolumeStateReader,
    registry: &dyn DeviceRegistry,
    ws_connections: &WsConnectionMap,
    last_sent: &mut Option<OutputVolumeState>,
) -> Option<OutputVolumeState> {
    if registry.all_devices().is_empty() {
        *last_sent = None;
        return None;
    }

    let state = reader.read_state()?;
    if broadcast_if_changed(state, registry, ws_connections, last_sent).await {
        Some(state)
    } else {
        None
    }
}

pub fn spawn_volume_watcher<R: OutputVolumeStateReader>(
    set: &mut JoinSet<()>,
    reader: R,
    registry: Arc<dyn DeviceRegistry>,
    ws_connections: WsConnectionMap,
    tray_proxy: EventLoopProxy<TrayEvent>,
) {
    set.spawn(async move {
        let mut ticker = tokio::time::interval(POLL_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last_sent: Option<OutputVolumeState> = None;
        let mut last_tray_mute_state: Option<bool> = None;

        loop {
            ticker.tick().await;
            let Some(state) = reader.read_state() else {
                if registry.all_devices().is_empty() {
                    last_sent = None;
                }
                continue;
            };

            // Keep the tray indicator accurate even before a phone connects.
            if is_mute_state_change(last_tray_mute_state, state.muted) {
                if tray_proxy
                    .send_event(TrayEvent::OutputMuteChanged { muted: state.muted })
                    .is_ok()
                {
                    last_tray_mute_state = Some(state.muted);
                }
            }

            broadcast_if_changed(
                state,
                registry.as_ref(),
                &ws_connections,
                &mut last_sent,
            )
            .await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::mocks::MockDeviceRegistry;
    use gemacast_core::domain::types::DeviceId;
    use std::sync::Mutex;

    struct StubReader {
        states: Mutex<Vec<Option<OutputVolumeState>>>,
    }

    impl StubReader {
        fn new(states: Vec<Option<OutputVolumeState>>) -> Self {
            Self {
                states: Mutex::new(states),
            }
        }

        fn fixed(state: Option<OutputVolumeState>) -> Self {
            Self::new(vec![state])
        }
    }

    impl OutputVolumeStateReader for StubReader {
        fn read_state(&self) -> Option<OutputVolumeState> {
            let mut states = self.states.lock().unwrap();
            if states.len() > 1 {
                states.remove(0)
            } else {
                states.first().copied().flatten()
            }
        }
    }

    fn state(level: f32, muted: bool) -> OutputVolumeState {
        OutputVolumeState { level, muted }
    }

    fn registry_with_one_device() -> MockDeviceRegistry {
        MockDeviceRegistry::with_device("phone_1", "192.168.1.20:23556")
    }

    fn empty_connections() -> WsConnectionMap {
        Arc::new(std::sync::Mutex::new(Default::default()))
    }

    #[test]
    fn initial_mute_state_is_published_once() {
        assert!(is_mute_state_change(None, false));
        assert!(!is_mute_state_change(Some(false), false));
    }

    #[test]
    fn mute_and_unmute_transitions_are_published() {
        assert!(is_mute_state_change(Some(false), true));
        assert!(is_mute_state_change(Some(true), false));
    }

    #[test]
    fn mute_toggle_publishes_even_when_level_is_unchanged() {
        assert!(is_meaningful_change(
            Some(state(0.6, false)),
            state(0.6, true)
        ));
        assert!(is_meaningful_change(
            Some(state(0.6, true)),
            state(0.6, false)
        ));
    }

    #[test]
    fn zero_level_is_distinct_from_system_mute() {
        assert!(is_meaningful_change(
            Some(state(0.0, false)),
            state(0.0, true)
        ));
    }

    #[tokio::test]
    async fn no_subscribers_clears_memo() {
        let reader = StubReader::fixed(Some(state(0.7, false)));
        let mut last = Some(state(0.4, false));
        assert_eq!(
            poll_once(
                &reader,
                &MockDeviceRegistry::new(),
                &empty_connections(),
                &mut last,
            )
            .await,
            None
        );
        assert_eq!(last, None);
    }

    #[tokio::test]
    async fn mute_only_changes_are_published() {
        let reader = StubReader::new(vec![Some(state(0.7, false)), Some(state(0.7, true))]);
        let registry = registry_with_one_device();
        let connections = empty_connections();
        let mut last = None;
        assert_eq!(
            poll_once(&reader, &registry, &connections, &mut last).await,
            Some(state(0.7, false))
        );
        assert_eq!(
            poll_once(&reader, &registry, &connections, &mut last).await,
            Some(state(0.7, true))
        );
    }

    #[tokio::test]
    async fn unchanged_and_unreadable_states_are_suppressed() {
        let reader = StubReader::new(vec![Some(state(0.7, false)), Some(state(0.7, false)), None]);
        let registry = registry_with_one_device();
        let connections = empty_connections();
        let mut last = None;
        assert_eq!(
            poll_once(&reader, &registry, &connections, &mut last).await,
            Some(state(0.7, false))
        );
        assert_eq!(
            poll_once(&reader, &registry, &connections, &mut last).await,
            None
        );
        assert_eq!(
            poll_once(&reader, &registry, &connections, &mut last).await,
            None
        );
        assert_eq!(last, Some(state(0.7, false)));
    }

    #[tokio::test]
    async fn rejoin_gets_a_fresh_state_after_last_subscriber_leaves() {
        let reader = StubReader::fixed(Some(state(0.7, false)));
        let registry = registry_with_one_device();
        let connections = empty_connections();
        let mut last = None;
        poll_once(&reader, &registry, &connections, &mut last).await;
        registry.unregister(&DeviceId("phone_1".to_string()));
        poll_once(&reader, &registry, &connections, &mut last).await;
        assert_eq!(last, None);

        let rejoined = registry_with_one_device();
        assert_eq!(
            poll_once(&reader, &rejoined, &connections, &mut last).await,
            Some(state(0.7, false))
        );
    }
}
