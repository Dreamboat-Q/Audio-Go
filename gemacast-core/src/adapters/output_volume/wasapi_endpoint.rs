use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume,
    MMDeviceEnumerator, eConsole, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::core::ComInterface;

struct ComInitializationGuard {
    should_uninitialize: bool,
}

impl Drop for ComInitializationGuard {
    fn drop(&mut self) {
        if self.should_uninitialize {
            unsafe { CoUninitialize() };
        }
    }
}

use super::{OutputVolumeState, normalize_level};

pub fn read_master_volume_state() -> Option<OutputVolumeState> {
    unsafe {
        // CoInitializeEx increments the per-thread COM initialization count on
        // both S_OK and S_FALSE. Balance that count on every return path. If the
        // thread is already initialized with another apartment model,
        // RPC_E_CHANGED_MODE means COM is already usable and must not be uninitialized here.
        let _com_guard = ComInitializationGuard {
            should_uninitialize: CoInitializeEx(None, COINIT_MULTITHREADED).is_ok(),
        };

        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let endpoint: IAudioEndpointVolume = device.Activate(CLSCTX_ALL, None).ok()?;

        let level = normalize_level(endpoint.GetMasterVolumeLevelScalar().ok()?)?;
        let muted = endpoint
            .GetMute()
            .map(|value| value.as_bool())
            .unwrap_or(false);

        Some(OutputVolumeState { level, muted })
    }
}

/// Read Audio-Go's per-process Windows Volume Mixer session.
///
/// The desktop app keeps a low-level render stream open so Windows creates a
/// normal audio session for this process. The session slider can then be synced
/// independently of the system master volume (which is already applied by
/// classic WASAPI endpoint loopback during desktop capture).
pub fn read_application_session_state() -> Option<OutputVolumeState> {
    let endpoint_state = read_master_volume_state()?;
    let session_state = read_current_process_session_state();

    match session_state {
        Some(session) => Some(OutputVolumeState {
            level: session.level,
            muted: session.muted || endpoint_state.muted,
        }),
        None => Some(OutputVolumeState {
            // No app session yet: preserve the stream's unity gain instead of
            // applying endpoint volume twice to desktop loopback audio.
            level: 1.0,
            muted: endpoint_state.muted,
        }),
    }
}

fn read_current_process_session_state() -> Option<OutputVolumeState> {
    unsafe {
        let _com_guard = ComInitializationGuard {
            should_uninitialize: CoInitializeEx(None, COINIT_MULTITHREADED).is_ok(),
        };

        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let manager: IAudioSessionManager2 = device.Activate(CLSCTX_ALL, None).ok()?;
        let sessions = manager.GetSessionEnumerator().ok()?;
        let count = sessions.GetCount().ok()?;
        let process_id = std::process::id();

        for index in 0..count {
            // One stale or inaccessible session must not prevent us from finding
            // Audio-Go's session later in the enumerator.
            let Ok(control) = sessions.GetSession(index) else {
                continue;
            };
            let Ok(control2) = control.cast::<IAudioSessionControl2>() else {
                continue;
            };
            let Ok(session_process_id) = control2.GetProcessId() else {
                continue;
            };
            if session_process_id != process_id {
                continue;
            }

            let Ok(volume) = control.cast::<ISimpleAudioVolume>() else {
                continue;
            };
            let Ok(raw_level) = volume.GetMasterVolume() else {
                continue;
            };
            let Some(level) = normalize_level(raw_level) else {
                continue;
            };
            let muted = volume
                .GetMute()
                .map(|value| value.as_bool())
                .unwrap_or(false);
            return Some(OutputVolumeState { level, muted });
        }

        None
    }
}

pub fn read_master_volume_scalar() -> Option<f32> {
    read_master_volume_state().map(|state| if state.muted { 0.0 } else { state.level })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_render_endpoint_reports_a_unit_range_level_or_nothing() {
        if let Some(state) = read_master_volume_state() {
            assert!(state.level.is_finite());
            assert!((0.0..=1.0).contains(&state.level));
        }
    }

    #[test]
    fn repeated_com_initialization_leaves_later_reads_working() {
        let answers = read_master_volume_state().is_some();
        for _ in 0..4 {
            assert_eq!(read_master_volume_state().is_some(), answers);
        }
    }
}
