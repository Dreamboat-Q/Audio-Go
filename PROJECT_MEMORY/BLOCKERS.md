# Active blockers and next actions

Last reconciled: 2026-12-05 · Last application-code SHA: `62b2b5fbef0bb1fbab62eda610773eca8eb85b19`

## #24 — Output-route recovery

### Resolved; do not investigate again without new evidence
- Native route event no longer relies on a Tauri WebView/Activity listener: IPC forwards it to Rust backend-owned restart channel. Test: `output_route_change_is_dispatched_to_backend_not_webview`.
- Duplicate native events are debounced/coalesced and session restarts serialized. Test: `output_route_restart_loop_coalesces_duplicate_native_notifications`.
- Route changes during pause defer until resume. Test: `output_route_restart_received_while_paused_waits_for_user_resume`.
- Stale events cannot revive stopped playback. Test: `stopped_stream_ignores_a_queued_output_route_notification`.
- Session rebuild restores the PC control WebSocket using the prior target IP/device ID. Test: `restarting_session_should_restore_the_websocket_control_channel`.
- Oboe DeviceNotAvailable maps to local output-session recovery, not network link-loss.

### Remaining / parked
- Correct platform boundary: Oboe's current guide says AAudio route changes disconnect streams before Android API 37; the existing disconnect recovery path covers that implementation path. Do not keep describing API 26–36 as a known same-device-set blind spot.
- API 37+ may keep the stream alive when a route change preserves the audio configuration and signals `AAudioStream_routingChangedCallback`. Not integrated.
- Three approaches assessed: (1) wait for a current maintained Rust wrapper; current published `oboe` Rust crate is 0.6.1 and documents no route callback setter; (2) fork/update the Rust wrapper, Oboe native library and FFI bindings to Oboe 1.11.0; (3) retain current AAudio disconnect recovery and park the API-37-only same-config case. Selected #3 until there is API-37 hardware / a stable binding that makes the cost justified.
- Physical Windows output endpoint and Android speaker/wired/Bluetooth route tests remain unperformed.

## #25 — WASAPI format conversion and resampler

### Fixed in current source; CI pending
- **Capture-thread input allocation:** `remainder` had only ~two FFT blocks of capacity but the API accepts a ring-sized input packet; `extend_from_slice` could allocate during capture. Now capacity is maximum design-bound samples plus one partial FFT block (checked arithmetic). Test: `should_not_grow_staging_or_output_buffers_on_a_full_ring_packet`.
- **Unknown format misdecode:** parser treated every non-float WAVEFORMATEXTENSIBLE GUID as PCM. It now accepts only the PCM and IEEE-float subformats / legacy tags, rejecting unsupported tags and incomplete extensions. Tests cover PCM acceptance, unsupported GUID and truncated extension.
- **Capture discontinuity left stale filter state — now fixed:** WASAPI GetBuffer returned flags, but DATA_DISCONTINUITY was not handled even though CaptureResampler::reset() existed. The packet path now resets the converter before processing a discontinuous packet. `resets_resampler_only_when_wasapi_reports_data_discontinuity` proves a SILENT-only packet does not reset, and output after a discontinuity matches a newly constructed resampler.
- Existing channel-mask-aware downmix and sample-rate conversion remain intact.
- CI on `a6e2c2c` failed before backend tests at Rustfmt only; a GUID constructor's line wrapping was corrected in `0f4e032`. CI on `0f4e032` has Android backend success and was running Windows Volume Reader Tests; Windows and Android builds succeeded. Current CI Validation `47504422456` and Test Builds `47504419299` target the new discontinuity fix in `62b2b5f`; do not claim green until they complete.
- Physical driver layouts, clock drift and audible quality still need the unified Windows acceptance pass.

## #26 and remaining non-microphone acceptance

- Android foreground-service playback and wake/Wi-Fi lock path exist. Source review found no code change justified: Activity unbind/recents swipe does not stop the started foreground service; explicit pause/stop releases locks. Screen-off, Doze and OEM battery policy still need device validation. `START_NOT_STICKY` does not guarantee process-death restart.
- Tasks #1–#7 and #19–#23 have source/automated coverage; physical gain/mute/keepalive, latency calibration, congested Wi-Fi, reconnect, loss/reordering, AP/hotspot and route tests remain.

## #18 — frame tuning held

Production Opus frame duration remains 10 ms. Encoder-only benchmark is not end-to-end evidence. Do not change the packet contract until sender/pacer/receiver/jitter/decode and device evidence all agree.

## Unified acceptance

No physical Windows/Android playback acceptance is recorded. Run one combined acceptance after non-microphone code and automation are stable; do not ask for fragmented preliminary tests. Microphone (#8–#17, #21) remains last.
