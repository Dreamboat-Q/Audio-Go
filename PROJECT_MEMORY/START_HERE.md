# Audio-Go — project memory entry

Last reconciled: 2026-12-05
Latest validated application-code SHA: `04d00b4504fd732995b87979d82e388c24225494`
Repository: https://github.com/Dreamboat-Q/Audio-Go
Primary development branch: `work/audio-go-integration`
Primary integration PR: [#2](https://github.com/Dreamboat-Q/Audio-Go/pull/2)
Separate adaptive PR: [#4](https://github.com/Dreamboat-Q/Audio-Go/pull/4), still targets `main`; do not merge wholesale.

## Hard product requirements

- Phone-to-PC audio uses Wi-Fi/LAN only, including Wi-Fi hotspot connectivity.
- No recurring setup, daily cable insertion, or repeated pairing/authorization.
- An additional wireless method is not approved unless it can be configured once, reconnect unattended, and is explicitly approved.
- Manual IP is only an alternate way to discover a peer on Wi-Fi/LAN.
- Windows desktop and Android are the only delivery platforms.
- Microphone work is the final development phase; do not start it until all non-microphone work and playback acceptance are complete.
- Keep the product unobtrusive. Do not add mute flashes, badges, status indicators, tray prompts, or app-authored state notifications.
- Reuse mature open-source code when useful; check license, attribution, security and compatibility.
- For each blocker, attempt no more than three genuinely different approaches, then park it and work elsewhere.
- Commit completed work promptly and update this memory.
- Distinguish discussed, modified, automated tests, CI, package builds and physical-device acceptance.

## Session recovery procedure

1. Read this file, then `CURRENT_STATUS.md`, `REQUIREMENTS.md`, `TASK_TRACKER.md`, `DECISIONS.md`, `BLOCKERS.md`, `TEST_RESULTS.md`, and the newest `SESSION_LOG.md` entry.
2. Query GitHub branch heads, latest commits, PRs, CI, artifacts and exact SHA associations. Do not assume this snapshot is current.
3. Use source and Git history as implementation evidence; CI/build/test evidence applies only to the exact commit and job that produced it.
4. Preserve concurrent work; do not force-push.
5. Resume non-microphone work. Do not request piecemeal physical testing.
6. Once all non-microphone implementation and automated checks are complete, perform one coordinated Windows + Android physical playback acceptance pass.

## Progress reporting

There are 26 numbered implementation tasks. Report the current numbered task or cross-cutting gate, current completion estimate, remaining time for that work, and total project remaining time. Recalculate from actual remaining work and recent throughput; state uncertainty rather than invent precision.

## Evidence hierarchy

1. Current GitHub source and commit SHA
2. CI run/job tied to that SHA
3. Build artifact tied to that SHA
4. Physical-device record with device/OS, steps, observations and outcome
5. Conversation history (context only)

## Memory files

- `CURRENT_STATUS.md`: GitHub snapshot and active work
- `REQUIREMENTS.md`: durable product and engineering constraints
- `TASK_TRACKER.md`: all 26 items and cross-cutting gates
- `DECISIONS.md`: technical/product rationale
- `CHANGELOG.md`: code and documentation changes
- `BLOCKERS.md`: active gaps and next actions
- `TEST_RESULTS.md`: CI/build/device evidence
- `SESSION_LOG.md`: append-only handoff notes

GitHub queries do not establish local working-tree state. If no local checkout is available, say local uncommitted changes cannot be verified.
