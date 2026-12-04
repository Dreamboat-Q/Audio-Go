# Technical and product decisions

Last reconciled: 2026-12-05

| Decision | Rationale / constraint |
|---|---|
| Windows + Android are the only delivery platforms | User explicitly excluded other platforms |
| Microphone is last | Playback path and all non-microphone reliability work take priority |
| Unobtrusive/no custom status UI | User does not want mute flashes, badges, tray/status prompts, or state indicators |
| Dedicated render-session keepalive, not samples injected into captured PCM | Keep Audio-Go's render session alive without contaminating phone audio; verify actual output path |
| Digital silence for current integration keepalive | Integration implementation uses F32/I16 zeros and U16 midpoint; do not confuse with older main-branch 20 Hz pilot tone |
| Windows endpoint gain and Audio-Go session gain are distinct | Application Loopback is treated as pre-endpoint-volume; endpoint dB is converted to linear gain and combined with process session gain |
| Android Match Volume With PC gates synchronized PC gain | Preserve independent phone playback control when matching is disabled |
| Latency must be labelled as an estimate | RTT/2 is an assumption; PC capture/encode and final DAC/Bluetooth latency are not measured |
| Adaptive quality degrades quickly and recovers with hysteresis | Reduce encoding pressure under sustained CPU/queue/drop stress without oscillation |
| Do not merge adaptive PR wholesale into integration | Branch ancestry and integration changes differ; selectively port reviewed commits/files |
| Preserve third-party license notices | LAN Audio MIT; Audio Share Apache-2.0; AudioRelay proprietary (behavior reference only) |
| Physical-device acceptance is a separate gate | CI and APK/EXE build success do not prove real playback behavior |
| Android OS foreground notification differs from app-added status UI | OS service requirements may constrain notification removal; verify rather than promise |

## Known technical details
- Integration `session_keepalive.rs`: CPAL render stream writes digital silence (F32/I16 zeros, U16 midpoint), retries/rebuilds on relevant failures/device changes.
- Older `main` implementation used a low-level 20 Hz pilot tone. Do not assume the branches are identical.
- Windows watcher reads default endpoint master level in dB and Audio-Go session scalar; endpoint dB is converted to linear amplitude gain before combination.
- Adaptive code on `work/audio-go-adaptive` includes CPU EWMA/trend prediction, three pressure tiers, queue/drop signals, and slower recovery hysteresis. Inspect exact source before porting; branch snapshot includes Windows process CPU sampling.
- Android playback service is intended to own playback independently of Activity; recents swipe should not disconnect. System foreground-service notification behavior is distinct from optional app status UI.

## 2026-12-04 — Connection transport policy

- Product transport is Wi-Fi/LAN wireless only. Wi-Fi hotspot is acceptable because the audio connection remains wireless.
- Remove USB cable, ADB-over-USB, USB tether/RNDIS, Ethernet tether, and all other wired phone-to-PC transport paths end-to-end; no fallback or debug mode.
- Additional wireless transports are not approved unless one-time setup and unattended persistence/reconnect are demonstrated, and the user explicitly approves them.
- Manual IP entry may remain as a Wi-Fi/LAN discovery alternative only; it does not justify a wired transport.


## 2026-12-05 — Fixed Wi-Fi-only mobile connection API

- Removed the mobile settings/store/persistence/Tauri connection-mode selector and discovery mode parameter. Network state exposes `wifiAvailable`, not a list of selectable modes.
- The shared `ConnectReq.mode` serialization field remains fixed to `ConnectionMode::Wifi` so updated phones continue to interoperate with existing Windows desktop builds. It is protocol compatibility only, not a user setting or alternate path.
- `NetworkLinkDetector` now detects from the client IP; it no longer accepts an unused connection-mode parameter.
- Android Wi-Fi hotspot detection accepts P2P tether interface patterns only when the local interface owns gateway IPv4 `.1`; an ordinary P2P client is not enough.
