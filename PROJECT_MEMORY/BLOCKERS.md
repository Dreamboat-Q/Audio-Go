# Active blockers and next actions

Last reconciled: 2026-12-04

## 1. Adaptive quality (#19) is ported; validation is pending

Evidence at snapshot:
- Selective port committed to integration as `2a9bb5187084121677cda45bf03ae9bb5b45e50b`.
- Added `adaptive.rs` and `cpu_sampler.rs`; wired both UDP and TCP/ADB encoder adaptation.
- Preserved integration's later volume, keepalive, latency, and reconnect code by applying only the adaptive branch versions of the overlapping files.
- Did not port microphone commits or unrelated platform/style changes.
- PR #4 remains a separate draft targeting `main`; do not merge it wholesale.
- CI run `47307422939` and Test Builds run `47307412742` are currently in progress.

Next:
1. Inspect both workflow job results and fix only demonstrated failures.
2. Confirm the PR #2 head equals the new integration commit.
3. Once validation passes, proceed to the next independent non-microphone task.
4. Congested-LAN/real-device behavior remains unverified.

## 2. Platform cleanup remains
Inspect CI workflows, Tauri config, Rust cfgs, artwork, scripts, and dependencies. Remove macOS/Linux delivery targets and platform-only code only when not needed by Windows/Android. Avoid broad destructive edits; run relevant checks.

## 3. Non-microphone acceptance remains
Windows volume/mute/keepalive physical behavior is unverified. Latency metrics are partial estimates. Network recovery, packet loss, interface switching, route switching and background playback need remaining code review and automated/device acceptance.

## 4. Physical-device gate
PR #2 CI and test builds passed at recorded SHAs, but neither Windows nor Android has physical-device acceptance evidence. Do not ask for piecemeal testing. Schedule one coordinated playback acceptance pass after all non-microphone work and automated checks are complete.

## Blocker policy
For one blocker, try at most three distinct approaches. Record each approach and result. Then park it and proceed to an independent task.
