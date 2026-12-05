# Current project status / handoff

Last reconciled: 2026-12-05  
Repository: `Dreamboat-Q/AudioGo` · Branch: `work/audio-go-integration` · PR #2: open Draft → `main`

## Verified snapshot

| Item | Value |
|---|---|
| Last application-code commit | `26c83239108c5ef8e407b29551ab7d8d32453b35` |
| Current branch head | Re-query GitHub ref on every recovery; the branch may advance with documentation-only commits |
| Main head | `6f49a5b5686f00f4af9000dff4280dee07767bea` |
| Current CI Validation | Run `47505051800` on `26c8323`, **SUCCESS** |
| Current Test Builds | Run `47505045658` on `26c8323`, **SUCCESS** |
| Current artifacts | Windows `15925793981`; Android `15926377493`; Opus benchmark `15925569371` |
| Physical Windows/Android acceptance | Not performed / no device evidence |
| Local working tree | Unknown; GitHub connector cannot inspect local uncommitted files |

CI on exact application SHA `26c8323` passed all jobs: Windows Rustfmt, Clippy PC, Cargo tests and Windows Volume Reader tests; Android Rustfmt, Clippy Android and JVM unit tests; frontend Prettier/ESLint/TypeScript/Bun tests; website tests/build; and Rust dependency audit. Test Builds on the same SHA created Windows x64, Android arm64 and Opus benchmark artifacts. These results validate code compilation/tests and package generation only, not physical playback or device acceptance.

Adaptive PR #4 remains a separate Draft branch. Its current scope includes USB/ADB TCP adaptation, which conflicts with the approved wireless-only requirement; **do not merge it wholesale**. If useful, selectively port only the Wi-Fi/LAN UDP logic after removing wired paths and preserving the MIT attribution/notice. PR #2 (`work/audio-go-integration`) remains the active integration line.

## Task #24 — output-route recovery

### Resolved implementation issues — do not reopen without new evidence

| Symptom | Cause | Fix now in source | Regression coverage |
|---|---|---|---|
| Recovery depended on Activity/WebView presence | Native route event was forwarded to frontend listener | IPC dispatches directly to Rust backend-owned restart queue; AudioService owns recovery | `output_route_change_is_dispatched_to_backend_not_webview` |
| Duplicate route events restarted repeatedly | Notification bursts / concurrent transitions | Native debounce plus backend coalescing, cooldown and serialized session changes | `output_route_restart_loop_coalesces_duplicate_native_notifications` |
| Route event during pause restarted unexpectedly | Recovery ignored explicit playback state | Defer until explicit resume | `output_route_restart_received_while_paused_waits_for_user_resume` |
| Late event revived stopped playback | Queued event outlived session | Ignore route request when stream is stopped | `stopped_stream_ignores_a_queued_output_route_notification` |
| Local stream rebuild lost PC WebSocket | Session manager aborts old control socket | Restore previous target IP/device ID after local session rebuild | `restarting_session_should_restore_the_websocket_control_channel` |
| Oboe output disconnect looked like network loss | Local device-unavailable was mapped to link loss | Android requests local output-session recovery |

### API boundary — corrected

- The old handoff claim that API 26–36 had an uncovered “same available-device set” route-change gap was too broad. Oboe's current guide says **before Android API 37, AAudio disconnects the stream when routed devices change**; the existing `DeviceNotAvailable` recovery path is intended to handle that disconnect. Physical device validation is still required.
- **API 37+ adds a new case:** if the route changes but the stream configuration remains compatible, AAudio can keep the stream open and fire `AAudioStream_routingChangedCallback`. That callback is not integrated yet; the Android inventory callback cannot detect a route change when the set of available devices stays unchanged.
- Current Rust dependency is `oboe 0.6.1`; its documented builder API does not expose a routing callback setter. Upstream native Oboe 1.11.0 adds this callback. Three options assessed: wait for a maintained Rust wrapper update; fork/update the Rust wrapper + native Oboe/bindings; or retain the current API-26–36 disconnect recovery and park API-37 same-config callback. The third is selected for now: it avoids a wide unverified audio dependency fork. Revisit only with API-37 hardware or a stable wrapper path.
- Physical Windows endpoint and Android speaker/wired/Bluetooth route acceptance remains outstanding.

## Task #22 — Wi-Fi/network discovery lifecycle

### Fixed in source; CI validated on exact SHA `26c8323`

