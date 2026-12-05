# Test and build evidence

## Current source checkpoint — `26c83239108c5ef8e407b29551ab7d8d32453b35` (2026-12-05)

- CI Validation `47505051800`: **in progress** at reconciliation, exact SHA `26c83239108c5ef8e407b29551ab7d8d32453b35`.
- Test Builds `47505045658`: **in progress** at reconciliation, exact same SHA.
- Current changes awaiting validation:
  - `gemacast-core/src/audio/resampler.rs`: preallocate bounded input staging; test `should_not_grow_staging_or_output_buffers_on_a_full_ring_packet`.
  - `gemacast-core/src/adapters/capture/wasapi_common.rs`: explicitly accept PCM/IEEE-float formats and reject unknown/truncated formats; parser tests.
  - `gemacast-core/src/adapters/capture/wasapi_loopback.rs`: reset filter state on `DATA_DISCONTINUITY`; test `resets_resampler_only_when_wasapi_reports_data_discontinuity`.
  - `gemacast-mobile/src-tauri/src/services/discovery/commands.rs` and `listener.rs`: own mDNS in the DiscoveryListener JoinSet and start only after UDP bind; compile validation pending.
- Rustfmt correction history: `62b2b5f` failed on multiple formatting diffs in the new discontinuity test; `4b99fa4` applied the main changes but still left one extra blank line immediately before `mod discontinuity_tests`. An initial follow-up removed the first matching test-module blank line elsewhere, not the target. `26c8323` removed the blank line by locating the unique module marker; latest CI must confirm this.
- Prior fully green CI + builds `47504064781` / `47504061473` on `0f4e032`: Windows and Android backend checks, Windows Volume Reader tests, frontend, website, dependency audit and both package builds all succeeded. This predates the #25 discontinuity change and #22 mDNS lifecycle fix.
- Test Builds on `62b2b5f` (`47504419299`) succeeded for Windows and Android packages, but the backend CI at that SHA stopped at formatting, so backend tests were not all run.
- No physical-device acceptance is implied by CI or artifacts.

## Physical-device acceptance

**No physical Windows/Android playback acceptance is recorded.** Remaining checks include Windows Volume Mixer and output endpoint changes; Android independent gain, speaker/wired/Bluetooth route and screen-off/Doze/OEM behaviour; network loss/reconnect/AP/hotspot and discovery rebind; congested Wi-Fi and perceived latency.

## Evidence rule

Every result is tied to the exact SHA. CI proves checks that actually ran; package creation is not device installation/playback. Record device model/OS/build, test steps, observations, result and code SHA for physical acceptance.