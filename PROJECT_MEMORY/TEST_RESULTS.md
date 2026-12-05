# Test and build evidence

## Current application-code checkpoint — `26c83239108c5ef8e407b29551ab7d8d32453b35` (2026-12-05)

- **CI Validation `47505051800`: SUCCESS**, exact head SHA `26c83239108c5ef8e407b29551ab7d8d32453b35`.
- **Test Builds `47505045658`: SUCCESS**, same exact SHA.
- Passed CI jobs:
  - Windows: Rustfmt, Clippy PC, Cargo Test (Windows), Windows Volume Reader Tests.
  - Android: Rustfmt, Clippy Android, Android JVM Unit Tests.
  - Frontend: Prettier, ESLint, TypeScript typecheck, Bun tests.
  - Website: unit tests, type-check and Vue/Vite build.
  - Rust dependency audit.
- Test-build outputs:
  - Windows `Audio-Go-Windows-x64-test`: artifact ID `15925793981`, 5,440,716 bytes.
  - Android `Audio-Go-Android-arm64-debug-test`: artifact ID `15926377493`, 72,163,649 bytes.
  - Opus frame benchmark: artifact ID `15925569371`, 909 bytes.
- Changes validated on this SHA include: resampler input-staging preallocation; WASAPI PCM/IEEE-float format validation and rejection of unknown/truncated descriptors; resampler reset on `DATA_DISCONTINUITY`; mDNS lifecycle supervision under the discovery JoinSet.
- Rustfmt retry history is closed: `62b2b5f` and `4b99fa4` failed formatting; a first targeted attempt accidentally removed an earlier module's blank line, then `26c8323` removed the exact newline before the unique `mod discontinuity_tests` marker. Final CI is green on `26c8323`; do not repeat this investigation absent a new diff.

## Physical-device acceptance

**No physical Windows/Android playback acceptance is recorded.** Remaining checks include Windows Volume Mixer and output endpoint changes; Android independent gain, speaker/wired/Bluetooth route and screen-off/Doze/OEM behaviour; network loss/reconnect/AP/hotspot and discovery rebind; congested Wi-Fi and perceived latency. CI and build artifacts do not constitute device acceptance.

## Evidence rule

Every result is tied to the exact SHA. CI proves checks that actually ran; package creation is not device installation/playback. Record device model/OS/build, test steps, observations, result and code SHA for physical checks.

## First-release source closeout — `b66ba18`

- Reconnect restores persisted Gain + Match PC before stream creation; restore failure aborts connection. Tests assert ordering and initial gain.
- New PC handshake replaces prior gain/mute; missing PC-volume capability clears previous host state.
- Gain dB and persisted preferences are finite/type/range checked; remote PC level is clamped to 0…1. Invalid levels become unknown while a true PC mute remains active.
- Keepalive U16 midpoint 32768; endpoint uses CPAL DeviceId; mute read errors fail closed.
- First-run welcome and duplicate-instance popups removed. Keepalive emits digital silence only.
- Latency history records full path estimates only when valid UDP RTT exists.
- CI `47532080793` and Test Builds `47532076638` both succeeded on this SHA.
- Remaining release gate is one combined Windows + Android physical acceptance pass; see `docs/FIRST_RELEASE_ACCEPTANCE.md`.

## Known parked platform limit

#24 API 37+ same-configuration AAudio route changes can keep a compatible stream open and require `AAudioStream_routingChangedCallback`. Rust oboe 0.6.1 lacks a setter. Three approaches assessed; native-wrapper fork parked. Keep this limitation explicit for API 37+ devices.
