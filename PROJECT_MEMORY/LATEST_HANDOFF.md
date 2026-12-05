# Latest Audio-Go handoff

Updated: 2026-12-05  
Repo: `Dreamboat-Q/AudioGo`  
Active branch: `work/audio-go-integration` · PR #2  
Latest application SHA: `18aa2aeb0a3a4c50d5c242b8f071f917d77da579`

## Resume here

First refresh the live PR head and exact-SHA GitHub Actions jobs/artifacts. Do not assume the SHA or in-progress job status below is still current. Inspect the latest source and completed CI steps before coding.

### Current validation snapshot

- CI run `47506979217` on the exact SHA above:
  - Windows: Rustfmt `success`, Clippy `success`, Cargo Test `success`, Volume Reader Tests `completed`.
  - Android: `success`.
  - Frontend, website and Rust dependency audit had passed at last check.
- Test Builds run `47506976107`: `success` on the same SHA.
- The successful build created Windows x64, Android arm64 and Opus benchmark artifacts. Read `TEST_RESULTS.md` for artifact IDs and exact sizes.
- **No physical Windows/Android playback acceptance is recorded.** Package builds do not prove installation, audio output, background survival, route switching or acoustic latency.
- Local working-tree cleanliness is unknown through GitHub.

## Latest changes needing current-SHA validation

### #1–#5 Windows volume / mute / keepalive
- U16 keepalive now writes exact silence midpoint 32768, not 32767. Test: `u16_keepalive_writes_exact_digital_silence`.
- Keepalive tracks CPAL `DeviceId`, not friendly name. Tests cover changed/same/unavailable identity.
- Endpoint and app-session `GetMute()` errors fail closed as muted.
- Session enumeration distinguishes confirmed no Audio-Go session (`Ok(None)`, endpoint-only startup fallback) from unreadable COM/session state (`Err(())`, fail closed). Tests cover both.
- Hardware still required: Volume Mixer session persistence, app/master gain, mute/unmute, same-name endpoint changes and real inaudibility.

### #7 latency display
- Main readout may show a known buffer lower bound without UDP RTT.
- History chart now records only `measuredPathLatencyMs` samples with valid UDP RTT; it no longer plots a buffer-only lower bound as measured latency.
- Frontend unit/type checks passed on this SHA. Physical loopback/acoustic calibration remains; the display is not ear-to-ear calibrated latency.

## Previously resolved — do not reopen without new evidence

- **#22 mDNS lifecycle:** mDNS belongs to the discovery `JoinSet`, starts only after UDP bind and is cancelled with discovery stop/restart. Fix commit `f1e5acf`; validated by CI on `26c8323`. Physical AP/hotspot/cellular rebind remains.
- **#24 route restart:** WebView dependency, duplicate restart, pause, stale post-stop event and lost WebSocket bugs all have fixes and regression tests. Before API 37 AAudio route changes disconnect the stream; API 37+ same-config/no-disconnect callback is parked because Rust oboe 0.6.1 lacks a setter and a native binding fork is high risk. Physical Windows endpoint + Android speaker/wired/BT tests remain.
- **#25 WASAPI/resampler:** bounded input staging allocation fixed; only PCM/IEEE-float formats accepted; DATA_DISCONTINUITY resets resampler while SILENT alone does not. CI/build validated on `26c8323`; physical driver mapping, drift and audio quality remain.
- **#19 adaptive jitter / #23 loss-reorder-PLC:** first static audits found no evidence-backed source defect. Bounded queues and regression tests exist; congested LAN and heard quality still need field acceptance.
- **#20 recovery timers:** link-loss loop is 2 s probe / 2 s request timeout / 60 s budget. Separate 5 s HTTPS probe is only WebSocket heartbeat fallback; PC watchdog is another independent mechanism.
- **#26 background:** started foreground service survives Activity unbind/recents swipe; wake/Wi-Fi locks release on pause/stop. `START_NOT_STICKY` does not guarantee process-death auto-restart; Doze/OEM checks remain physical.

## Product boundaries and merge policy

- Windows + Android only; wireless Wi-Fi/LAN only. No USB/ADB/wired transport or other platforms.
- Microphone tasks #8–#17 and #21 stay last, after all non-mic work and unified playback acceptance.
- No app-authored mute flashes, status badges, toasts, tray prompts or state notifications.
- PR #4 is separate Draft and includes USB/ADB TCP paths; never merge wholesale. Reuse only Wi-Fi/LAN portions after scope filtering and license/notice review.
- Maximum three distinct approaches per blocker; then park and move to independent work.

## Next sequence

1. Refresh current PR head and CI. If Windows Volume Reader Tests passed, close the current #1–#5 automated gate; otherwise diagnose the exact failing step.
2. Check all new source changes and tests at the latest SHA; commit promptly.
3. Continue remaining non-microphone source/integration checks.
4. Then run one combined Windows + Android physical playback acceptance (volume/mute, keepalive, output routes, background, reconnect/network switch, packet loss/PLC and latency calibration).
5. Only after that start microphone work.

## Handoff integrity

Always create a new Git tree from the exact current parent commit's `tree.sha`. After each commit inspect its file list and re-fetch every changed file at the new SHA; compare blobs/content before continuing. Never assume branch update success means intended files survived. Record each issue as symptom → cause → fix → regression test → remaining limitation. Do not repeat resolved investigations unless new evidence contradicts them.
