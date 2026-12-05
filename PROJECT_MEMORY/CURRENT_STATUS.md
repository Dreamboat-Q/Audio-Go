# Current project status / handoff

Last reconciled: 2026-12-05  
Repository: `Dreamboat-Q/AudioGo` · Branch: `work/audio-go-integration` · PR #2: open Draft → `main`

## Verified snapshot

| Item | Value |
|---|---|
| Integration head | `0d5a335a52c333e56fb496d6a557771fa2bf587c` |
| Main head | `6f49a5b5686f00f4af9000dff4280dee07767bea` |
| CI Validation | `47496796083` — **success**, exact SHA above |
| Test Builds | `47496793058` — **success**, exact SHA above |
| Windows artifact | `Audio-Go-Windows-x64-test`, ID `15922864063`, 5,439,641 bytes |
| Android artifact | `Audio-Go-Android-arm64-debug-test`, ID `15922504716`, 72,087,746 bytes |
| Opus benchmark | `Audio-Go-Opus-frame-benchmark`, ID `15922988960`, 910 bytes |
| Physical Windows/Android acceptance | Not performed / no device evidence |
| Local working tree | Unknown; GitHub connector cannot inspect local uncommitted files |

CI passed Frontend Prettier/ESLint/TypeScript/Bun tests; Windows Rustfmt/Clippy/Cargo/Volume Reader tests; Android Rustfmt/Clippy/JVM tests; Rust dependency audit; Vue/Vite website tests/build. Test Builds created Windows x64 and Android arm64 packages and ran the Opus benchmark. These prove automation/package creation only, not playback on physical devices.

Adaptive PR #4 remains separate Draft work; do not merge wholesale. PR #2 is the active integration line.

## Active numbered task: #24 — output-route recovery

### Resolved problems — do not repeat these investigations without new evidence

| Symptom | Root cause | Fix now in source | Regression coverage |
|---|---|---|---|
| Route recovery could depend on Activity/WebView listener | Native event was routed to frontend service-command listener | IPC special-cases output-route event into backend-owned Rust restart channel; AudioService owns restart loop | `output_route_change_is_dispatched_to_backend_not_webview` |
| Duplicate route notifications caused repeated restarts | Callback bursts / concurrent session transitions | Native callback debounce; backend coalescing, cooldown and serialized transitions | `output_route_restart_loop_coalesces_duplicate_native_notifications` |
| Route change during pause could restart unexpectedly | Restart did not respect explicit playback state | Hold pending request until user resumes | `output_route_restart_received_while_paused_waits_for_user_resume` |
| Late event could revive stopped playback | Queued notification outlived active session | Ignore queued route event when stream is stopped | `stopped_stream_ignores_a_queued_output_route_notification` |
| Local audio restart killed PC control channel | Session manager aborts old WebSocket on session recreation | Reconnect WebSocket with prior target IP/device ID after rebuild | `restarting_session_should_restore_the_websocket_control_channel` |
| Oboe disconnect appeared as network loss | Output device unavailable was mapped to link-loss path | Android `DeviceNotAvailable` requests local output-session recovery | Backend route path |

### Still open

- Android API 26–36 `AudioDeviceCallback` detects output additions/removals, but cannot guarantee a route switch when the available-device set stays unchanged.
- API-37 AAudio routing callback is not integrated; current compile SDK is 36 and Rust `oboe` crate is 0.6.1. Investigate SDK/NDK and a minimal compatible binding path without raising minSdk or losing API 26–36 support.
- Physical Windows endpoint and Android speaker/wired/Bluetooth route tests remain unperformed.
- The backend path passes CI, but real background route switching is not physically accepted yet.

## Remaining non-microphone work

- **#25 sample-rate/channel conversion:** WASAPI reads WAVEFORMATEXTENSIBLE channel masks, performs channel-aware downmix, then resamples non-48 kHz sources to 48 kHz stereo. Native 48 kHz stereo bypasses conversion. Synthetic tests cover channel masks/mapping, tone preservation, chunk continuity, reset and bounds. Next: review edge cases; validate driver mapping, clock drift and sound quality on Windows hardware.
- **#26 background playback:** Android foreground-service playback, wake/Wi-Fi locks and recents-swipe independence are implemented. Screen-off, Doze and vendor battery policy remain to test. `START_NOT_STICKY` does not guarantee process-death restart.
- **#1–#7, #19–#20, #22–#23:** source/automated coverage exists; remaining work is physical validation (volume/mute, keepalive, latency calibration, congested Wi-Fi, reconnect, packet loss and AP/hotspot/network switching).
- **#18:** Opus benchmark exists; production stays at 10 ms. Do not change packetization from encoder-only data.
- **#8–#17 and #21:** intentionally deferred microphone phase.

## Next actions

1. Review API-37 callback feasibility and compatibility cost; at most three distinct approaches, then document/park if not justified.
2. Review #25 downmix/channel-mask/resampler edge cases; change code only for a demonstrated defect, then run Windows CI.
3. Review #26 service lifecycle and finish non-microphone automated gates.
4. Only then do one coordinated Windows + Android physical acceptance pass for playback, routes, background, volume/mute, reconnect, network changes and latency.
5. Microphone work remains last.

## Estimate and caveats

Active task: **#24**. Route-restart implementation is substantially complete; remaining engineering is API-37 feasibility and device acceptance. Estimate: 2–4 focused hours for the engineering review, subject to NDK/API compatibility. Whole non-microphone project: roughly 1–2 focused development days plus one 2–4 hour coordinated device-acceptance session and any fixes. Estimates are uncertain, not measured time.

Older notes saying the WebView listener remained in the route-restart critical path or that CI on `80eb760` was pending are historical and superseded by this handoff and successful runs on `0d5a335a52c333e56fb496d6a557771fa2bf587c`.
