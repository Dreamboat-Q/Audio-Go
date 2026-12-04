# Session handoff log

Append a dated entry for each substantial work session. Keep prior entries; do not rewrite history.

## 2026-12-04 — Persistent memory setup

### Work completed
- Committed the nine-file memory bootstrap as `227d64e51f48b6f1ca7b8e5d3567bdf5b3c61114` on `work/audio-go-integration`; PR #2 now points to this commit.
- Recovered available project context from prior session summaries and current GitHub state. Full historical chat transcripts for every Audio Share comparison session were not available; do not claim complete transcript recovery.
- Rechecked integration branch head and PR #2 head: both `ac8cc84d1fbd4d3d6e58ac27ee2beea4b8256919`.
- Rechecked PR #4: open draft, head `87e3e6eaa8265c080b788fda25ca04dabbd82cb0`, currently targets `main`.
- Inspected adaptive implementation patches and confirmed it is not safe to wholesale merge into integration.
- Reconfirmed PR #2 CI and Windows/Android test-build success at recorded run IDs; no physical-device test.
- Created this persistent project-memory system.

### Not done
- No application code changed in this memory-setup session.
- No adaptive implementation ported.
- No platform cleanup performed.
- No physical-device tests performed.
- No PR merged.

### Next action
Re-query current refs, then safely port adaptive #19 into a new branch based on the latest integration head. Preserve integration-only work and run targeted checks before committing.

### Evidence caveat
Historical personal-context retrieval returned summaries, not complete raw transcripts for all prior project chats. This log records only verifiable details and must not fill missing conversation history by inference.

## 2026-12-04 — Adaptive playback quality integration

### Work completed
- Rechecked PR #2/#4 and branch ancestry. PR #4's adaptive branch contained extensive microphone commits; wholesale merge would violate the user's requirement to defer microphone work.
- Compared adaptive and integration source. Selectively ported only the adaptive watchdog, CPU sampler, UDP/TCP encoder wiring, MIT attribution, and related roadmap/audit updates.
- Committed as `2a9bb5187084121677cda45bf03ae9bb5b45e50b` on `work/audio-go-integration`; updated PR #2 head.
- No microphone code was newly ported. No physical-device tests were performed.

### Validation state
- CI Validation run `47307422939`: in progress at handoff.
- Test Builds run `47307412742`: in progress at handoff.
- Congested-LAN behavior and physical-device playback acceptance remain unverified.

### Next action
Inspect CI and build results for `2a9bb5187084121677cda45bf03ae9bb5b45e50b`; fix demonstrated failures, then continue the next non-microphone item.

## 2026-12-04 — Platform-scope cleanup and validation update

### Work completed
- Verified CI workflow matrix is Windows PC + Android only, `dist-workspace.toml` release target is Windows x64 only, and the root README contains no macOS/Linux product-support instructions.
- Removed remaining app-authored macOS/Linux Wi-Fi channel detection, command invocations, parsers, and parser tests from `gemacast-core/src/network/link.rs`; committed as `a524aea015784d9b4b36b26ed83918589e098eff`.
- Reclassified roadmap item #19 as partial: adaptive Opus encoder-load control is implemented, but measured-jitter-driven Android buffer adaptation remains open.
- For adaptive code SHA `2a9bb518...`, frontend checks, dependency audit, Android Clippy/JVM tests, Windows Clippy/Cargo tests, and Windows volume-reader tests passed. Windows and Android test builds also succeeded; artifact IDs are recorded in TEST_RESULTS.md.

### Validation still pending
- Test Builds run `47309048714` for platform-cleanup commit `a524aea...` was in progress.
- The adaptive commit's aggregate CI workflow was still in post-job cleanup when last checked; required individual test jobs had succeeded.
- No physical-device or congested-LAN acceptance was performed.

### Next action
Verify the new platform-cleanup build and CI, then continue remaining non-microphone work.

## 2026-12-04 — Final verification of platform cleanup

### Work completed
- First Windows CI attempt for the platform cleanup failed only at `cargo fmt --check`; exact rustfmt diff was inspected from job logs.
- Corrected the `cfg(not(any(...)))` formatting and removed the trailing blank line; committed as `4e467733a950d2ea898caf148996f81735681fb4`.
- Confirmed PR #2 head equals `4e467733...` and still targets `main`.

### Validation evidence
- CI Validation run `47309776745`: all jobs passed. Windows Rustfmt, Clippy PC, Cargo workspace tests, and Windows volume-reader tests passed. Android Rustfmt, Clippy Android, and JVM unit tests passed. Frontend checks and dependency audit passed.
- Test Builds run `47309769080`: Windows desktop build and Android arm64 debug APK both passed.
- Artifacts: Windows ID `15828052152` (~9.5 MB); Android ID `15827844529` (~69.4 MB).
- No physical-device or congested-LAN acceptance was performed.

