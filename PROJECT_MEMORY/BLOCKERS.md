# Active blockers and next actions

Last reconciled: 2026-12-05

## #18 — Low-latency frame/transport tuning (benchmark implemented; production tuning held)

- Current supported Wi-Fi/LAN UDP path remains on a fixed 10 ms Opus frame.
- Reproducible Windows CI benchmark compares 2.5/5/10/20 ms using the production encoder configuration and reports p50/p95 encode-call wall time, packet rate, Opus payload size and estimated IPv4/UDP rate.
- One CI run showed the expected trade-off: 2.5 ms adds packet overhead; 20 ms reduces estimated IPv4/UDP rate about 9.8% vs 10 ms but adds 10 ms packetization. This is an encoder-only benchmark, not full-path latency.
- Keep 2.5/5 ms as future lower-packetization candidates; do not change production while capture, pacer, sequence/PLC, PCM reassembly and decoder still require a 10 ms unit.
- Next work only if pursuing lower latency: design a backward-compatible end-to-end frame contract and add receiver/pacer/jitter tests before any production switch.

## #24 — Audio device / Bluetooth output-route changes (partial; control-channel restoration added 2026-12-05)

- Windows CPAL loopback monitors the default output endpoint and restarts capture on endpoint change/removal.
- Android Oboe output-stream `DeviceNotAvailable` now emits the internal `OUTPUT_ROUTE_CHANGED` command and requests a local session rebuild rather than treating an output change as network loss.
- Frontend `OutputRouteRestartCoordinator` coalesces concurrent route notifications and enforces a 750 ms cooldown; tests cover coalescing, cooldown and retry after a failed restart.
- A further lifecycle audit found `TokioSessionManager::start_session()` aborts the old WebSocket. Commit `80eb760` now re-establishes the control WebSocket after a route-driven playback session rebuild, using the previous target IP and device ID; a Rust regression test covers this.
- CI/build on `69d3dc1`: Frontend Checks, Android backend, dependency audit and Vue/Vite succeeded; Test Builds produced Windows and Android packages. Windows backend was still running at the time of the checkpoint. `80eb760` CI/Test Builds are still pending/in progress.
- Added Kotlin AudioDeviceCallback to detect output-device additions/removals, debounce by 350 ms, and request a silent session rebuild. Paused playback defers the rebuild until resume. Four JVM tests cover the device snapshot tracker; CI/build passed on SHA 3ff1e250feae25050f1931b184e953c287223a4b.
- This does not guarantee detection when Android changes the active route among devices that were already present in the available-output set. Android API 37 provides AAudioStreamBuilder_setRoutingChangedCallback; current compile SDK is 36 and the project uses Rust oboe 0.6.1, so full coverage requires an SDK/NDK and native Oboe/Rust bridge upgrade. References are recorded in DECISIONS.md.
- Physical speaker/wired-headphone/Bluetooth route transition tests remain part of the unified playback acceptance gate.

## #25 — Sample-rate / channel conversion (partial)

- Windows WASAPI capture converts non-48 kHz or non-stereo input to the 48 kHz stereo stream.
- Synthetic tests cover sample-rate conversion, channel separation, tone preservation, chunk continuity, identity-rate behaviour, reset and buffer bounds. Current Windows capture decodes native formats, downmixes non-stereo sources, and resamples non-48 kHz input to 48 kHz stereo while leaving native 48 kHz stereo unresampled.
- No source change was needed in this session. Hardware clock drift, driver-specific capture quality and unnecessary-resampling behaviour remain to be verified on target devices.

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

- Background limitation: Kotlin route changes currently flow through the Rust IPC listener into a Tauri frontend `service-command` event. Behaviour when the Activity/WebView listener is absent after recents removal is not yet verified; keep #24 partial until a backend-owned route restart path or device evidence closes this gap.
