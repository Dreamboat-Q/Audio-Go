//! Receives Android microphone PCM and renders it into the Windows virtual cable.

use gemacast_core::adapters::reverse_mic_output::ReverseMicOutput;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::task::JoinSet;

const LISTEN_ADDR: &str = "0.0.0.0:17878";
const SAMPLES_PER_FRAME: usize = 960; // 20 ms at 48 kHz
const FRAME_BYTES: usize = SAMPLES_PER_FRAME * 2;

pub fn spawn(set: &mut JoinSet<()>) {
    set.spawn(async {
        if let Err(error) = run().await {
            tracing::error!("[ReverseMic] Server stopped: {error}");
        }
    });
}

async fn run() -> Result<(), String> {
    let listener = TcpListener::bind(LISTEN_ADDR)
        .await
        .map_err(|error| format!("Could not bind reverse microphone port {LISTEN_ADDR}: {error}"))?;
    tracing::info!("[ReverseMic] Listening on {LISTEN_ADDR}");

    loop {
        let (mut socket, peer) = listener
            .accept()
            .await
            .map_err(|error| format!("Reverse microphone accept failed: {error}"))?;
        socket
            .set_nodelay(true)
            .map_err(|error| format!("Could not enable TCP_NODELAY: {error}"))?;

        tracing::info!("[ReverseMic] Android microphone connected: {peer}");
        let mut output = match ReverseMicOutput::start() {
            Ok(output) => output,
            Err(error) => {
                tracing::warn!("[ReverseMic] Cannot open virtual microphone output: {error}");
                continue;
            }
        };

        let mut bytes = [0_u8; FRAME_BYTES];
        let mut pcm = [0_i16; SAMPLES_PER_FRAME];
        let mut dropped_frames = 0_u64;

        loop {
            if let Err(error) = socket.read_exact(&mut bytes).await {
                tracing::info!("[ReverseMic] Android microphone disconnected ({peer}): {error}");
                break;
            }

            for (sample, pair) in pcm.iter_mut().zip(bytes.chunks_exact(2)) {
                *sample = i16::from_le_bytes([pair[0], pair[1]]);
            }

            if !output.push_mono_pcm16(&pcm) {
                dropped_frames += 1;
                if dropped_frames == 1 || dropped_frames % 100 == 0 {
                    tracing::warn!(
                        dropped_frames,
                        "[ReverseMic] Virtual microphone queue full; dropping newest frame"
                    );
                }
            }
        }
    }
}
