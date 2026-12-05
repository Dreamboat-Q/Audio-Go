# Active blockers and next actions

Last reconciled: 2026-12-05 · Current head: `0d5a335a52c333e56fb496d6a557771fa2bf587c`

## #24 — Output-route recovery: implementation bugs resolved; platform gap remains

### Resolved — do not re-investigate without new contrary evidence

- **Activity/WebView dependency:** IPC server dispatches native route changes into the Rust backend-owned `route_restart_tx`; `AudioService::run_output_route_restart_loop` owns recovery. Test: `output_route_change_is_dispatched_to_backend_not_webview`.
- **Duplicate callback / concurrent restart storm:** native inventory callback debounce + backend coalescing, cooldown and serialized session transitions. Test: `output_route_restart_loop_coalesces_duplicate_native_notifications`.
- **Paused playback:** restart remains pending until explicit resume. Test: `output_route_restart_received_while_paused_waits_for_user_resume`.
- **Late event after stop:** queued route event cannot revive stopped playback. Test: `stopped_stream_ignores_a_queued_output_route_notification`.
- **Control WebSocket lost on audio restart:** rebuild restores the channel using previous target IP/device ID. Test: `restarting_session_should_restore_the_websocket_control_channel`.
- **Oboe output disconnect misclassified as network loss:** Android `DeviceNotAvailable` requests local output-session recovery.
- Validation on exact SHA `0d5a335a52c333e56fb496d6a557771fa2bf587c`: CI `47496796083` and Test Builds `47496793058` both succeeded.

### Still open

- Android API 26–36 `AudioDeviceCallback` detects output-device additions/removals, but cannot guarantee active-route changes when the available-device set stays unchanged.
- API-37 `AAudioStreamBuilder_setRoutingChangedCallback` is not integrated. Current compile SDK is 36 and Rust `oboe` is 0.6.1. Assess a compatible SDK/NDK/binding path without raising minSdk or breaking API 26–36.
- Physical Windows output endpoint and Android speaker/wired/Bluetooth route tests remain unperformed.

The old claim that route restart depends on a Tauri WebView `service-command` listener is superseded and false for the current head.

## #25 — Sample-rate/channel conversion

- WASAPI parses WAVEFORMATEXTENSIBLE channel masks, downmixes multi-channel input and resamples non-48 kHz input to 48 kHz stereo. Native 48 kHz stereo bypasses conversion.
- Synthetic tests cover channel masks/routing, channel separation, tone preservation, chunk continuity, reset and bounds.
- Next: review mask edge cases and resampler lifecycle; patch only demonstrated defects. Physical clock drift, driver-specific layout and quality remain unverified.

## #26 and #1–#7 — physical acceptance outstanding

- Source implementations exist for volume/mute, digital-silence keepalive, latency estimate and Android foreground playback.
- Verify physical Windows Volume Mixer/session gain/mute/output behaviour and Android independent gain/background lifecycle.
- `START_NOT_STICKY` does not guarantee Android process-death auto-restart.

## #19 / #20 / #22 / #23 — field acceptance outstanding

- Adaptive jitter/Opus quality, reconnect, Wi-Fi/network-switch recovery and packet-loss/reordering/PLC paths have source and automated coverage.
- Physical congested-Wi-Fi, AP/hotspot switch, transient link loss, packet-loss recovery and acoustic latency calibration have not been performed.

## #18 — frame tuning intentionally held

- Production Opus frame duration remains 10 ms. The 2.5/5/10/20 ms CI benchmark measures encoder and packet overhead, not end-to-end/acoustic latency.
- Do not change the 10 ms contract without full sender/pacer/receiver/jitter/decode compatibility and device evidence.

## Unified physical acceptance

No Windows or Android physical playback acceptance is recorded. Do not request fragmented early tests. After all non-microphone code and automation are complete, perform one coordinated Windows + Android acceptance pass.

## Blocker policy

Maximum three genuinely different approaches per blocker. Record symptom, cause, each approach/result, chosen fix, regression test, remaining limitation and next action. If still blocked, park and work on another independent task. Microphone work remains last.