### Next action
Continue non-microphone work. Keep item #19 partial until measured-jitter-driven Android buffer adaptation and real network/device acceptance are addressed.

## 2026-12-04 — Wi-Fi/interface switch detection hardening

### Work completed
- Found a blind spot in the Android network identifier: interface name + MAC + local IP can remain identical after switching to another AP/network that reuses the same DHCP address.
- Added `Network.getNetworkHandle()` to the Android transport string and included the fourth field in `DiscoveryService::get_network_identifier`; no SSID/BSSID/location permission required.
- Added Rust regression coverage for same IP/MAC with different network handles and frontend coverage proving a changed network ID triggers discovery stop/start while local IP remains unchanged.
- Implementation commit `dadb12b8638ba58db348240e0c8c6eaa62a9b918`; test + formatting commit `5d33960c1b406a07575162ed670ea48ed7c6b220`.

### Validation
- CI run `47311470794`: frontend, dependency audit, Android Clippy/JVM tests, Windows Clippy/Cargo tests, and Windows volume-reader tests passed; aggregate post-job cleanup was still in progress at last check.
- Test Builds run `47311461366`: Windows x64 and Android arm64 builds passed.
- No physical Android network-switch or congested-LAN test was performed.

### Next action
Continue non-microphone work. Verify Wi-Fi/AP/hotspot/cellular transitions on a physical Android device when available.

## 2026-12-04 — Re-audited jitter-buffer implementation

- Inspected `JitterBufferManager::ingest_packets`, `JitterStats::observe`, `TargetController::target_breakdown`, and `TargetController::advance` in the integration branch.
- Confirmed the project already has packet-arrival jitter, variance, relative-arrival-delay histogram, burst clustering, sliding-window gap tracking, adaptive target depth, hysteresis, ramping, and downward probing.
- Therefore the previous note that measured-jitter-driven Android buffer adaptation remained unimplemented was incorrect. Item #19 is now recorded as implemented in source, with physical-device/congested-LAN acceptance still outstanding.
- The newly added Opus encoder watchdog complements the existing jitter-buffer adaptation rather than replacing it.

## 2026-12-04 — Packet-loss/reordering implementation audit

- Inspected `ReceiveDiagnostics`, `JitterBuffer`, `JitterBufferManager`, and `FrameDecoder`.
- Confirmed bounded sequence history and loss/duplicate/reorder/too-late/queue-drop diagnostics; 512-slot reorder buffer; 30ms clean-link and 60ms 2.4GHz tolerance; stale-packet rejection; Opus PLC and concealment state management.
- Confirmed automated unit tests cover reordering, missing sequences, duplicates, too-late packets, local queue drops, stale rejects, and concealment behaviour. CI run `47311470794` and Windows/Android Test Builds run `47311461366` passed.
- Marked task #23 implemented in source; congested-LAN and physical-device acceptance remain open.

## 2026-12-04 — Audio-route and background-playback audit

- Reviewed Windows `CpalLoopbackCapture` default-output monitor and Android `SessionPlayer` device-unavailable handling. Windows route changes restart capture; Android CPAL device-unavailable errors enter link-loss/reconnect handling. A proactive Android Bluetooth route callback is not present.
- Reviewed `GemaCastService`: foreground service owns playback independently of Activity, holds wake/Wi-Fi locks, retains media session, and `onTaskRemoved` does not stop playback. `START_NOT_STICKY` means process-death restart is not guaranteed.
- Marked #24 partial and #26 implementation-present/field-acceptance-pending. Physical route, screen-off, Doze, and vendor battery tests remain outstanding.

## 2026-12-04 — Volume and keepalive implementation audit

- Confirmed PC volume state combines default render endpoint master dB with the Audio-Go process-session level, sends linear gain and mute over the websocket, and Android applies it only when Match Volume With PC is enabled while preserving independent user gain.
- Confirmed mute is distinct from zero volume and has automated transition tests.
- Confirmed `session_keepalive.rs` fills F32/I16 buffers with zeros and U16 buffers with midpoint values. It emits digital silence; the roadmap's old 20Hz tone description was stale and has been corrected.
- Marked #2/#3/#4/#5 as source-implemented with physical acceptance pending; #1 remains partial until CPAL fallback double-application and Windows hardware behavior are verified.

## 2026-12-04 — Latency metrics audit

