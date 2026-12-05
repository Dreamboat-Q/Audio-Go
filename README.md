# Audio-Go

<div align="center">

<img src="assets/logo_transparent.svg" width="360" alt="Audio-Go GO logo" />

**Low-latency PC-to-Android audio over Wi-Fi / LAN.**

[Windows + Android](#supported-platforms) · [Current scope](#what-is-in-scope) · [Builds](#development-builds) · [Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md)

</div>

Audio-Go streams Windows desktop audio to an Android phone over a shared Wi-Fi or local network. The PC app captures desktop or per-application audio; the Android app receives, buffers, decodes and plays it.

## Project status

This repository is an active development fork. It currently produces Windows x64 and Android ARM64 test builds through GitHub Actions. **There is no public stable release published from this repository yet.** CI packages are development artifacts, not a claim of completed real-device acceptance.

## Supported platforms

| Side | Supported target |
| --- | --- |
| Sender | Windows 10 or newer, x64 desktop |
| Player | Android 8.0 or newer (API 26+); ARM64 test APK |

macOS, Linux, iOS and other platforms are not delivery targets.

## What is in scope

- Capture the Windows desktop mix or an individual application.
- Stream to one or more Android phones over Wi-Fi / LAN. Each phone has independent playback, source, bitrate and buffer settings.
- Use Opus or uncompressed PCM, with a 48 kHz stereo audio pipeline and a 10 ms production frame contract.
- Adaptive jitter buffering, packet-loss concealment, reconnect recovery, volume matching and independent phone gain controls.
- Six-digit initial pairing and authenticated TLS control traffic.
- Manual IP entry is only an alternate way to discover a peer on the same Wi-Fi / LAN.

### Connection requirements

Connect the PC and phone to the same reachable Wi-Fi/LAN. A phone hotspot is supported when both devices join that same wireless network. The audio stream itself is UDP over Wi-Fi/LAN.

**Wired and ADB connection paths are not supported:** no USB data cable, ADB-over-USB, USB tethering/RNDIS, Ethernet tethering, or cable-dependent fallback. No recurring cable insertion or daily pairing setup is part of the product.

LAN discovery may be blocked by guest networks, client isolation, VPN routing or firewall rules. Manual IP entry can help locate the same wireless peer; it does not create a different transport.

## What is deliberately out of scope

- macOS, Linux, iOS or any other non-Windows/non-Android delivery platform.
- USB, ADB, USB tether/RNDIS, wired Ethernet tethering and other cable-dependent phone-to-PC transports.
- Adding another transport unless it can be configured once, reconnect unattended, and is explicitly approved.
- Microphone streaming in the current development phase.

## Later iteration: microphone

Phone-microphone-to-Windows support (including virtual-microphone output) is deferred to a later phase. It will be reconsidered only after the Windows-to-Android playback features, automated checks and coordinated physical-device acceptance are complete. Existing partial microphone code is not a current acceptance claim or a reason to delay playback work.

## Audio and latency

All production audio is normalized to 48 kHz stereo. The current production path uses 10 ms frames. The Opus 2.5/5/10/20 ms benchmark is a codec-only comparison; it does not measure capture buffering, sender pacing, jitter residence, decoding or acoustic end-to-end latency. Production remains on the 10 ms contract until the full path can be changed and validated together.

The displayed latency is a partial path estimate, not calibrated capture-to-speaker latency. RTT/2 assumes approximate path symmetry; PC capture/encoding and final DAC/Bluetooth output delay are not fully measured.

UDP audio packets are not encrypted or authenticated. The control channel uses TLS and device authentication. Use a trusted Wi-Fi/LAN.

## Development builds

Open [Test Builds](https://github.com/Dreamboat-Q/Audio-Go/actions/workflows/test-builds.yml) and select the latest successful run to access the Windows x64 portable test folder and Android ARM64 debug APK. GitHub may require sign-in to download workflow artifacts. These are test builds, not public release installers.

## Documentation

| Document | Purpose |
| --- | --- |
| [Architecture](ARCHITECTURE.md) | Capture, transport, playback, packet format and component boundaries |
| [Contributing](CONTRIBUTING.md) | Toolchains, build commands and validation |
| [Development constraints](CLAUDE.md) | Product boundaries and engineering rules |
| [Project roadmap](docs/PROJECT_ROADMAP.md) | The 26 tracked work items and their acceptance criteria |
| [Project memory](PROJECT_MEMORY/START_HERE.md) | Recovery entry point and current engineering handoff |
| [Third-party notices](THIRD_PARTY_NOTICES.md) | Dependency licenses and attribution |

## License

[GPL-3.0-or-later](LICENSE). Third-party dependencies and notices are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
