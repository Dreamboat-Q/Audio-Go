use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};

use super::{OutputVolumeState, normalize_level};

pub fn read_master_volume_state() -> Option<OutputVolumeState> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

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
