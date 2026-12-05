# Latest Audio-Go handoff

Updated: 2026-12-05  
Repo: `Dreamboat-Q/AudioGo`  
Active branch: `work/audio-go-integration` · PR #2  
Current PR head: `942c6740dee21ebca4e3658918fac27041f61a92` (documentation-only checkpoint)  
Latest application-code SHA: `18aa2aeb0a3a4c50d5c242b8f071f917d77da579`

## First-release scope — fixed at 15 tasks

Included: **#1–#7, #18–#20, #22–#26**.  
Excluded: microphone #8–#17 and #21. They are a later iteration; do not implement, validate or count them in today's workload, the first-release denominator or release acceptance.

## Current validation

- CI run `47507850573` on PR head `942c6740dee21ebca4e3658918fac27041f61a92`: Android JVM tests initially hit Maven Central HTTP 429 while downloading Kotlin 2.0.21 dependencies; Gradle did not reach the tests. Only the failed Android job was rerun; current retry: **in progress**.
- Windows, frontend, website and dependency audit passed on the original run. Windows Rustfmt, Clippy and Cargo tests passed.
- Test Builds run `47507846617`: **SUCCESS** on the same PR head.
- Audio-Go-Android-arm64-debug-test: ID `15927687393`, 72163558 bytes
- Audio-Go-Windows-x64-test: ID `15927642413`, 5441487 bytes
- Audio-Go-Opus-frame-benchmark: ID `15927418504`, 911 bytes
- Product-code SHA `18aa2ae` already passed full CI and Windows/Android Test Builds. The new PR-head failure is a dependency-rate-limit issue, not evidence of a product regression.
- No physical Windows/Android playback acceptance is recorded. GitHub integration cannot verify local working-tree cleanliness.

## Latest application changes at `18aa2ae`

- #5 U16 keepalive exact silence = 32768; stable CPAL DeviceId endpoint tracking.
- #1–#5 endpoint/app-session mute read failures fail closed; confirmed missing session is distinguished from unreadable COM state.
- #7 history chart records only path estimates with valid UDP RTT; known-minimum display remains separate.

## Previously resolved — do not reopen without new evidence

- #22 mDNS belongs to discovery JoinSet; starts only after UDP bind and is cancelled with discovery stop/restart.
- #24 backend-owned route recovery fixes WebView dependency, duplicate restart, pause, stale-after-stop and lost-WebSocket cases. Pre-API-37 AAudio disconnect recovery is covered; API-37 same-config callback is parked.
- #25 bounded resampler input, strict PCM/float WASAPI parsing, and DATA_DISCONTINUITY reset are implemented.
- #19 jitter and #23 packet-loss/reorder/PLC first static audits found no evidence-backed source issue; physical congestion/loss quality remains.
- #20 link-loss recovery is 2 s probe / 2 s timeout / 60 s budget. Separate 5 s HTTPS probe is WebSocket-heartbeat fallback.
- #26 foreground service survives Activity unbind/recents swipe; wake/Wi-Fi locks release on pause/stop. START_NOT_STICKY does not guarantee process-death restart.

## Product boundaries

- Windows + Android only; Wi-Fi/LAN wireless only. No USB/ADB/wired transport.
- No app-authored mute flashes, badges, status prompts, tray indicators or toasts.
- PR #4 includes USB/ADB TCP; never merge wholesale. Only Wi-Fi/LAN portions may be selectively reused after license review.
- Microphone items #8–#17 and #21 are out of scope for this release.

## Remaining sequence

1. Finish the Android Maven-429 retry. If rate limiting persists, retain the successful application SHA `18aa2ae` validation and accurately record the infrastructure limitation.
2. Finish remaining source/integration checks for the 15 included tasks; fix only demonstrated defects.
3. Re-run exact-SHA CI/build after any final code change.
4. Prepare one combined Windows + Android physical acceptance: gain/mute, keepalive, routes, background, reconnect/network switching, loss/PLC and latency calibration.
5. Do not claim physical acceptance until device results exist.

## Handoff integrity

Build each Git tree from the exact current parent's `tree.sha`. Inspect the commit file list and re-fetch every changed file after commit. Record each issue as symptom → cause → fix → regression test → remaining limit.
