# Durable user requirements

Last reconciled: 2026-12-04

## Product scope
- Supported delivery platforms: Windows desktop and Android.
- Do not spend time supporting macOS, Linux, or other platforms as product targets. Remove platform-specific project/CI scope when safe; retain shared source/dependencies if Windows/Android require them.
- Primary use case: low-latency, stable PC-to-Android audio over LAN/Wi-Fi.
- Reverse phone-microphone-to-Windows functionality is in scope but must be the final development phase.

## Experience requirements
- The application should run unobtrusively in the background.
- Do not add mute flashing, mute badges, red markers, tray status indicators, tooltips, toast/status prompts, or other app-authored state notifications.
- Do not add visual state feedback merely to explain whether playback or microphone is active.
- Android may require a foreground-service notification under OS policy. Distinguish unavoidable system notification from optional app-authored controls/actions; do not claim notifications can be eliminated without verifying Android behavior and policy.

## Engineering requirements
- Prefer adapting/reusing mature open-source implementations over reinventing established functionality, subject to license, attribution, security, and compatibility review.
- User authorizes direct inspection and reuse of relevant public project code where license permits.
- Keep latency low, but do not sacrifice stability without measurements.
- Complete all non-microphone work and automated checks before the unified physical-device playback test.
- Complete Windows and Android desktop/app-side work before asking for physical testing; avoid piecemeal test requests.
- Commit completed work promptly and update project memory with every meaningful handoff.
- For one blocker, attempt no more than three distinct approaches. If all fail, record it and switch to another task.
- Do not repeatedly ask for information or permissions already provided.
- Do not stop after a progress report when useful implementation work can continue.

## Reporting
- Give total tracked task count, current task number, current-task completion estimate, current-task remaining time, and total project remaining time.
- Base estimates on inspected remaining work and recent throughput. Mark uncertainty; never fabricate precision.
- Distinguish discussed/planned, implemented, automated-test passed, build passed, and physical-device verified.
