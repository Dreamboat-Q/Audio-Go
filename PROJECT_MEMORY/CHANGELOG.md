# Project memory changelog

## 2026-12-04 — Initial persistent project-memory system

- Commit: `227d64e51f48b6f1ca7b8e5d3567bdf5b3c61114` on `work/audio-go-integration` (PR #2 head).
- Added `PROJECT_MEMORY/` entry point, current status, requirements, task tracker, decisions, blockers, test evidence, and session log.
- Captured the known 26-item roadmap and deferred microphone work to the final phase.
- Recorded verified GitHub branch/PR snapshot and separated implementation from CI/build/device acceptance.
- Documentation-only change; no application source change, PR merge, or new feature completion is claimed.

## Previous verified project changes (snapshot only)
- Integration branch `ac8cc84d1fbd4d3d6e58ac27ee2beea4b8256919` contains the project work described in PR #2 snapshot.
- PR #2 description was updated on 2026-12-04 to reflect current priorities and outstanding physical-device acceptance.
- No application code commit was made in the session immediately before this memory-system setup.

## 2026-12-04 — Adaptive playback quality port

- Commit: `2a9bb5187084121677cda45bf03ae9bb5b45e50b` on `work/audio-go-integration`.
- Ported the shared three-tier adaptive Opus policy and Windows process CPU sampler from `work/audio-go-adaptive` into the integration branch.
- Wired pressure-driven bitrate/complexity changes into both Wi-Fi UDP and USB/ADB TCP encoder paths; added MIT attribution and updated roadmap/competitor audit.
- Deliberately excluded microphone-only commits and unrelated platform/style changes.
- CI run `47307422939` and Test Builds run `47307412742` were in progress at handoff; no pass or device acceptance is claimed.