- Reviewed `ConnectionMetrics`, `latency-utils`, and their UI tests.
- Confirmed the main value is explicitly a path estimate from phone buffer residence + RTT/2 + Android output queue, with a rolling 60-sample sparkline; when network data is unavailable it shows a known lower bound.
- Confirmed the expandable breakdown labels estimated network one-way separately from measured RTT and Android output queue, and states that the result is not calibrated ear-to-ear latency.
- Marked #6/#7 implemented in source and UI-tested. PC capture/encode, decoder, final DAC, and Bluetooth timings remain unavailable; physical calibration remains pending.

## 2026-12-04 — Disconnect recovery audit

- Reviewed `AudioService::run_link_recovery`, `start_link_recovery_paced`, frontend `linkLost`/`linkRecovered`, and controller tests.
- Confirmed a 2-second probe interval, 2-second per-probe timeout, 60-second recovery budget, retained target device ID, recovery/give-up events, and automatic reconnect on recovery.
- Tests cover device ID propagation, successful recovery, budget expiry, and cancellation. Marked #20 implemented in source; physical Wi-Fi/USB/ADB loss acceptance remains pending.

## 2026-12-04 — Windows loopback volume semantics research

- Checked Microsoft Learn's WASAPI loopback and audio endpoint documentation. Default loopback taps before endpoint volume/mute; post-volume loopback is a separate opt-in path. The current project does not request post-volume loopback.
- This supports the existing design of multiplying the captured stream by endpoint master gain once, then combining it with the Audio-Go process-session gain. No code change was required. Marked #1 implemented in source; target-driver/real-Windows acceptance remains pending.

## 2026-12-04 — User clarified wireless-only connection requirement

- User clarified that unobtrusive operation includes the connection itself: Wi-Fi/LAN wireless only by default; other wireless paths are eligible only if configured once and then work persistently without daily actions.
- Explicitly rejected USB data cable, daily plug/unplug, manual ADB, repeated pairing/authorization, USB tether/RNDIS, Ethernet tether and all other recurring/wired paths. Remove code and UI rather than retain as fallback.
- Manual IP entry may remain only as a Wi-Fi/LAN discovery alternative.
- This is now a hard cross-cutting product requirement; next work is systematic source/asset/dependency/test cleanup, preserving UDP Wi-Fi streaming.


## 2026-12-05 — Wireless-only integration cleanup and validation

### Recovery / GitHub truth

- Re-read the repository memory entry and current files from `work/audio-go-integration`; the old memory snapshot was stale at application SHA `5d33960c...`.
- Verified `main` = `6f49a5b5686f00f4af9000dff4280dee07767bea`; validated application SHA = `04d00b4504fd732995b87979d82e388c24225494`.
- PR #2 remains open draft targeting `main`; PR #4 remains a separate open draft targeting `main`. Do not merge PR #4 wholesale.
- GitHub remote refs do not establish whether a local checkout has uncommitted changes; local working-tree state was not verifiable in this session.

### Source changes

- Removed mobile connection-mode state from settings, store, persistence, Tauri connect/discovery API and discovery dispatch. Network state now exposes Wi-Fi/LAN availability as a boolean.
- Kept the shared connect wire field fixed to `Wifi` only for compatibility with existing Windows desktop builds.
- Removed the stale network module export and mode parameter from network-link detection.
- Removed the phone UI's ADB-specific icon/label and component tests; localhost peers display their IP.
- Removed orphaned ScreenCaptureKit helper/tests and its counters, pruned PipeWire/ScreenCaptureKit-only dependencies, and updated third-party notices.
- Android hotspot classification covers P2P tether interfaces only when they own the local gateway IPv4 `.1`; a P2P client address is not sufficient.
- Root README and portable package instructions now describe Wi-Fi/LAN positively.
- No microphone source or UX changes were made.

### Validation evidence

- CI Validation `47379316452` on SHA `04d00b4504fd732995b87979d82e388c24225494`: all required jobs passed — frontend, dependency audit, Android Rustfmt/Clippy/JVM tests, Windows Rustfmt/Clippy/Cargo tests/Volume Reader tests.
- Test Builds `47379301269` on the same SHA: Windows x64 and Android arm64 builds passed.
- Artifact IDs: Windows `15863787758`; Android `15863996577`.
- No physical-device acceptance occurred. Do not infer playback success from CI or package creation.

### Next action

- Start task #18: add a reproducible Opus frame-duration benchmark (2.5/5/10/20 ms) measuring encode CPU/time, packet size, packets per second and estimated UDP overhead. Do not change production frame duration without measured evidence.
- Follow with #24 Android route-change detection gap and #25 hardware resampling/clock-drift validation.
- Keep microphone work deferred until every non-microphone task and the coordinated Windows + Android playback acceptance pass are complete.
