<div align="center">

# <img src="assets/logo_transparent.svg" height="56" alt="Gemacast logo" valign="middle" /> Gemacast

[![Release](https://img.shields.io/github/v/release/apirJS/gemacast?label=release)](https://github.com/apirJS/gemacast/releases/latest)
[![License](https://img.shields.io/github/license/apirJS/gemacast)](LICENSE)

PC-to-Android audio streaming over wireless Wi-Fi and local networks.

[Download](https://github.com/apirJS/gemacast/releases/latest) ·
[Architecture](ARCHITECTURE.md) · [Contributing](CONTRIBUTING.md) ·
[Changelog](CHANGELOG.md)

</div>

The Windows desktop tray application captures system or per-application audio. Each
connected phone has independent source, bitrate, and playback-buffer settings.
Phones selecting the same source share capture, with separate encoders.

## Supported platforms

| Platform | Audio implementation |
| --- | --- |
| Windows 10+ | WASAPI desktop and per-application capture; CPAL desktop fallback |
| Android 8.0+ (API 26) | Native playback through Oboe |

## Installation

Packages are available on the [release page](https://github.com/apirJS/gemacast/releases/latest).

| Platform | Package |
| --- | --- |
| Windows | `.msi` installer or `.zip` archive |
| Android ARM64 | `gemacast-mobile.apk` |
| Android, multiple architectures | `gemacast-mobile-universal.apk` |

The Windows MSI installs the required firewall exceptions. No USB debugging,
ADB runtime, tethering cable, or daily physical connection is required.

## Connection

1. Start the PC tray application and the Android application.
2. Connect both devices to the same reachable Wi-Fi/LAN, or connect the PC to the phone's Wi-Fi hotspot.
3. Select the PC on the phone. During initial pairing, compare the six-digit code on both devices and approve.
4. Select desktop or application audio and start playback. The app reconnects over the wireless LAN; no daily cable insertion, manual ADB startup, or repeated pairing is part of the workflow.

**Supported phone-to-PC transport: Wi-Fi/LAN only.** Wi-Fi hotspot is supported because the actual connection remains wireless. USB data cable, USB tether/RNDIS, ADB-over-USB, and wired phone-to-PC Ethernet are not supported. No alternate wireless transport is exposed unless it can be configured once and reconnect unattended, and is explicitly approved.

LAN discovery can be blocked by client isolation, guest networks, VPN routing,
or firewall rules. If automatic discovery is unavailable, use the optional manual IP entry to reach the same Wi-Fi/LAN peer.

## Audio

All sources are converted to 48 kHz stereo. Each 10 ms frame contains 480 samples
per channel, or 960 interleaved samples.

| Format | Encoding | Audio payload rate |
| --- | --- | --- |
| Opus | LowDelay/CELT | 6–512 kbit/s |
| PCM | Native-endian `f32` stereo | 3.072 Mbit/s, excluding transport overhead |

Playback provides adaptive and fixed jitter-buffer presets, gain control,
optional PC-volume matching, and automatic reconnection. Each phone buffers
independently; playback is not synchronized across phones.

The displayed RTT and buffer depth do not measure capture-to-speaker latency.
Capture, encoding, network transport, decoding, and output buffers also
contribute to that delay.

## Authentication and privacy

- Control uses TLS and P-256 device authentication. Pairing compares a six-digit
  code; approved PC identities are stored on the phone.
- Session tokens are memory-only and rotate on connection. A changed PC
  certificate requires forgetting its stored identity before pairing again.
- UDP audio is neither encrypted nor authenticated. LAN streaming therefore
  requires a trusted network.
- An authenticated phone can request the PC process list to select an audio source.

## Network ports

| Port | Protocol | Use |
| --- | --- | --- |
| 23555 | UDP | LAN discovery and probes |
| 23556 | UDP | Audio received by the phone |
| 23559 | TCP | HTTPS/WSS control received by the PC |

The PC sends audio from an ephemeral UDP port. The phone returns heartbeat and
RTT traffic to that sender port. Firewalls must allow the audio flow and replies.
The control channel uses the same Wi-Fi/LAN path; no separate cable or ADB port
forwarding is used.

## Interface

<div align="center">
  <img src="assets/mobile-stream-demo.gif" alt="Android audio playback over Wi-Fi" height="400" />
</div>

<details>
<summary>Application selection, settings, and desktop tray</summary>
<br />
<img src="assets/stream-choose-process-audio-demo.jpeg" alt="Application audio selection" height="400" />
<img src="assets/setting-panel-1.jpeg" alt="Mobile settings" height="400" />
<img src="assets/setting-panel-2.jpeg" alt="Additional mobile settings" height="400" />
<img src="assets/pc-system-tray.png" alt="Desktop tray menu" width="720" />
</details>

## Documentation

| Document | Content |
| --- | --- |
| [Architecture](ARCHITECTURE.md) | Components, session lifecycle, transport, and packet formats |
| [Contributing](CONTRIBUTING.md) | Setup, builds, checks, diagnostics, and issue/PR contents |
| [Development constraints](CLAUDE.md) | Repository-specific coding constraints |
| [Website](web/README.md) | Vue source map and commands |
| [Containers](docker/README.md) | Android check environment |

## License

[GPL-3.0-or-later](LICENSE). Third-party dependencies are listed in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
