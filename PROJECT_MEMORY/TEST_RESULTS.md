# Test and build evidence

Latest reconciled application-code validation: SHA `3ff1e250feae25050f1931b184e953c287223a4b` (2026-12-05). Historical snapshots below apply only to the exact commits and runs named.

Last reconciled: 2026-12-04

## Verified GitHub automation snapshot

| Commit / PR | Workflow | Result | What it proves |
|---|---|---|---|
| PR #2 head `ac8cc84d1fbd4d3d6e58ac27ee2beea4b8256919` | CI run `47302864384` | All listed jobs passed | Rust dependency audit, frontend checks, Android backend checks, Windows backend checks |
| Same PR #2 head | Test Builds run `47302853959` | Passed | Windows x64 test package and Android arm64 debug APK were produced |

Recorded checks included frontend formatting/lint/typecheck/tests; Android Rustfmt/Clippy/JVM checks; Windows Rustfmt/Clippy/Cargo/volume-reader tests; Android arm64 debug APK; Windows desktop test build.

Artifacts:
- `Audio-Go-Windows-x64-test` (~9.9 MB), artifact ID `15826075789`
- `Audio-Go-Android-arm64-debug-test` (~72.8 MB), artifact ID `15824863446`

Artifacts were not installed or tested on physical devices in the recorded session.

## Adaptive PR snapshot
- PR #4 Windows and Android checks were reported passing.
- Aggregate result was marked abandoned because the macOS check was cancelled.
- macOS is not a delivery target; remove that matrix dependency as part of platform cleanup.
- Re-query current CI; these are historical results, not current guarantees.

## Physical-device acceptance
**No physical-device playback acceptance is recorded.**

Required future evidence:
- Windows version/build, audio endpoint, Volume Mixer session, endpoint/session gain, mute transitions, output-device changes, audible artifacts.
- Android device/model, Android version, Wi-Fi conditions, lock-screen/background/recents behavior, route changes, reconnect behavior, perceived/recorded latency.
- Test steps, observations, pass/fail, and regression commit SHA.

## Reporting rule
Successful CI or build artifacts must never be described as successful physical-device testing. A feature marked implemented is not accepted until its criteria and required platform checks pass.

## Adaptive integration commit `2a9bb5187084121677cda45bf03ae9bb5b45e50b`
- CI Validation run `47307422939`: in progress when recorded.
- Test Builds run `47307412742`: in progress when recorded.
- The adaptive code is implemented in source, but no automated pass, artifact success, congested-LAN test, or physical-device acceptance is claimed until corresponding evidence is recorded.

## Adaptive encoder integration SHA `2a9bb5187084121677cda45bf03ae9bb5b45e50b`
- CI Validation run `47307422939`, latest attempt: Frontend Checks success; Rust Dependency Audit success; Android backend Clippy and JVM unit tests success; Windows backend Clippy, Cargo workspace tests, and Windows volume-reader tests success. Aggregate run was still completing post-job cleanup at last check.
- Test Builds run `47307412742`: Windows desktop test build success; Android arm64 debug APK success.
- Artifacts: Windows `Audio-Go-Windows-x64-test`, ID `15825899886`, ~9.9 MB; Android `Audio-Go-Android-arm64-debug-test`, ID `15825824954`, ~72.8 MB.

## Platform-cleanup SHA `a524aea015784d9b4b36b26ed83918589e098eff`
- Test Builds run `47309048714`: queued/in progress at last check.
- No validation result is claimed for this later commit yet.

## Platform cleanup + formatting-fix SHA `4e467733a950d2ea898caf148996f81735681fb4`
- CI Validation run `47309776745`: **success**. Frontend Checks, Rust Dependency Audit, Android backend, and Windows backend all passed.
- Windows backend: Rustfmt, Clippy PC, Cargo Test (Windows), and Windows Volume Reader Tests passed.
- Android backend: Rustfmt, Clippy Android, and Android JVM Unit Tests passed.
- Test Builds run `47309769080`: Windows desktop test build and Android arm64 debug APK both **success**.
- Artifacts: `Audio-Go-Windows-x64-test` ID `15828052152` (~9.5 MB); `Audio-Go-Android-arm64-debug-test` ID `15827844529` (~69.4 MB).
- Physical-device playback and congested-LAN behavior remain untested.

## Android active-network identity SHA `5d33960c1b406a07575162ed670ea48ed7c6b220`
- CI Validation run `47311470794`: frontend checks success; Rust dependency audit success; Android Rustfmt/Clippy/JVM unit tests success; Windows Rustfmt/Clippy/Cargo workspace tests/volume-reader tests success. Aggregate post-job cleanup was still running at last check.
- Test Builds run `47311461366`: Windows desktop test build success; Android arm64 debug APK success.
- Artifacts: Windows `Audio-Go-Windows-x64-test` ID `15827604682` (~9.5 MB); Android `Audio-Go-Android-arm64-debug-test` ID `15827639924` (~69.5 MB).
- Physical-device network switching, hotspot transition, and congested-LAN acceptance remain untested.


