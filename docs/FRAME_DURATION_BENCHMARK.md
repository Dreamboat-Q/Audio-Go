# Opus frame-duration benchmark

Run on a Windows development machine or the Windows GitHub test-build runner:

```powershell
cargo run --release -p gemacast-core --example opus_frame_bench
```

The example uses the production encoder configuration (48 kHz stereo, current target bitrate, LowDelay application, complexity 5 and Music signal). It compares legal Opus frame durations of 2.5, 5, 10 and 20 ms using the same deterministic stereo signal, with one second of warm-up and five four-second measurement trials per duration.

It reports packets per second, p50/p95 encode call time, mean and maximum Opus payload size, estimated Opus payload bitrate, estimated IPv4/UDP bitrate including the 9-byte Audio-Go packet header, and encoder time as a percentage of one CPU core.

The network estimate includes 28 bytes of IPv4+UDP headers; it excludes Wi-Fi MAC/security overhead, retransmissions and contention. The benchmark is codec-only: it does not measure capture callback buffering, the packet pacer, jitter-buffer residence, decode cost or acoustic end-to-end latency.

**No production frame-size change is made by this benchmark.** The current capture frame, send pacer, packet-loss/PLC sequence accounting, PCM chunk reassembly and decoder buffer all use a fixed 10 ms frame unit. Any future production change requires a separate end-to-end compatibility design and receiver-side tests, not just an Opus encoder comparison.
