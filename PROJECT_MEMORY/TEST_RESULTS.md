# Test and build evidence

## Current source checkpoint — `0f4e03217d658c69b684f1d8181ac06a8bdd03d2` (2026-12-05)

- CI Validation `47504064781`: **in progress** at reconciliation, exact SHA `0f4e03217d658c69b684f1d8181ac06a8bdd03d2`.
- Test Builds `47504061473`: **in progress** at reconciliation, exact SHA `0f4e03217d658c69b684f1d8181ac06a8bdd03d2`.
- Prior CI `47503627155` on `a6e2c2c` failed at `cargo fmt --check` on both Windows and Android; no Clippy or backend tests ran in those jobs. The only diff was the line wrapping in the new unknown-GUID test. Commit `0f4e032` applied the formatter's exact single-line form; current runs above validate the fix.
- The two new changes awaiting validation:
  - `gemacast-core/src/audio/resampler.rs`: full bounded input-staging preallocation plus `should_not_grow_staging_or_output_buffers_on_a_full_ring_packet`.
  - `gemacast-core/src/adapters/capture/wasapi_common.rs`: reject unsupported legacy/extensible formats and truncated extension; accept PCM/IEEE-float only with parser tests.
- No current-SHA artifact or physical-device result is claimed yet.

## Last fully green integration checkpoint (application code unchanged)

- CI `47503014732`: SUCCESS on `f8bf5c3ee58696fa5559edf45ed563c25fee91ba`.
- Test Builds `47503009705`: SUCCESS on the same docs-only checkpoint.
- That checkpoint had no app-source change from `0d5a335a52c333e56fb496d6a557771fa2bf587c`; front-end, Windows, Android/JVM, Rust audit, website, Windows x64 build and Android arm64 build all passed.
- Earlier artifacts on code SHA `0d5a335`: Windows `Audio-Go-Windows-x64-test` ID `15922864063`; Android `Audio-Go-Android-arm64-debug-test` ID `15922504716`; Opus benchmark ID `15922988960`. These are not artifacts for current SHA `a6e2c2c10fdc25f102a33b74e0d47a4a8ce9aaa6`.

## Physical-device acceptance

**No physical Windows/Android playback acceptance is recorded.** Remaining checks include Windows Volume Mixer and output endpoint changes; Android independent gain, speaker/wired/Bluetooth route and screen-off/Doze/OEM behaviour; network loss/reconnect/AP/hotspot; congested Wi-Fi and perceived latency. Keep measured device results separate from CI and estimates.

## Evidence rule

Every validation result is tied to the exact SHA. Package creation is not APK/MSI installation, playback or field acceptance. Record device model/OS/build, test steps, observations, result and code SHA for physical checks.
