# Latest Audio-Go handoff

Updated: 2026-12-05  
Repo: `Dreamboat-Q/AudioGo`  
Branch: `work/audio-go-integration` · PR #2 (open Draft)  
PR head: re-query the live PR ref on every recovery (documentation-only commits advance it)  
Latest application-code SHA: `b66ba1873ecfcb77caf65f92445a4b7776e24977`

## First-release scope

**15 tasks:** #1–#7, #18–#20, #22–#26.  
Microphone #8–#17 and #21 are excluded from the first release and reserved for a future iteration. Do not implement, count or treat them as blockers.

## Automated validation — exact SHA

<badge color="success">All CI passed</badge> <badge color="success">Both test packages built</badge>

- CI Validation `47532080793`: SUCCESS — Windows Rustfmt, Clippy, Cargo tests and Windows Volume Reader; Android Rustfmt, Clippy and JVM tests; frontend; website; Rust dependency audit.
- Test Builds `47532076638`: SUCCESS on the same SHA.
- Windows x64 artifact: `15937753166` (5,440,883 bytes).
- Android arm64 APK: `15938147137` (72,131,634 bytes).
- Opus benchmark: `15937907856` (912 bytes).
- No physical Windows/Android acceptance is recorded. CI/artifacts do not prove installed-device playback. GitHub cannot inspect local working-tree cleanliness.

## Newly closed implementation issues

- Persisted Gain + Match PC settings restore atomically **before** stream creation. If restore fails, connection aborts rather than playing with stale state.
- New PC handshake replaces previous PC volume/mute. If a host does not report PC volume, previous host state is cleared.
- Gain dB and persisted values are validated; remote PC level is finite-checked/clamped. Invalid level becomes unknown, while explicit PC mute remains.
- U16 keepalive uses exact digital-silence midpoint 32768. Default endpoint tracking uses CPAL DeviceId. Endpoint/app-session mute-read errors fail closed.
- First-run welcome and duplicate-instance popups removed. Keepalive emits digital silence only; tray remains for deliberate settings access.
- Latency history records only full path estimates with valid UDP RTT; known-minimum display remains separate.

## Resolved earlier — do not reopen without new evidence

- #22 mDNS is owned by discovery JoinSet, starts after UDP bind and stops/restarts with discovery.
- #24 backend-owned route recovery handles WebView dependency, duplicate events, paused/stopped sessions and WebSocket restoration. API 37+ same-configuration AAudio callback remains parked; Rust oboe 0.6.1 lacks the setter.
- #25 bounded resampler staging, strict PCM/IEEE-float WASAPI parsing and DATA_DISCONTINUITY reset are implemented.
- #19 jitter and #23 loss/reorder/PLC static reviews found no evidence-backed source defect; physical congestion/loss quality remains.
- #20 recovery is 2 s probe / 2 s timeout / 60 s budget. Separate 5 s HTTPS probe is only WebSocket-heartbeat fallback.
- #26 foreground service survives Activity unbind/Recents removal; wake/Wi-Fi locks release on pause/stop. START_NOT_STICKY does not guarantee process-death restart.
- #18 production frame contract remains 10 ms; encoder-only benchmark is not end-to-end proof.

## Product boundaries

- Windows + Android only; wireless Wi-Fi/LAN only. No USB/ADB/wired transport.
- No app-authored welcome, duplicate-instance, mute or playback-state notifications/popups.
- PR #4 contains USB/ADB TCP and must not be merged wholesale.
- Microphone tasks are excluded from this release.

## Remaining release gate

Run the coordinated Windows + Android physical acceptance in `docs/FIRST_RELEASE_ACCEPTANCE.md`. Record PASS / FAIL / NOT TESTED per task group and source SHA. Keep API 37+ same-config routing callback visible as a limitation on relevant Android devices.

## Handoff integrity

Build each Git tree from the exact current parent's `tree.sha`. Inspect commit file lists and re-fetch every changed file after commit. Record each issue as symptom → cause → fix → regression test → remaining limit. Never infer physical acceptance from CI or artifact existence.
