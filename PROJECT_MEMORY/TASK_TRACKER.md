# Audio-Go task tracker

Last reconciled: 2026-12-04
Scope: 26 implementation items across four feature groups. Competitor audit and unified acceptance are cross-cutting gates, not additional numbered items.

Status key: **Baseline** = inherited capability, acceptance still required; **Partial** = some code exists but gaps/acceptance remain; **Deferred** = intentionally postponed; **Not verified** = no physical-device evidence.

## Group A — Windows volume and mute (5)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 1 | Windows system + Audio-Go app volume controls phone stream | Partial | Retry/resync, startup gain, real scaling, CPAL fallback double-application |
| 2 | Independent Android playback volume | Baseline | Verify ratio remains independent through PC gain/mute changes |
| 3 | Independent Audio Gain control | Baseline | Verify independence from PC master and Android system volume |
| 4 | PC mute synchronization | Partial | Automated transitions, mute vs zero-volume distinction, real Windows behavior |
| 5 | Silent render-session keepalive | Partial | Verify Volume Mixer session persistence, inaudibility, device changes, background playback |

## Group B — Latency diagnostics (2)

| # | Work item | Snapshot status | Remaining acceptance |
|---|---|---|---|
| 6 | Main latency number and graph | Partial | Correct estimate labelling; validate stability and usefulness |
| 7 | Expandable latency breakdown | Partial | Verify metrics and measured-vs-estimated labelling; capture/encode stages unavailable |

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
| 18 | Low-latency transport/frame tuning | Baseline | Benchmark frame sizes/codecs; preserve latency and stability |
| 19 | Jitter monitoring/adaptive degradation | Implemented in source; Windows/Android CI and builds passed | Run congested-LAN and physical-device acceptance for jitter-buffer and Opus adaptation; verify no latency/quality regressions |
| 20 | Disconnect recovery/automatic reconnect | Baseline | Verify transient Wi-Fi/USB/ADB loss recovery |
| 21 | Reverse microphone transport | Deferred with microphone phase | Authentication/security, reconnect and device validation |
| 22 | Wi-Fi/network-interface switch recovery | Implementation and regression tests passed; physical-device acceptance pending | Validate AP/hotspot/cellular transitions and discovery rebind on Android hardware |
| 23 | Packet-loss detection/recovery | Implemented in source; Windows/Android CI and builds passed | Validate real loss/reordering/PLC under congested Wi-Fi; verify audio recovery and bounded latency on devices |
| 24 | Audio device/Bluetooth route changes | Partial — Windows default-output monitor and Android device-unavailable recovery path exist | Validate Windows endpoint swaps and Android wired/Bluetooth route changes on physical devices; verify recovery without manual restart |
| 25 | Sample-rate/channel conversion | Baseline | Resampling quality, clock drift, no unnecessary resampling |
| 26 | Android lock-screen/background playback | Foreground-service/lock lifecycle implemented; physical acceptance pending | Verify screen-off, recents swipe, Doze, vendor battery behavior; process-death auto-restart is not guaranteed (`START_NOT_STICKY`) |

## Cross-cutting gates (not counted in 26)
1. Competitor audit: LAN Audio (MIT), Audio Share (Apache-2.0), AudioRelay (proprietary; behavior reference only), Audio Plus/AS2P (user comparison; no verified reusable source/license). Preserve notices/attribution.
2. Platform scope cleanup: Windows + Android only; remove macOS/Linux delivery matrix and platform-only assets/config only after dependency checks.
3. Automated checks and Windows/Android test builds on final non-microphone integration SHA.
4. One coordinated physical-device playback acceptance pass after all non-microphone work and automated checks.
5. Microphone phase begins only after playback acceptance is complete.

Task status is a snapshot, not proof. Update rows only after inspecting current source and relevant test evidence.