- **Leaked mDNS listener across stop/restart or bind failure:** `start_listening_for_streamers` previously spawned mDNS as a detached Tokio task before `PresenceListener::new` had bound the UDP discovery port. Only the main `DiscoveryListener` handle was stored, so stop/restart aborted the main listener but left mDNS running; a UDP bind error also returned after mDNS had already been started.
- mDNS is now spawned inside the discovery supervisor's `JoinSet`. The mDNS sender is passed into `DiscoveryListener::spawn`; its task is owned alongside UDP receive, heartbeat and subnet probe. Aborting the stored outer task drops the JoinSet and cancels all child workers. The UDP listener is created/bound before `DiscoveryListener::spawn`, so bind failure no longer leaves an mDNS task behind.
- Changed files: `gemacast-mobile/src-tauri/src/services/discovery/commands.rs` and `listener.rs`. Source was fetched back at current SHA and blob hashes verified.
- Existing network-switch support remains: multicast memberships refresh every 3 seconds; interface enumeration is cached for up to 5 seconds; presence broadcasts are recalculated every loop; the subnet probe is suppressed during active streaming to avoid 2.4 GHz airtime spikes.
- Remaining: physical Wi-Fi/AP/hotspot transitions, repeated start/stop and discovery rebind timing. The mDNS lifecycle change passes Windows and Android CI on exact SHA `26c8323`.

## Task #25 — WASAPI conversion / sample-rate path

### Three hardening fixes in current source; CI passed on exact SHA `26c8323`

- **Input staging real-time allocation:** `CaptureResampler::remainder` previously reserved only about two processing chunks although a call could contain a full capture-ring-sized packet. A large packet could grow the Vec on the capture thread. It now reserves the design-bound packet plus one partial FFT block, using checked arithmetic. Regression test: `should_not_grow_staging_or_output_buffers_on_a_full_ring_packet`.
- **Unsupported WASAPI formats silently decoded as PCM:** the parser previously treated every non-float extensible GUID as integer PCM, including unknown subformats and truncated extensions. It now explicitly accepts only PCM / IEEE-float legacy tags and PCM / IEEE-float extensible GUIDs, and rejects unknown or short formats. Tests include PCM acceptance, unknown GUID rejection and short-extension rejection.
- **WASAPI data discontinuity did not reset interpolation history:** GetBuffer flags were read, but only SILENT was handled; DATA_DISCONTINUITY was ignored even though CaptureResampler::reset() existed. The capture path now resets the resampler before processing a packet marked DATA_DISCONTINUITY. Regression test `resets_resampler_only_when_wasapi_reports_data_discontinuity` proves SILENT alone does not reset, and post-discontinuity output matches a fresh resampler.
- Existing channel-mask-aware downmix and non-48 kHz to 48 kHz stereo resampling remain in place; native 48 kHz stereo bypasses conversion.

Remaining #25 acceptance: validate real driver layouts, clock drift and audible quality on Windows hardware in the unified device pass.

## Other work

- **#26 background playback:** lifecycle source review found no evidence-backed code defect requiring a change: started foreground service remains independent of Activity unbinding/recents swipe; playback owns partial wake lock and Wi-Fi lock, and explicit stop releases them. Screen-off, Doze and vendor battery-policy checks remain. `START_NOT_STICKY` does not guarantee process-death restart; do not conflate this with recents-swipe survival.
- **#1–#7, #19–#20, #22–#23:** source and automated coverage exist. First static review of #19 adaptive jitter and #23 packet-loss/reorder/PLC paths found no evidence-backed source defect. #19 uses bounded IAT/gap history, 500 ms concealment/recovery windows, controlled target hysteresis/ramping and fixed staging windows. #23 covers sequence reorder/stale handling, PLC/rebuffer, stream reanchor, bounded PCM assembly and separate local queue-drop accounting. Physical Windows/Android volume/mute, keepalive, latency calibration, congested Wi-Fi, reconnect, packet loss, AP/hotspot and network switching remain. #20's link-loss recovery uses a 2 s probe interval, 2 s per-probe timeout and 60 s budget; the separate 5 s HTTPS probe in `TokioSessionManager` only backs up a silent WebSocket control heartbeat.
- **#18:** encoder benchmark exists; production remains 10 ms. Do not change packetization on encoder-only results.
- **#8–#17 and #21:** intentionally deferred microphone phase.

## Next sequence

1. Continue remaining non-microphone source review and cross-task integration checks; first static reviews of #19 and #23 are recorded as clean at source SHA `26c8323`.
2. Once non-microphone code and automation are stable, run one coordinated Windows + Android physical playback acceptance covering volume/mute, routes, background, reconnect, network changes, packet loss and perceived latency.
3. Microphone work remains last.

## Estimate

Active implementation task: **#25** — three evidence-backed WASAPI/resampler fixes are committed and CI/builds are green on `26c8323`. #22 mDNS lifecycle cleanup is also CI-validated. Physical acceptance remains. Rough whole non-microphone estimate remains 1–2 focused development days plus one 2–4 hour coordinated device-acceptance session and any resulting fixes. This is a planning estimate, not measured time.
