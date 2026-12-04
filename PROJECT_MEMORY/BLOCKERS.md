# Active blockers and next actions

Last reconciled: 2026-12-04

## 1. Adaptive quality (#19): encoder adaptation validated; jitter-driven buffer policy remains open

Evidence at snapshot:
- Selective port committed to integration as `2a9bb5187084121677cda45bf03ae9bb5b45e50b`.
- Added `adaptive.rs` and `cpu_sampler.rs`; wired both UDP and TCP/ADB encoder adaptation.
- Preserved integration's later volume, keepalive, latency, and reconnect code by applying only the adaptive branch versions of the overlapping files.
- Did not port microphone commits or unrelated platform/style changes.
- PR #4 remains a separate draft targeting `main`; do not merge it wholesale.
- CI run `47307422939`: required individual jobs passed for the adaptive code SHA (`2a9bb518...`); aggregate post-job cleanup was still running at last check.
- Test Builds run `47307412742`: Windows x64 and Android arm64 artifacts succeeded for the adaptive code SHA.
- Platform cleanup follow-up `a524aea...` has Test Builds run `47309048714` in progress.
- The roadmap item remains partial: current watchdog adapts Opus encoder bitrate/complexity from CPU/queue/drop pressure; it does not yet adapt Android jitter-buffer policy from measured jitter.

Next:
1. Continue the next non-microphone item; return to measured-jitter policy after transport metrics are understood.
2. Congested-LAN/real-device behavior remains unverified.

## 2. Wi-Fi/interface switch recovery (#22) is improved; device acceptance remains open
- Android `getTransportType()` now includes `Network.getNetworkHandle()` as a fourth transport field.
- `DiscoveryService::get_network_identifier` includes that handle, so a network switch is visible even if interface name, MAC, and DHCP IP are unchanged.
- Rust regression test proves differing network handles produce differing IDs; frontend regression test proves a changed network ID triggers discovery stop/start while local IP remains the same.
- Commit `dadb12b...` contains the implementation; `5d33960...` contains the frontend test and rustfmt correction.
- CI run `47311470794`: all required test jobs passed; aggregate post-job cleanup was still running at last check. Test Builds run `47311461366`: Windows and Android artifacts passed.
- Still unverified on physical Android hardware, including hotspot and Wi-Fi↔cellular transitions.

## 2. Platform cleanup remains
Inspect CI workflows, Tauri config, Rust cfgs, artwork, scripts, and dependencies. Remove macOS/Linux delivery targets and platform-only code only when not needed by Windows/Android. Avoid broad destructive edits; run relevant checks.

## 3. Non-microphone acceptance remains
Windows volume/mute/keepalive physical behavior is unverified. Latency metrics are partial estimates. Network recovery, packet loss, interface switching, route switching and background playback need remaining code review and automated/device acceptance.

## 4. Physical-device gate
PR #2 CI and test builds passed at recorded SHAs, but neither Windows nor Android has physical-device acceptance evidence. Do not ask for piecemeal testing. Schedule one coordinated playback acceptance pass after all non-microphone work and automated checks are complete.

## Blocker policy
For one blocker, try at most three distinct approaches. Record each approach and result. Then park it and proceed to an independent task.
