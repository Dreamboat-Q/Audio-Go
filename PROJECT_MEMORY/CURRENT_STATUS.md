# Current project status

Last reconciled: 2026-12-05  
Repository: `Dreamboat-Q/AudioGo` · Branch: `work/audio-go-integration` · PR #2 open Draft

## Verified checkpoint

| Item | Value |
|---|---|
| Application SHA | `b66ba1873ecfcb77caf65f92445a4b7776e24977` |
| Current PR head | Re-query the live PR ref on every recovery; docs-only commits advance it |
| CI Validation | `47532080793` — SUCCESS |
| Test Builds | `47532076638` — SUCCESS |
| Windows x64 artifact | `15937753166` |
| Android arm64 artifact | `15938147137` |
| Opus benchmark artifact | `15937907856` |
| Physical Windows/Android acceptance | Not performed |
| Local working tree | Unknown via GitHub connector |

CI passed all Windows backend steps (Rustfmt, Clippy, Cargo tests, Windows Volume Reader), Android backend steps (Rustfmt, Clippy, JVM tests), frontend, website and dependency audit. Both Windows and Android test packages were built from the same SHA.

## First-release scope

Exactly **15 tasks**: #1–#7, #18–#20, #22–#26. Microphone #8–#17 and #21 are excluded and reserved for a future iteration.

## Current implementation status

- **#1–#5 volume/mute/keepalive:** implementation and automated checks complete. Persisted Gain + Match PC restore before stream creation; restore failure aborts. New PC handshake replaces old state; absent capability clears old PC volume/mute. Invalid gains/remote levels are handled safely. Keepalive is digital silence only, U16 midpoint 32768, endpoint keyed by CPAL DeviceId, mute read errors fail closed. Startup welcome/duplicate-instance popups removed.
- **#6–#7 latency:** main readout separates known minimum from measured estimate; history only samples complete path values when valid UDP RTT exists.
- **#18:** production remains 10 ms; codec-only benchmark does not justify changing protocol frame contract.
- **#19/#23:** source and regression coverage reviewed; no evidence-backed source change needed. Physical congested-Wi-Fi/loss/PLC quality remains.
- **#20:** 2 s probe interval / 2 s timeout / 60 s recovery budget; separate 5 s HTTPS is WebSocket-heartbeat fallback.
- **#22:** mDNS task is supervised with discovery lifecycle; physical AP/hotspot/rebind remains.
- **#24:** backend route recovery covers duplicates, pause/stop and WebSocket restoration. API 37+ same-config AAudio routing callback is a known parked limitation.
- **#25:** bounded staging, strict WASAPI format validation and DATA_DISCONTINUITY reset; physical driver layout/drift/audio quality remain.
- **#26:** foreground service survives Activity unbind/Recents removal; Doze/OEM behavior and process-death policy need device acceptance.

## Next

Run the one combined Windows + Android physical acceptance procedure in `docs/FIRST_RELEASE_ACCEPTANCE.md`. Record PASS / FAIL / NOT TESTED by task group. Do not report first release physically accepted until these results exist.
