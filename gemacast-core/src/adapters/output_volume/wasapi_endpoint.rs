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

        // The endpoint scalar is an audio-tapered slider position, not a
        // linear PCM gain. Read dB and convert it to a linear amplitude ratio
        // before sending it to Android's multiplicative volume mixer.
        let endpoint_scalar = normalize_level(endpoint.GetMasterVolumeLevelScalar().ok()?)?;
        let level_db = endpoint.GetMasterVolumeLevel().ok()?;
        let level = endpoint_db_to_linear_gain(level_db, endpoint_scalar)?;
        let muted = mute_state_or_muted_on_error(
            endpoint.GetMute().map(|value| value.as_bool()),
        );

        Some(OutputVolumeState { level, muted })
    }
}

/// Read Audio-Go's per-process Windows Volume Mixer session.
///
/// The desktop app keeps a low-level render stream open so Windows creates a
/// normal audio session for this process. The session slider and endpoint master
/// volume are independent gain stages; the combined gain is sent to Android
/// because the Application Loopback path is treated as pre-endpoint-volume.
pub fn read_application_session_state() -> Option<OutputVolumeState> {
    let endpoint_state = read_master_volume_state()?;
    let session_state = read_current_process_session_state();

    match session_state {
        Some(session) => Some(OutputVolumeState {
            // The Android stream should follow both Windows master volume and
            // Gemacast's own Volume Mixer session slider. Both controls are
            // independent gain stages in the Windows render path.
            level: combine_session_and_endpoint_gain(session.level, endpoint_state.level)?,
            muted: session.muted || endpoint_state.muted,
        }),
        None => Some(OutputVolumeState {
            // Until the Gemacast render session exists, still synchronize the
            // Windows endpoint master-volume gain.
            level: endpoint_state.level,
            muted: endpoint_state.muted,
        }),
    }
}

fn combine_session_and_endpoint_gain(session_gain: f32, endpoint_gain: f32) -> Option<f32> {
    let session_gain = normalize_level(session_gain)?;
    let endpoint_gain = normalize_level(endpoint_gain)?;
    normalize_level(session_gain * endpoint_gain)
}

/// If Windows cannot confirm a mute state, silence is safer than reporting unmuted.
fn mute_state_or_muted_on_error<E>(result: Result<bool, E>) -> bool {
    result.unwrap_or(true)
}

fn endpoint_db_to_linear_gain(level_db: f32, endpoint_scalar: f32) -> Option<f32> {
    let scalar = normalize_level(endpoint_scalar)?;
    if !level_db.is_finite() {
        return None;
    }
    if scalar == 0.0 {
        return Some(0.0);
    }
    normalize_level(10.0_f32.powf(level_db / 20.0))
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
            let muted = mute_state_or_muted_on_error(
                volume.GetMute().map(|value| value.as_bool()),
            );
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
    fn app_and_endpoint_gains_are_multiplied_without_conflating_zero_with_mute() {
        assert_eq!(combine_session_and_endpoint_gain(0.5, 0.4), Some(0.2));
        assert_eq!(combine_session_and_endpoint_gain(0.0, 0.4), Some(0.0));
        assert_eq!(combine_session_and_endpoint_gain(0.5, f32::NAN), None);
    }

    #[test]
    fn endpoint_db_is_converted_to_linear_amplitude_gain() {
        assert_eq!(endpoint_db_to_linear_gain(0.0, 1.0), Some(1.0));
        let minus_six_db = endpoint_db_to_linear_gain(-6.0, 0.5).unwrap();
        assert!((minus_six_db - 0.5011872).abs() < 0.0001);
        let minus_twenty_db = endpoint_db_to_linear_gain(-20.0, 0.1).unwrap();
        assert!((minus_twenty_db - 0.1).abs() < 0.0001);
    }

    #[test]
    fn endpoint_zero_volume_and_invalid_levels_are_handled_safely() {
        assert_eq!(endpoint_db_to_linear_gain(-96.0, 0.0), Some(0.0));
        assert_eq!(endpoint_db_to_linear_gain(f32::NAN, 0.5), None);
        assert_eq!(endpoint_db_to_linear_gain(-6.0, f32::INFINITY), None);
    }

    #[test]
    fn default_render_endpoint_reports_a_unit_range_level_or_nothing() {
        if let Some(state) = read_master_volume_state() {
            assert!(state.level.is_finite());
            assert!((0.0..=1.0).contains(&state.level));
        }
    }

    #[test]
    fn a_successful_mute_read_preserves_the_reported_state() {
        assert!(mute_state_or_muted_on_error::<()>(Ok(true)));
        assert!(!mute_state_or_muted_on_error::<()>(Ok(false)));
    }

    #[test]
    fn a_failed_mute_read_fails_closed_as_muted() {
        assert!(mute_state_or_muted_on_error::<()>(Err(())));
    }

    #[test]
    fn repeated_com_initialization_leaves_later_reads_working() {
        let answers = read_master_volume_state().is_some();
        for _ in 0..4 {
            assert_eq!(read_master_volume_state().is_some(), answers);
        }
    }
}
