# Active blockers and next actions

Last reconciled: 2026-12-05

## #18 — Low-latency frame/transport tuning (next implementation task)

- Current supported Wi-Fi/LAN UDP path uses a fixed 10 ms Opus frame.
- No controlled 2.5/5/10/20 ms benchmark exists yet; do not alter the production default by intuition.
- Next: add a reproducible benchmark for encode CPU and time distribution, packet size, packets per second, and estimated IPv4/UDP overhead. Compare stability and queueing implications before choosing any default.

## #24 — Audio device / Bluetooth output-route changes (partial)

- Windows CPAL loopback monitors the default output endpoint and restarts capture on endpoint change/removal.
- Android Oboe output-stream `DeviceNotAvailable` enters the existing link-loss/reconnect path.
- No proactive Android `AudioDeviceCallback` is wired for route transitions that leave the stream open. This is the remaining implementation gap.
- Physical speaker/wired-headphone/Bluetooth route transition tests remain part of the unified playback acceptance gate.

## #25 — Sample-rate / channel conversion (partial)

- Windows WASAPI capture converts non-48 kHz or non-stereo input to the 48 kHz stereo stream.
- Synthetic tests cover sample-rate conversion, channel separation, chunk continuity and buffer bounds.
- Hardware clock drift, driver-specific capture quality and unnecessary-resampling behavior remain to be verified on target devices.

## #19 / #20 / #22 / #23 — Implemented paths; field acceptance open

- Adaptive jitter/Opus quality control, disconnect recovery, Wi-Fi/network-switch recovery and packet-loss/reordering concealment have source implementations and automated coverage.
- Adaptive quality applies to the supported Wi-Fi/LAN UDP streaming path. Do not carry forward old notes describing unsupported alternate transport degradation.
- Physical congested-Wi-Fi, network/AP/hotspot switch and transient link-loss tests have not been performed.

## #1–#7 and #26 — Source implementation exists; coordinated device acceptance remains

- Volume/mute synchronization, digital-silence keepalive, latency estimates and Android foreground playback are present in source.
- The latency display is a partial path estimate, not calibrated acoustic ear-to-ear latency.
- Device-specific CPAL gain behavior, Volume Mixer persistence, screen-off, Doze, vendor battery behavior and process-death behavior remain unverified.

## Wireless-only cleanup gate

- Validated application SHA: `04d00b4504fd732995b87979d82e388c24225494`.
- Frontend checks, dependency audit, Android Rustfmt/Clippy/JVM tests, Windows Rustfmt/Clippy/Cargo/Volume Reader tests, and both Windows x64 / Android arm64 test builds passed.
- Phone-to-PC transport is Wi-Fi/LAN only (including Wi-Fi hotspot). No user-facing or persisted connection-mode selector remains.
- Shared `ConnectReq.mode` remains fixed to `Wifi` only for legacy wire compatibility; it cannot select another transport.
- The phone UI no longer labels localhost peers as alternate cable-based devices. Unsupported PipeWire/ScreenCaptureKit capture code/dependency remnants were removed.

## Physical-device acceptance gate

No Windows or Android physical playback acceptance is recorded. Do not request piecemeal tests. Once every non-microphone implementation task and automated check is complete, perform one coordinated Windows + Android playback acceptance pass.

## Blocker policy

For one issue, try no more than three genuinely different approaches. Record each result, then park it and move to an independent task. Microphone work remains last.
