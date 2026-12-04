# Current project status

Last reconciled: 2026-12-05
Repository: `Dreamboat-Q/Audio-Go`

## Verified GitHub snapshot

| Item | Current value |
|---|---|
| Main | `6f49a5b5686f00f4af9000dff4280dee07767bea` |
| Integration branch | `work/audio-go-integration`, validated application-code SHA `04d00b4504fd732995b87979d82e388c24225494` |
| Integration PR | [#2](https://github.com/Dreamboat-Q/Audio-Go/pull/2), open draft, base `main`, 344 commits / 210 changed files at last query |
| Adaptive branch | `work/audio-go-adaptive`, SHA `87e3e6eaa8265c080b788fda25ca04dabbd82cb0` |
| Adaptive PR | [#4](https://github.com/Dreamboat-Q/Audio-Go/pull/4), open draft, base `main`; do not merge wholesale |
| Latest CI Validation | Run `47379316452`, SHA `04d00b4504fd732995b87979d82e388c24225494`, success |
| Latest Test Builds | Run `47379301269`, same SHA, success |
| Windows test artifact | `Audio-Go-Windows-x64-test`, ID `15863787758`, 5,464,196 bytes |
| Android test artifact | `Audio-Go-Android-arm64-debug-test`, ID `15863996577`, 72,034,566 bytes |
| Physical-device acceptance | Not performed / no evidence recorded |
| Local working tree | Cannot be verified through the GitHub connector |

## Current cross-cutting gate

**Wireless-only platform/transport cleanup: source changes complete at the validated application SHA; CI and both test builds passed.** Work performed:
- Removed mobile/frontend/Tauri connection-mode selection and persisted mode state; network state now exposes Wi-Fi/LAN availability as a boolean.
- The legacy connect wire field is serialized as the sole value `Wifi` for compatibility with existing desktop builds; it is not a user-selectable or alternate transport.
- Removed stale network-link mode parameter and obsolete `ConnectionModes` re-export.
- Removed the ADB-specific localhost icon/label from the phone UI; localhost peers display their IP address.
- Removed orphaned ScreenCaptureKit capture code and tests, SCK-only counters, and the unused PipeWire/ScreenCaptureKit dependency chain; updated third-party notices and documentation.
- Added Android P2P-backed hotspot recognition only when the local interface owns a gateway `.1` address; ordinary P2P client addresses are not treated as a hotspot.
- Root README and generated Windows test-package instructions now describe Wi-Fi/LAN positively without obsolete transport references.

The exact validated SHA passed frontend Prettier/ESLint/TypeScript/Bun tests, Android Rustfmt/Clippy/JVM tests, Windows Rustfmt/Clippy/Cargo workspace tests/Windows Volume Reader tests, Rust dependency audit, and both Windows x64 / Android arm64 test builds.

## Numbered work status and next order

- Scope: 26 implementation items; microphone items #8–#17 and reverse-microphone transport #21 remain deferred until the final phase.
- #1–#7: implementation exists in source; physical Windows/Android behavior and latency calibration remain.
- #18: next implementation task. Current Opus path uses a fixed 10 ms frame; no comparative frame-size benchmark has justified changing the production default.
- #19–#23: implementation and automated coverage exist; congested-LAN and physical-device acceptance remain.
- #24: partial. Windows watches default output endpoint changes/removal; Android output-stream `DeviceNotAvailable` enters reconnect recovery, but there is no proactive Kotlin route callback for a transition that leaves the stream open.
- #25: partial. Windows WASAPI capture resamples non-48 kHz/non-stereo input to 48 kHz stereo; synthetic tests cover conversion behavior, while hardware clock drift and real-device quality remain unverified.
- #26: background playback service implementation exists; screen-off, Doze, vendor battery and process-death behavior remain unverified.

Next: implement a reproducible 2.5/5/10/20 ms Opus frame comparison benchmark for #18, measure CPU/encode time/packet size/UDP overhead, and only then decide whether production frame duration should change. Keep microphone work deferred.

## Progress estimate

- 26 numbered tasks total; current work is cross-cutting gate 2/5 (platform/transport cleanup), code/CI/build verified.
- Current gate: approximately 95% complete; remaining work is a final residue review and handoff. Estimate 20–40 minutes.
- Whole non-microphone project: approximately 2–4 focused development days plus the coordinated physical playback acceptance session; device-specific route/background issues remain uncertain. Microphone phase is excluded and deferred.

## Compatibility note

The Android Tauri/frontend layers no longer offer or persist a connection mode. `ConnectReq.mode` remains in the shared wire schema as `Wifi` only to preserve compatibility with existing Windows desktop builds; it cannot select another phone-to-PC path.
