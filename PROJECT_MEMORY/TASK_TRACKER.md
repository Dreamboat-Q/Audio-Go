# Audio-Go task tracker

Last reconciled: 2026-12-05
Scope: 26 implementation items across four feature groups. Competitor audit, wireless-only transport cleanup, and unified acceptance are cross-cutting gates, not additional numbered items.

Status key: **Baseline** = inherited capability, acceptance still required; **Partial** = some code exists but gaps/acceptance remain; **Deferred** = intentionally postponed; **Not verified** = no physical-device evidence.

## Group A — Windows volume and mute (5)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 1 | Windows system + Audio-Go app volume controls phone stream | Implemented in source; Windows/Android CI and builds passed; field acceptance pending | Verify startup/ongoing gain, mute, reconnect resync, and driver-specific loopback behavior on real Windows hardware |
| 2 | Independent Android playback volume | Implemented in source; field acceptance pending | Verify the independent user gain remains unchanged through PC gain/mute changes on an Android device |
| 3 | Independent Audio Gain control | Implemented in source; field acceptance pending | Verify gain remains independent from PC master volume and Android system volume on devices |
| 4 | PC mute synchronization | Implemented in source; automated tests passed | Verify real Windows mute/unmute transitions on hardware; mute and zero volume remain distinct |
| 5 | Silent render-session keepalive | Implemented in source as digital silence; automated sample-format tests passed | Verify Volume Mixer session persistence, inaudibility, device changes, and background playback on Windows hardware |

## Group B — Latency diagnostics (2)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 6 | Main latency number and graph | Implemented in source; UI tests passed; field calibration pending | Validate estimate against physical loopback/recording and characterize excluded PC/DAC/Bluetooth components |
| 7 | Expandable latency breakdown | Implemented in source; UI tests passed | Add PC capture/encode and final DAC/Bluetooth measurements only if reliable instrumentation is available; preserve estimated vs measured labels |

The current latency figure is a partial path estimate based on phone buffer residence, RTT/2, and granted Android output queue. RTT/2 assumes approximate path symmetry. It is not calibrated acoustic ear-to-ear latency; PC capture/encode and final DAC/Bluetooth delay are not measured.

## Group C — Microphone system (10; final phase only)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 8 | Phone microphone start/stop | Deferred | Device lifecycle and stop/restart race tests |
| 9 | Input route/focus management | Deferred | Focus arbitration and route recovery |
| 10 | Microphone gain | Deferred | Gain calibration/headroom |
| 11 | Limiter | Deferred | Attack/release, distortion and speech tests |
| 12 | Noise suppression | Deferred | Device coverage, CPU and latency |
| 13 | AGC | Deferred | Interaction with manual gain/limiter |
| 14 | AEC | Deferred | Route/reference effectiveness |
| 15 | Input source selection | Deferred | Per-device source support/routing |
| 16 | Input meter/clipping diagnostics | Deferred | Peak hold and real-device validation |
| 17 | Windows virtual microphone output | Deferred | VB-Audio Virtual Cable compatibility and device validation |

Microphone code exists in places, but is not accepted and must not be used as a fallback while non-microphone work remains.

## Group D — Transport and playback reliability (9)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 18 | Low-latency transport/frame tuning | Reproducible 2.5/5/10/20 ms Opus encode benchmark implemented and CI-run; no production frame-size change | Preserve the 10 ms production contract for now. Keep 2.5/5 ms as unadopted lower-packetization candidates; any production change needs full capture/pacing/jitter/decode compatibility work and the unified physical playback test |
| 19 | Jitter monitoring/adaptive degradation | Implemented in source; Windows/Android CI and builds passed | Run congested-LAN and physical-device acceptance for jitter-buffer and Opus adaptation; verify no latency/quality regressions |
| 20 | Disconnect recovery/automatic reconnect | Implemented in source; automated tests passed | Validate transient Wi-Fi/LAN loss, 2-second probes, 60-second recovery budget, and automatic wireless reconnection on physical devices |
| 21 | Reverse microphone transport | Deferred with microphone phase | Authentication/security, reconnect and device validation |
| 22 | Wi-Fi/network-interface switch recovery | Implementation and regression tests passed; physical-device acceptance pending | Validate AP/hotspot/cellular transitions and discovery rebind on Android hardware |
| 23 | Packet-loss detection/recovery | Implemented in source; Windows/Android CI and builds passed | Validate real loss/reordering/PLC under congested Wi-Fi; verify audio recovery and bounded latency on devices |
| 24 | Audio device/Bluetooth route changes | Partial — Windows default-output monitor; Android inventory callback, local Oboe DeviceNotAvailable recovery, duplicate-restart coordinator, and WebSocket restoration | Android route changes request a local playback-session rebuild instead of network link-loss. Session restart now re-establishes the PC control WebSocket. `69d3dc1` Windows/Android builds passed; `80eb760` backend/test validation is pending. The current Kotlin callback still cannot guarantee detection of same-device-set active-route switches; event dispatch depends on the Tauri frontend listener, so background/Activity-removed handling is not accepted. Review API-37 AAudio callback/newer Oboe integration and verify physical routes |
| 25 | Sample-rate/channel conversion | Partial — Windows WASAPI non-48 kHz/non-stereo capture is resampled; synthetic conversion tests exist | Verify hardware clock drift, channel mapping and real capture quality on target Windows devices; preserve no-op behavior for native 48 kHz stereo |
| 26 | Android lock-screen/background playback | Foreground-service/lock lifecycle implemented; physical acceptance pending | Verify screen-off, recents swipe, Doze, vendor battery behavior; process-death auto-restart is not guaranteed (`START_NOT_STICKY`) |

## Cross-cutting gates (not counted in 26)
1. Competitor audit: LAN Audio (MIT), Audio Share (Apache-2.0), AudioRelay (proprietary; behavior reference only), Audio Plus/AS2P (user comparison; no verified reusable source/license). Preserve notices/attribution.
2. Platform/transport scope cleanup: Windows + Android only; phone-to-PC transport is Wi-Fi/LAN wireless only. Source/UI/Tauri mode cleanup, orphaned unsupported capture dependencies and ADB-specific UI removal are implemented and passed CI/build at SHA 3ff1e250. The legacy wire field is fixed to Wifi for compatibility, not a selectable transport.
3. Latest fully green CI is SHA `d96f6a3428164d8ee29b732fe9b780fbb453a23e`. Test Builds passed on `69d3dc145892a5763cae32d72b6253ea9f82a5e2`; current code head `80eb76020e33f9a947eaeb5bf0b43506ddd2f053` awaits CI/build results.
4. One coordinated physical-device playback acceptance pass after all non-microphone work and automated checks.
5. Microphone phase begins only after playback acceptance is complete.

Task status is a snapshot, not proof. Update rows only after inspecting current source and relevant test evidence.