## Wireless-only cleanup validation — application SHA `04d00b4504fd732995b87979d82e388c24225494`

- CI Validation run `47379316452`: **success**.
  - Frontend Checks: success — Prettier, ESLint, TypeScript typecheck and Bun tests.
  - Rust Dependency Audit: success.
  - Android backend: success — Rustfmt, Clippy Android and Android JVM Unit Tests.
  - Windows backend: success — Rustfmt, Clippy PC, Cargo Test (Windows) and Windows Volume Reader Tests.
- Test Builds run `47379301269`: **success**.
  - Windows desktop x64 build: success.
  - Android arm64 debug APK: success.
- Artifacts (not installed or tested on physical devices):
  - Windows `Audio-Go-Windows-x64-test`, ID `15863787758`, 5,464,196 bytes.
  - Android `Audio-Go-Android-arm64-debug-test`, ID `15863996577`, 72,034,566 bytes.
- These results establish automated checks and package creation only. No Windows/Android physical playback acceptance, route-switch acceptance, congested-Wi-Fi test, or calibrated acoustic latency measurement is claimed.


## Android output-route recovery code — application SHA 3ff1e250feae25050f1931b184e953c287223a4b

- CI Validation run 47471358204: **success**.
  - Frontend Checks: success — Prettier, ESLint, TypeScript typecheck and Bun tests.
  - Rust Dependency Audit: success.
  - Android backend: success — Rustfmt, Clippy Android and Android JVM Unit Tests (including the four new OutputDeviceChangeTrackerTest cases).
  - Windows backend: success — Rustfmt, Clippy PC, Cargo workspace tests and Windows Volume Reader Tests.
- Test Builds run 47471352440: **success**.
  - Windows desktop x64 portable test package: success.
  - Android arm64 debug APK: success.
  - Opus frame-duration benchmark executed and uploaded.
- Artifacts (build products only; not installed on physical devices):
  - Windows Audio-Go-Windows-x64-test, ID 15912068352, 5,464,177 bytes.
  - Android Audio-Go-Android-arm64-debug-test, ID 15912056602, 72,029,990 bytes.
  - Opus Audio-Go-Opus-frame-benchmark, ID 15912485515, 1,355 bytes.
- Physical Android speaker/wired/Bluetooth route switching and physical Windows playback acceptance remain unperformed. No acoustic latency or hardware clock-drift claim is made.

## Documentation, branding and website workflow additions — pending validation

- The last fully verified application-source SHA remains `3ff1e250feae25050f1931b184e953c287223a4b` with CI Validation `47471358204` and Test Builds `47471352440` successful.
- Later website, branding, installer display-name and workflow edits are newer than that validated SHA. They must not inherit the earlier pass. A fresh CI run must pass, including the new Website Checks job, before these edits are considered validated.
- No physical Windows or Android acceptance has been recorded.


## Logo resource correction and route-recovery follow-up — 2026-12-05

### GO icon assets
- Rebuilt the Windows ICO using transparent PNG frames fetched from the integration branch (32×32, 128×128 and 256×256) and replaced Tauri `icon.ico`, website `favicon.ico` and WiX `Product.ico` with the same valid PNG-compressed multi-resolution blob.
- Windows + Android Test Builds run `47484055887` on SHA `3304b6b696530ba3cdd92535f7a9a2c6750e5b51`: **success** for Windows x64 and Android arm64 package builds. Device-level visual inspection remains unperformed.

### Android route recovery
- Commit `3304b6b` changed Android Oboe `DeviceNotAvailable` to request local playback-session rebuild and added the 750 ms frontend duplicate-restart coordinator with two TS tests.
- CI run `47484058878` on `3304b6b`: Android backend, Windows backend, dependency audit and Vue/Vite passed; only Prettier in `app-events-controller.ts` failed. Formatting fix is `69d3dc1`.
- CI run `47492173600` on `69d3dc1`: frontend checks (including Prettier/Bun tests), Android backend, dependency audit and Vue/Vite passed; Windows backend was still running at checkpoint. Test Builds `47492169240` on `69d3dc1`: Windows and Android packages both passed.
- Code review found a WebSocket lifecycle regression risk: `restart_session()` called `start_session()`, which aborts the tracked WebSocket. Commit `80eb76020e33f9a947eaeb5bf0b43506ddd2f053` restores the WebSocket after playback session recreation and adds a Rust regression test.
- Current head `80eb760`: CI run `47492456531` and Test Builds run `47492452352` pending/in progress at checkpoint. No pass is claimed yet.
- Physical route switching, WebView-removed/background routing, control channel continuity on hardware, and full Android output route acceptance are not tested on devices.
