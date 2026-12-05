# Audio-Go task tracker

Last reconciled: 2026-12-05 · Scope: 26 numbered tasks. Competitor audit, wireless-only cleanup and unified acceptance are cross-cutting gates.

Status means source state only unless physical acceptance is explicitly recorded.

## Group A — Windows volume and mute

| # | Work item | Current status | Remaining acceptance |
|---|---|---|---|
| 1 | Windows system + Audio-Go app volume control phone stream | Implemented; CI/build passed | Startup/ongoing gain, mute, reconnect resync and driver behaviour on Windows hardware |
| 2 | Independent Android playback volume | Implemented | Verify independence from PC gain/mute on Android |
| 3 | Independent Audio Gain | Implemented | Verify independence from PC master and Android system volume |
| 4 | PC mute synchronization | Implemented; automated tests passed | Verify real mute/unmute; mute and zero volume remain distinct |
| 5 | Silent render-session keepalive | Digital-silence implementation and sample-format tests passed | Volume Mixer persistence, inaudibility, output changes and background behaviour on Windows |

## Group B — Latency diagnostics

| # | Work item | Current status | Remaining acceptance |
|---|---|---|---|
| 6 | Main latency number and graph | Implemented; UI tests passed | Calibrate against physical loopback/recording |
| 7 | Expandable latency breakdown | Implemented; UI tests passed | Add capture/encode or DAC/Bluetooth measurements only if instrumentation is reliable |

Latency shown is a partial estimate (phone buffer residence + RTT/2 + granted Android output queue), not calibrated acoustic ear-to-ear latency. PC capture/encode and final DAC/Bluetooth delay are not measured.

## Group C — Microphone (final phase only)

| # | Work item | Status | Remaining work |
|---|---|---|---|
| 8 | Phone microphone start/stop | Deferred | Lifecycle and race tests |
| 9 | Input route/focus | Deferred | Focus arbitration and route recovery |
| 10 | Microphone gain | Deferred | Calibration/headroom |
| 11 | Limiter | Deferred | Attack/release and speech distortion tests |
| 12 | Noise suppression | Deferred | Device/CPU/latency coverage |
| 13 | AGC | Deferred | Interaction with gain/limiter |
| 14 | AEC | Deferred | Reference and route effectiveness |
| 15 | Input source selection | Deferred | Device support/routing |
| 16 | Input meters/clipping | Deferred | Peak hold and device validation |
| 17 | Windows virtual microphone | Deferred | VB-Audio compatibility/device validation |

Microphone code exists in places but is not accepted. Do not start or use it as a fallback while playback work remains.

## Group D — Transport and playback reliability

| # | Work item | Current status | Remaining acceptance |
|---|---|---|---|
| 18 | Low-latency transport/frame tuning | Reproducible 2.5/5/10/20 ms Opus benchmark exists; production remains 10 ms | Full-path capture/pacer/jitter/decode proof before any frame-contract change |
| 19 | Jitter monitoring/adaptive degradation | Source + automated coverage | Congested-LAN and physical jitter/quality validation |
| 20 | Disconnect recovery/reconnect | Source + automated coverage | Physical transient Wi-Fi loss, 2 s probes and 60 s recovery budget |
| 21 | Reverse microphone transport | Deferred with microphone phase | Authentication/reconnect/device validation |
| 22 | Wi-Fi/network-interface switching | Implementation + regression tests | Physical AP/hotspot/cellular and discovery rebind checks |
| 23 | Packet-loss detection/recovery | Source + automated coverage | Physical loss/reordering/PLC and bounded-latency checks |
| 24 | Audio output/Bluetooth route changes | Backend-owned restart path implemented; API 26–36 same-device-set gap remains | API-37 callback feasibility; physical Windows endpoint and Android speaker/wired/BT checks. WebView dependency, duplicate restart, pause, stale-stop and lost-WebSocket issues are resolved; see BLOCKERS.md |
| 25 | Sample-rate/channel conversion | WASAPI channel-mask-aware downmix + non-48 kHz resampling and synthetic tests implemented | Review edge cases; physical driver mapping, drift and quality |
| 26 | Android locked-screen/background playback | Foreground-service/lock implementation exists | Physical screen-off/Doze/vendor battery validation; `START_NOT_STICKY` does not guarantee process-death auto-restart |

## Cross-cutting gates

1. Competitor audit: LAN Audio (MIT), Audio Share (Apache-2.0), AudioRelay proprietary (behaviour reference only), Audio Plus/AS2P license/source not verified. Preserve notices.
2. Product scope: Windows + Android only; Wi-Fi/LAN wireless only. Legacy `ConnectReq.mode` is fixed to `Wifi` for wire compatibility, not a selectable mode.
3. Current exact-SHA validation: CI `47496796083` and Test Builds `47496793058` both succeeded on `0d5a335a52c333e56fb496d6a557771fa2bf587c`.
4. One coordinated physical Windows + Android playback acceptance after all non-microphone implementation and automated checks.
5. Microphone phase begins only after playback acceptance.

When a reported defect is fixed, record the fix and matching regression test and explicitly close it. Do not let old session notes keep a resolved bug in the active queue.
