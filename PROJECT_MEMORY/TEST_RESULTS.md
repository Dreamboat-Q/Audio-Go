# Test and build evidence

## Current source checkpoint — `62b2b5fbef0bb1fbab62eda610773eca8eb85b19` (2026-12-05)

- CI Validation `47504422456`: **pending** at reconciliation, exact SHA `62b2b5fbef0bb1fbab62eda610773eca8eb85b19`.
- Test Builds `47504419299`: **in progress** at reconciliation, exact SHA `62b2b5fbef0bb1fbab62eda610773eca8eb85b19`.
- Current source changes awaiting validation:
  - `gemacast-core/src/audio/resampler.rs`: bounded input staging preallocation; regression `should_not_grow_staging_or_output_buffers_on_a_full_ring_packet`.
  - `gemacast-core/src/adapters/capture/wasapi_common.rs`: explicit PCM/IEEE-float validation, unknown/truncated format rejection; parser regressions.
  - `gemacast-core/src/adapters/capture/wasapi_loopback.rs`: reset filter state for `DATA_DISCONTINUITY`; regression `resets_resampler_only_when_wasapi_reports_data_discontinuity`.
- Prior run on `0f4e032`: Rustfmt passed on both backends, Android backend checks passed, Windows backend reached Windows Volume Reader Tests; Windows + Android package builds succeeded. It predates the discontinuity wiring, so it is not full validation of current SHA.
- Earlier `a6e2c2c` CI failure was Rustfmt-only; Clippy/backend tests were skipped. The formatting fix is included in `0f4e032` and Android Rustfmt on that SHA passed.
- No current-SHA artifact or physical-device result is claimed yet.

## Prior successful checkpoints

- CI `47503450325` and Test Builds `47503446097` succeeded on `be048bef68a5dd50ca1165fa127330a772f242e7` (resampler staging fix, before WASAPI parser/discontinuity changes).
- CI `47503014732` / Test Builds `47503009705` succeeded on docs-only SHA `f8bf5c3`; its application source matched earlier green SHA `0d5a335`.
- Artifacts on code SHA `0d5a335`: Windows `Audio-Go-Windows-x64-test` ID `15922864063`; Android `Audio-Go-Android-arm64-debug-test` ID `15922504716`; Opus benchmark ID `15922988960`. None are artifacts for current SHA `62b2b5f`.

## Physical-device acceptance

**No physical Windows/Android playback acceptance is recorded.** Remaining checks include Windows Volume Mixer and output endpoint changes; Android independent gain, speaker/wired/Bluetooth route and screen-off/Doze/OEM behaviour; network loss/reconnect/AP/hotspot; congested Wi-Fi and perceived latency. Keep measured device results separate from CI and estimates.

## Evidence rule

Every validation result is tied to the exact SHA. Package creation is not APK/MSI installation, playback or field acceptance. Record device model/OS/build, test steps, observations, result and code SHA for physical checks.