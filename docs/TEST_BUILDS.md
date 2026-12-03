# Test build artifacts

The `Test Builds` workflow runs when `work/audio-go-integration` is updated and can also be started manually from GitHub Actions.

## Windows desktop

Download and extract the `Audio-Go-Windows-x64-test` artifact. Keep these files together:

- `gemacast-pc.exe`
- `adb.exe`
- `AdbWinApi.dll`
- `AdbWinUsbApi.dll`

Run `gemacast-pc.exe`. This is a portable test build, not an installer. The artifact is built for Windows x64.

## Android

Download the `Audio-Go-Android-arm64-debug-test` artifact and install its APK on an arm64 Android device. It is a debug-signed test APK, not a Play Store release. Android may require the user to allow installation from the chosen file manager/browser.

## Microphone test prerequisites

- Install VB-Audio Virtual Cable separately on Windows.
- In Audio-Go, choose the cable's **CABLE Input** as the phone-microphone output destination.
- Permit TCP port 17878 only on the trusted private LAN profile. Do not expose it to the public internet; reverse-mic authentication is not implemented yet.

## Acceptance boundary

CI and artifact creation prove that the code builds; they do not prove that the audio path works on a particular machine or phone. The following still need real-device checks: Windows master/per-app volume response, keepalive audibility during silence, Android background playback, phone-mic routing and reconnect, OEM noise-suppression behavior, and measured listening latency.
