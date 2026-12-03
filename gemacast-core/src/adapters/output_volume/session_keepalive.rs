//! Windows render-session keepalive.
//!
//! A very low-level 20 Hz pilot tone keeps a real render session associated with
//! the Audio-Go process. This makes Audio-Go visible in the Windows Volume Mixer
//! and gives the app a per-process session whose volume can be observed separately
//! from the system endpoint volume.

use std::f32::consts::TAU;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

const TONE_FREQUENCY_HZ: f32 = 20.0;
const TONE_AMPLITUDE: f32 = 0.001;

pub struct SessionKeepalive {
    _stream: cpal::Stream,
}

impl SessionKeepalive {
    pub fn start() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "No default Windows render device is available".to_string())?;
        let supported = device
            .default_output_config()
            .map_err(|error| format!("Could not query default render format: {error}"))?;
        let sample_rate = supported.sample_rate().0 as f32;
        let channels = supported.channels() as usize;
        let config: cpal::StreamConfig = supported.clone().into();

        let stream = match supported.sample_format() {
            cpal::SampleFormat::F32 => {
                let mut phase = 0.0_f32;
                device.build_output_stream(
                    &config,
                    move |output: &mut [f32], _| {
                        fill_tone(output, channels, sample_rate, &mut phase);
                    },
                    |error| tracing::warn!("[AudioSession] Render stream error: {error}"),
                    Some(Duration::from_millis(100)),
                )
            }
            cpal::SampleFormat::I16 => {
                let mut phase = 0.0_f32;
                device.build_output_stream(
                    &config,
                    move |output: &mut [i16], _| {
                        fill_tone_i16(output, channels, sample_rate, &mut phase);
                    },
                    |error| tracing::warn!("[AudioSession] Render stream error: {error}"),
                    Some(Duration::from_millis(100)),
                )
            }
            cpal::SampleFormat::U16 => {
                let mut phase = 0.0_f32;
                device.build_output_stream(
                    &config,
                    move |output: &mut [u16], _| {
                        fill_tone_u16(output, channels, sample_rate, &mut phase);
                    },
                    |error| tracing::warn!("[AudioSession] Render stream error: {error}"),
                    Some(Duration::from_millis(100)),
                )
            }
            format => {
                return Err(format!(
                    "Unsupported default render sample format: {format:?}"
                ));
            }
        }
        .map_err(|error| format!("Could not create Audio-Go render session: {error}"))?;

        stream
            .play()
            .map_err(|error| format!("Could not start Audio-Go render session: {error}"))?;

        tracing::info!(
            sample_rate,
            channels,
            frequency_hz = TONE_FREQUENCY_HZ,
            amplitude = TONE_AMPLITUDE,
            "Started inaudible Audio-Go render-session keepalive"
        );

        Ok(Self { _stream: stream })
    }
}

fn fill_tone(output: &mut [f32], channels: usize, sample_rate: f32, phase: &mut f32) {
    if channels == 0 || sample_rate <= 0.0 {
        output.fill(0.0);
        return;
    }

    let phase_step = TAU * TONE_FREQUENCY_HZ / sample_rate;
    for frame in output.chunks_mut(channels) {
        let sample = phase.sin() * TONE_AMPLITUDE;
        for channel in frame {
            *channel = sample;
        }
        *phase += phase_step;
        if *phase >= TAU {
            *phase -= TAU;
        }
    }
}

fn fill_tone_i16(output: &mut [i16], channels: usize, sample_rate: f32, phase: &mut f32) {
    if channels == 0 || sample_rate <= 0.0 {
        output.fill(0);
        return;
    }

    let phase_step = TAU * TONE_FREQUENCY_HZ / sample_rate;
    for frame in output.chunks_mut(channels) {
        let sample = (phase.sin() * TONE_AMPLITUDE * i16::MAX as f32) as i16;
        frame.fill(sample);
        *phase += phase_step;
        if *phase >= TAU {
            *phase -= TAU;
        }
    }
}

fn fill_tone_u16(output: &mut [u16], channels: usize, sample_rate: f32, phase: &mut f32) {
    if channels == 0 || sample_rate <= 0.0 {
        output.fill(u16::MAX / 2);
        return;
    }

    let phase_step = TAU * TONE_FREQUENCY_HZ / sample_rate;
    for frame in output.chunks_mut(channels) {
        let sample = ((phase.sin() * TONE_AMPLITUDE * 0.5 + 0.5) * u16::MAX as f32) as u16;
        frame.fill(sample);
        *phase += phase_step;
        if *phase >= TAU {
            *phase -= TAU;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keepalive_tone_stays_below_the_configured_peak() {
        let mut phase = 0.0;
        let mut samples = vec![0.0; 960];
        fill_tone(&mut samples, 2, 48_000.0, &mut phase);
        assert!(samples.iter().any(|sample| sample.abs() > 0.0));
        assert!(samples.iter().all(|sample| sample.abs() <= TONE_AMPLITUDE));
    }

    #[test]
    fn keepalive_tone_has_no_dc_offset() {
        let mut phase = 0.0;
        let mut samples = vec![0.0; 96_000];
        fill_tone(&mut samples, 2, 48_000.0, &mut phase);
        let mean = samples.iter().map(|sample| *sample as f64).sum::<f64>() / samples.len() as f64;
        assert!(mean.abs() < 1e-6);
    }
}
