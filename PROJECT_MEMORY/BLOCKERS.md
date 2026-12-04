# Active blockers and next actions

Last reconciled: 2026-12-04

## 1. Adaptive jitter/quality control (#19): implementation validated; field acceptance remains open

- Existing `JitterBufferManager` ingests packet arrivals into `JitterStats`, which tracks jitter/variance, relative-arrival-delay distribution, burst clustering, and sliding-window delivery gaps.
- Existing `TargetController` derives and adapts jitter-buffer depth with hysteresis, ramping, and downward probing.
- Added `adaptive.rs` and `cpu_sampler.rs`; the new watchdog adapts Opus bitrate/complexity from Windows process CPU, capture queue depth, and expired/lagged frames across UDP and TCP/ADB.
- No microphone-only commits or unrelated platform/style changes were ported.
- PR #4 remains a separate draft targeting `main`; do not merge it wholesale.
- CI run `47311470794` passed all jobs; Test Builds run `47311461366` passed Windows x64 and Android arm64.
- Physical-device and congested-LAN acceptance remain unperformed.

Next: include jitter-buffer and encoder adaptation in the unified Windows + Android physical-device acceptance after remaining non-microphone work.

## 2. Wi-Fi/interface switch recovery (#22): implementation and regression tests passed; device acceptance remains open

- Android `getTransportType()` includes `Network.getNetworkHandle()` as a fourth transport field.
- `DiscoveryService::get_network_identifier` includes that handle, so an active-network switch is detected even if interface name, MAC, and DHCP IP are unchanged.
- Rust regression test verifies different handles produce different identifiers; frontend regression test verifies changed network identity triggers discovery stop/start while local IP remains unchanged.
- Implementation commit: `dadb12b8638ba58db348240e0c8c6eaa62a9b918`; regression test + formatting commit: `5d33960c1b406a07575162ed670ea48ed7c6b220`.
- CI run `47311470794` and Test Builds run `47311461366` passed.
- Still unverified on physical Android hardware, including hotspot and Wi-Fi↔cellular transitions.

## 3. Platform scope cleanup

- Release configuration is Windows x64 only; CI/build targets are Windows and Android.
- Removed unused macOS/Linux Wi-Fi channel probes, command invocations, and parser tests from `gemacast-core/src/network/link.rs`.
- Root README has no macOS/Linux product-support instructions.
- Continue removing only app-authored unsupported-platform code if further concrete instances are found; preserve cross-platform dependencies and shared code required by Android/Windows.

## 4. Packet-loss recovery (#23): implementation validated; field acceptance remains open

- `ReceiveDiagnostics` tracks sequence gaps, duplicates, reordered/too-late packets, receive timeouts, and local queue drops.
- `JitterBuffer` reorders up to its fixed 512-slot capacity; `JitterBufferManager` applies 30ms clean-link / 60ms 2.4GHz reorder tolerance, stale rejection, stream reset, and packet-loss concealment.
- `FrameDecoder` warms or resets Opus PLC state based on gap size and packet format; tests cover missing, late, reordered, stale, duplicate, and concealment paths.
- Windows/Android CI and builds passed. Congested-LAN and physical-device acceptance remain outstanding.

## 5. Disconnect recovery (#20): implementation validated; field acceptance remains open

- `AudioService` retries the last streamer every 2 seconds with a 2-second probe timeout for a 60-second budget.
- Frontend retains the last target, enters link recovery after loss, and reconnects when the streamer responds.
- Tests cover device ID propagation, successful recovery, budget expiry, and cancellation.
- Windows/Android CI passed; transient Wi-Fi/USB/ADB loss on physical devices remains unverified.

## 6. Audio route and background playback (#24/#26): implementation exists; field acceptance remains open

- Windows CPAL loopback polls the default output endpoint and turns endpoint changes/removal into the capture recovery path.
- Android playback maps CPAL `DeviceNotAvailable` into link-loss recovery; no separate proactive Bluetooth route callback is wired.
- Android `GemaCastService` owns playback independently of the Activity task, holds wake/Wi-Fi locks, and retains the media session; `onTaskRemoved` deliberately does not stop playback. `START_NOT_STICKY` means process-death auto-restart is not guaranteed.
- Physical route, screen-off, Doze, and vendor battery acceptance remain outstanding.

## 7. Remaining non-microphone acceptance

Windows volume/mute/keepalive physical behavior is unverified. Latency metrics are partial estimates. Route switching and background playback still need the unified device acceptance pass.

## 8. Physical-device gate

PR #2 CI and Windows/Android test builds passed at recorded SHAs, but neither Windows nor Android has physical-device acceptance evidence. Do not ask for piecemeal testing. Schedule one coordinated playback acceptance pass after all non-microphone implementation and automated checks are complete.

## Blocker policy

For one blocker, try at most three distinct approaches. Record each approach and result. Then park it and proceed to an independent task.


## 8. Wireless-only transport cleanup (new hard scope gate)

User clarified on 2026-12-04 that daily operation must be entirely wireless and unobtrusive. Wi-Fi/LAN (including Wi-Fi hotspot) is the supported connection. Remove USB cable, ADB-over-USB, USB tether/RNDIS and wired Ethernet/tether modes end-to-end; no fallback/debug retention. Additional wireless methods require proof of one-time setup and unattended persistence/reconnect plus explicit user approval. Manual IP is permitted only as an optional Wi-Fi/LAN peer discovery method.

Next: remove the USB/ADB/TCP transport stack and USB tether classification/UI/config/assets/tests without disturbing UDP Wi-Fi streaming, discovery, reconnect, volume, jitter and background playback. Re-run Windows + Android CI/builds.
