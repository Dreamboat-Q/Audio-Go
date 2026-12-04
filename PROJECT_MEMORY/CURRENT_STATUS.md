# Current project status

Last reconciled: 2026-12-04
Repository: `Dreamboat-Q/Audio-Go`

## GitHub snapshot

| Item | Verified value |
|---|---|
| Main | `6f49a5b5686f00f4af9000dff4280dee07767bea` |
| Latest application-code commit | `5d33960c1b406a07575162ed670ea48ed7c6b220` |
| Project-memory bootstrap commit | `227d64e51f48b6f1ca7b8e5d3567bdf5b3c61114` |
| Integration PR | [#2](https://github.com/Dreamboat-Q/Audio-Go/pull/2), open draft, base `main`, head `work/audio-go-integration` |
| Adaptive branch | `87e3e6eaa8265c080b788fda25ca04dabbd82cb0` |
| Adaptive PR | [#4](https://github.com/Dreamboat-Q/Audio-Go/pull/4), open draft, currently targets `main` |
| PR #2 CI | Run `47302864384`: all listed jobs passed |
| PR #2 test builds | Latest run `47309769080` passed for Windows x64 and Android arm64 on code SHA `4e467733...` |
| Physical device acceptance | Not performed / not evidenced |

PR #2 reported 243 commits and 130 changed files at this snapshot. PR #4 reported 220 commits and 57 changed files. Re-query before relying on these historical counts.

## Active work

**Current priority: validate adaptive-quality work (#19), then continue remaining non-microphone work.**

PR #4 currently targets `main`, not integration. Do not merge PR #4 wholesale into PR #2. The adaptive branch contains distinct implementations in `adaptive.rs`, `cpu_sampler.rs`, `udp_audio_sender.rs`, `capture_instance.rs`, and related modules. Compare current file contents and commit ancestry before porting. Preserve integration's later volume, latency, reconnect, and playback changes.

At this snapshot, fetching `adaptive.rs` and `cpu_sampler.rs` from `work/audio-go-integration` returned 404, while those files existed on `work/audio-go-adaptive`. Recheck before editing.

## Implementation vs verification

- Windows volume/mute and digital-silence keepalive: implementation exists on integration; physical behavior and CPAL fallback gain scaling remain unverified.
- Latency display: UI and Android granted-output-buffer measurement exist; main value is a partial path estimate, not calibrated ear-to-ear latency.
- Adaptive jitter/quality control (#19): implementation is present and validated. Existing `JitterBufferManager` measures packet inter-arrival jitter, relative-arrival-delay histogram, burst clusters, and max delivery gaps; `TargetController` adapts buffer depth with hysteresis/ramping/probing. The new watchdog additionally adapts Opus bitrate/complexity from Windows process CPU, queue depth, and dropped/expired frames across UDP and TCP. CI and Windows/Android builds passed; congested-LAN and physical-device acceptance remain outstanding.
- Platform scope cleanup: removed unused macOS/Linux Wi-Fi channel probes at `a524aea...`; formatting corrected at `4e467733...`; Windows/Android CI and builds passed.
- Network recovery: Android active-network handle is now part of the network identity at `dadb12b...`; regression test for same-IP network changes added at `5d33960...`; Windows/Android CI jobs and builds passed.
- Android foreground playback / recents-swipe behavior: implementation exists; screen-off, Doze, process recreation and vendor battery tests remain.
- Packet-loss accounting, route recovery, reconnect and interface changes: code exists in part; inspect current code and tracker for remaining gaps.
- Microphone subsystem: code exists in part, explicitly deferred to final phase.

## Local working tree visibility

GitHub queries establish remote refs and files, not a developer's local filesystem state. Inspect local git status if a local checkout/tool is available. Otherwise state that local uncommitted changes cannot be verified; do not infer a clean local tree from a remote branch.
