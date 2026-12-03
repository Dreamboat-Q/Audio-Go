# Phone microphone to Windows

Audio-Go can send the Android phone's built-in microphone to a Windows application through a virtual audio cable.

## Windows prerequisite

Install **VB-Audio Virtual Cable** from the vendor's official page:

https://vb-audio.com/Cable/

After installation, configure the virtual cable playback endpoint:

- Playback device: **CABLE Input (VB-Audio Virtual Cable)**
- Default format: **48,000 Hz, 2 channel**
- Recording device exposed to applications: **CABLE Output (VB-Audio Virtual Cable)**

In Discord, games, meeting software, or other Windows applications, select **CABLE Output** as the microphone/input device. Audio-Go renders the received phone microphone signal into **CABLE Input**.

Audio-Go does not install or bundle the third-party virtual audio driver. The driver has its own installer, signing, and licensing terms.

## Start and stop

1. Start Audio-Go on Windows.
2. Connect the Android app to that PC over the local network.
3. In the Android connection screen, tap **Start mic** and grant Android's microphone permission.
4. Select **CABLE Output** as the microphone in the Windows application.
5. Tap **Stop mic** when finished.

The PC listens for the reverse microphone stream on TCP port **17878**. If Windows Firewall asks whether Audio-Go may accept connections on a private network, allow it for the trusted local network. Do not expose this port to public networks.

## Audio format and queue policy

- Capture: 48 kHz, mono, PCM16.
- Frame duration: 20 ms (960 samples).
- Transport: TCP with `TCP_NODELAY`, fixed-size 1,920-byte frames.
- Windows render: stereo, 48 kHz into CABLE Input.
- The output queue is bounded to approximately 60 ms. If the virtual device cannot consume audio quickly enough, newest frames are dropped rather than allowing latency to grow without limit.

## Current limitations

The first implementation provides microphone capture, transport, virtual-device routing, and peak/RMS level readout. It does not yet claim to provide software noise suppression, AGC, a limiter, or acoustic echo cancellation. Those are separate processing stages and will be added only with explicit bypass controls and latency/CPU measurements.
