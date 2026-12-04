# Audio-Go — project memory entry

Last reconciled: 2026-12-04
Latest application-code commit: `5d33960c1b406a07575162ed670ea48ed7c6b220` (Android active-network switch detection + regression tests; CI/build passed)
Repository: https://github.com/Dreamboat-Q/Audio-Go
Primary development branch: `work/audio-go-integration`
Primary integration PR: [#2](https://github.com/Dreamboat-Q/Audio-Go/pull/2)
Code snapshot before memory documentation commit: `ac8cc84d1fbd4d3d6e58ac27ee2beea4b8256919`.
Memory documentation commit: `227d64e51f48b6f1ca7b8e5d3567bdf5b3c61114`.

## Hard connection policy

Phone-to-PC connection is Wi-Fi/LAN wireless only (including Wi-Fi hotspot). Do not retain USB cable, ADB-over-USB, USB tether/RNDIS, wired Ethernet/tether, daily cable insertion, manual ADB, or recurring pairing/authorization as fallback/debug modes. Remove their code/UI/dependencies/assets/docs/tests. Other wireless methods require one-time setup, unattended persistence/reconnect, and explicit user approval. Manual IP is allowed only for Wi-Fi/LAN discovery.

## Start every new session here

1. Read this file, then `CURRENT_STATUS.md`, `REQUIREMENTS.md`, `TASK_TRACKER.md`, `DECISIONS.md`, `BLOCKERS.md`, `TEST_RESULTS.md`, and the newest entry in `SESSION_LOG.md`.
2. Query GitHub; do not trust this snapshot without checking current branch heads, PRs, CI, artifacts, and latest commits.
3. Treat source code and Git history as implementation evidence. Treat CI/build/test artifacts as evidence only for the exact commit and job that produced them.
4. Confirm whether PR #2 or the integration branch moved. Never force-push or overwrite concurrent work.
5. Resume the next non-microphone task. Do not start microphone work until every non-microphone task and the playback device acceptance gate are complete.
6. Before ending a work session, update status/log/test evidence and commit the memory update together with or immediately after the code change.

## Scope and non-negotiables

- Deliver Windows desktop + Android only. macOS/Linux are not delivery platforms; remove their project/CI scope where safe, without breaking shared cross-platform source or dependencies.
- Keep the app unobtrusive: no mute flashing, status badges, tray prompts, tooltips, or app-authored status notifications. Distinguish unavoidable Android OS foreground-service notifications from app-added UI.
- Finish all non-microphone work before microphone work.
- Reuse mature open-source code when useful; preserve license notices and verify compatibility.
- At most three genuinely different approaches to one blocker; then park it and work elsewhere.
- Commit completed work promptly. Never report a planned change as implemented.
- Separate discussion, code implementation, automated tests, platform builds, and physical-device acceptance.
- Once all non-microphone work is complete, perform a coordinated Windows + Android physical-device playback acceptance pass.

## Progress reporting

Report total scope (26 tracked work items), current item, evidence-based completion estimate, estimated remaining time for current item, and estimated total project time. Recalculate estimates; if a reliable estimate is impossible, say so.

## Evidence hierarchy

1. Current GitHub source + commit SHA
2. CI run/job tied to that SHA
3. Build artifact tied to that SHA
4. Physical-device test record with device/OS, steps, observations, and result
5. Conversation history (context only; not implementation evidence)

## Memory files

- `CURRENT_STATUS.md`: current branch/PR and project snapshot
- `REQUIREMENTS.md`: durable user requirements and scope
- `TASK_TRACKER.md`: all 26 items and acceptance states
- `DECISIONS.md`: rationale for technical/product decisions
- `CHANGELOG.md`: committed code and documentation changes
- `BLOCKERS.md`: active blockers and next actions
- `TEST_RESULTS.md`: CI/build/device evidence
- `SESSION_LOG.md`: append-only session handoff notes

If memory conflicts with current source, correct the memory and explain the discrepancy in the session log. Never invent missing historical conversation details.
