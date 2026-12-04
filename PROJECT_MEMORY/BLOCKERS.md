# Active blockers and next actions

Last reconciled: 2026-12-04

## 1. Adaptive quality (#19) is not safely integrated

Evidence at snapshot:
- Integration head: `ac8cc84d1fbd4d3d6e58ac27ee2beea4b8256919`.
- Adaptive head: `87e3e6eaa8265c080b788fda25ca04dabbd82cb0`.
- PR #4 currently targets `main`, not integration.
- Fetching `gemacast-core/src/stream/streamer/adaptive.rs` and `cpu_sampler.rs` from integration returned 404, while those files exist on adaptive.
- Adaptive changes touch UDP sender, TCP capture encoder, module wiring, and other paths; integration has later code and must not be overwritten.

Next:
1. Re-query refs and compare commit ancestry.
2. Inspect adaptive commits and changed files relevant to #19.
3. Compare integration versions of every touched file.
4. Port the smallest coherent adaptive implementation to a fresh branch based on current integration head.
5. Preserve integration-only changes and Windows/Android-only delivery scope.
6. Run targeted Rust tests, Clippy, full PR checks, and Windows/Android test builds.
7. Update PR strategy only after evidence. Do not merge PR #4 wholesale.

## 2. Platform cleanup remains
Inspect CI workflows, Tauri config, Rust cfgs, artwork, scripts, and dependencies. Remove macOS/Linux delivery targets and platform-only code only when not needed by Windows/Android. Avoid broad destructive edits; run relevant checks.

## 3. Non-microphone acceptance remains
Windows volume/mute/keepalive physical behavior is unverified. Latency metrics are partial estimates. Network recovery, packet loss, interface switching, route switching and background playback need remaining code review and automated/device acceptance.

## 4. Physical-device gate
PR #2 CI and test builds passed at recorded SHAs, but neither Windows nor Android has physical-device acceptance evidence. Do not ask for piecemeal testing. Schedule one coordinated playback acceptance pass after all non-microphone work and automated checks are complete.

## Blocker policy
For one blocker, try at most three distinct approaches. Record each approach and result. Then park it and proceed to an independent task.
