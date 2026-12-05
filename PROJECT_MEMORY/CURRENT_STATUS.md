# Current project status

Last reconciled: 2026-12-05
Repository: `Dreamboat-Q/Audio-Go`

## Verified GitHub snapshot

| Item | Current value |
|---|---|
| Main | `6f49a5b5686f00f4af9000dff4280dee07767bea` |
| Integration branch | `work/audio-go-integration`, latest validated application-code SHA `3ff1e250feae25050f1931b184e953c287223a4b` |
| Integration PR | [#2](https://github.com/Dreamboat-Q/Audio-Go/pull/2), open draft, base `main`; validated source head `3ff1e250feae25050f1931b184e953c287223a4b` |
| Adaptive branch | `work/audio-go-adaptive`, SHA `87e3e6eaa8265c080b788fda25ca04dabbd82cb0` |
| Adaptive PR | [#4](https://github.com/Dreamboat-Q/Audio-Go/pull/4), open draft, base `main`; do not merge wholesale |
| Latest CI Validation | Run `47471358204`, SHA `3ff1e250feae25050f1931b184e953c287223a4b`, success |
| Latest Test Builds | Run `47471352440`, same SHA, success |
| Windows test artifact | `Audio-Go-Windows-x64-test`, ID `15912068352`, 5,464,177 bytes |
| Android test artifact | `Audio-Go-Android-arm64-debug-test`, ID `15912056602`, 72,029,990 bytes |
| Opus benchmark artifact | `Audio-Go-Opus-frame-benchmark`, ID `15912485515`, 1,355 bytes |
| Physical-device acceptance | Not performed / no evidence recorded |
| Local working tree | Cannot be verified through the GitHub connector |

## Current cross-cutting gate

**Wireless-only platform/transport cleanup: source changes complete; CI and both test builds passed on the current validated application SHA.** Work performed:
- Removed mobile/frontend/Tauri connection-mode selection and persisted mode state; network state now exposes Wi-Fi/LAN availability as a boolean.
- The legacy connect wire field is serialized as the sole value `Wifi` for compatibility with existing desktop builds; it is not a user-selectable or alternate transport.
- Removed stale network-link mode parameter and obsolete `ConnectionModes` re-export.
- Removed the ADB-specific localhost icon/label from the phone UI; localhost peers display their IP address.
- Removed orphaned ScreenCaptureKit capture code and tests, SCK-only counters, and the unused PipeWire/ScreenCaptureKit dependency chain; updated third-party notices and documentation.
- Added Android P2P-backed hotspot recognition only when the local interface owns a gateway `.1` address; ordinary P2P client addresses are not treated as a hotspot.
- Root README and generated Windows test-package instructions now describe Wi-Fi/LAN positively without obsolete transport references.

The exact validated SHA 3ff1e250feae25050f1931b184e953c287223a4b passed frontend Prettier/ESLint/TypeScript/Bun tests, Android Rustfmt/Clippy/JVM tests, Windows Rustfmt/Clippy/Cargo workspace tests/Windows Volume Reader tests, Rust dependency audit, and both Windows x64 / Android arm64 test builds.

## Numbered work status and next order

- Scope: 26 implementation items; microphone items #8–#17 and reverse-microphone transport #21 remain deferred until the final phase.
- #1–#7: implementation exists in source; physical Windows/Android behavior and latency calibration remain.
- #18: reproducible 2.5/5/10/20 ms Opus encoder benchmark implemented and run in Windows CI. Results are encode-only, not end-to-end. Production remains at 10 ms; 2.5/5 ms low-packetization candidates are retained for a later full-path experiment rather than discarded.
- #19–#23: implementation and automated coverage exist; congested-LAN and physical-device acceptance remain.
- #24: partial. Windows watches default output endpoint changes/removal. Android also listens for output-device additions/removals using AudioDeviceCallback and silently requests a playback-session rebuild (code commit c111242e, validated at 3ff1e250). It does not guarantee detection of a system route switch when the available output-device set is unchanged; Android API 37's AAudio routing callback is the more complete path and is not available in the current API-36 / Oboe 0.6.1 build.
- #25: source implementation and synthetic tests are present. Windows WASAPI decodes/downmixes non-stereo input and resamples non-48 kHz rates to 48 kHz stereo; hardware clock drift, driver-specific capture quality and physical endpoint behaviour remain unverified.
- #26: background playback service implementation exists; screen-off, Doze, vendor battery and process-death behavior remain unverified.

Next: finish the #24 route-change compatibility review, deciding whether to update the Android API/NDK and native Oboe/Rust bridge for API-37 routed-device callbacks or retain the current API-26–36 device-inventory fallback. Then continue the final non-microphone acceptance preparation for #25/#26 and the unified Windows + Android playback session. Keep microphone work deferred.

## Progress estimate

- 26 numbered tasks total; active numbered task is #24 (Android output-route coverage).
- #24 current stage: about 75% complete. Device add/remove fallback, IPC restart path, four tracker tests, CI and both platform builds are complete; same-device-set system rerouting and coordinated hardware acceptance remain. Estimate 2–4 focused hours for the next implementation/review checkpoint, with uncertainty around API/NDK integration.
- Whole non-microphone project: approximately 1–2 focused development days plus one coordinated Windows + Android playback acceptance session (allow roughly 2–4 hours for the session and follow-up fixes). Device/vendor-specific route, Doze and audio endpoint behaviour are the largest uncertainties. Microphone work remains excluded and deferred.

## Compatibility note

The Android Tauri/frontend layers no longer offer or persist a connection mode. `ConnectReq.mode` remains in the shared wire schema as `Wifi` only to preserve compatibility with existing Windows desktop builds; it cannot select another phone-to-PC path.

## Product-surface cleanup — 2026-12-05

- Root README, architecture, contributor guide and development constraints now describe Windows desktop + Android player, Wi-Fi/LAN-only transport, explicit excluded paths/platforms, and microphone as a deferred later phase.
- Website About/features/how-it-works/download/FAQ/footer and metadata have been updated for the same scope. It points to this repository's Test Builds workflow; no public stable release has been published from this repository. Source changes are not yet deployed to an external website.
- GO brand assets replace the old website logos/favicon and Windows MSI/Tauri ICO; Android adaptive icon uses a new GO vector drawable. User-facing app display label is Audio-Go; legacy application ID and install directory remain unchanged to preserve upgrades.
- Retired ADB packaging and its MSI smoke-test dependency were removed. Unused iOS / Windows Store icon assets and the obsolete demo-image component were removed; license/vendor/source and historical logs remain.
- A Vue/Vite build job is now included in CI. Do not mark website checks as passed until the exact current branch head has a successful CI run.
- GitHub branch protections and repository About description remain manual GitHub Settings actions; current repository connector permissions did not allow changing those metadata settings.
