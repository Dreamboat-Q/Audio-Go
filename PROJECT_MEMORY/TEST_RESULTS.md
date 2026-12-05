# Test and build evidence

Latest verified code SHA: `0d5a335a52c333e56fb496d6a557771fa2bf587c` (2026-12-05).

## Latest integration branch validation

- **CI Validation run `47496796083`: SUCCESS**, exact head SHA `0d5a335a52c333e56fb496d6a557771fa2bf587c`.
  - Frontend: Prettier, ESLint, TypeScript typecheck and Bun tests passed.
  - Windows: Rustfmt, Clippy PC, Cargo Test (Windows), Windows Volume Reader Tests passed.
  - Android: Rustfmt, Clippy Android and Android JVM Unit Tests passed.
  - Rust dependency audit passed.
  - Website: unit tests, type-check and Vue/Vite build passed.
- **Test Builds run `47496793058`: SUCCESS**, same exact SHA.
  - Windows x64 desktop test package build passed.
  - Android arm64 debug APK build passed.
  - Opus 2.5/5/10/20 ms encoder benchmark completed and uploaded.
- Artifacts (not installed or tested on physical devices):
  - Windows `Audio-Go-Windows-x64-test`: ID `15922864063`, 5,439,641 bytes.
  - Android `Audio-Go-Android-arm64-debug-test`: ID `15922504716`, 72,087,746 bytes.
  - Opus `Audio-Go-Opus-frame-benchmark`: ID `15922988960`, 910 bytes.

This supersedes previous entries that said validation on `80eb760` was still pending.

## Physical-device acceptance

**No physical Windows/Android playback acceptance is recorded.**

Still to validate on devices: Windows Volume Mixer persistence, master/app gain and mute behaviour, output endpoint changes, capture fallback and audible quality; Android independent gain, speaker/wired/Bluetooth route changes, screen-off, Doze/vendor battery behaviour, reconnect and network/AP/hotspot changes; congested-Wi-Fi loss/jitter recovery; perceived latency versus recording. Keep measured and estimated values separate.

## Evidence rule

CI proves only checks run on the named SHA. Test Builds prove package generation. Neither proves APK/MSI/portable package installation, audible playback, route handling, background survival or physical latency. Every device record must state model/OS/build, steps, observations, result and tested source SHA.

Older workflow results are retained in Git history; re-query live runs before relying on any historical SHA.
