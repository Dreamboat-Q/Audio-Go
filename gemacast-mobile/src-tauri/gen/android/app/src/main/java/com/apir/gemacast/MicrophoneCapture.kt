package com.apir.gemacast

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.media.audiofx.AcousticEchoCanceler
import android.media.audiofx.AutomaticGainControl
import android.media.audiofx.NoiseSuppressor
import android.util.Log
import androidx.core.content.ContextCompat
import java.io.OutputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.pow
import kotlin.math.sqrt

internal data class MicrophoneConfig(
    val gainDb: Float = 0f,
    val limiter: Boolean = true,
    val noiseSuppression: Boolean = true,
    val agc: Boolean = false,
    val aec: Boolean = false,
    val inputSource: String = "MIC",
)

internal data class MicrophoneEffectsState(
    val noiseSuppression: Boolean,
    val agc: Boolean,
    val aec: Boolean,
)

/**
 * Captures the phone microphone as 48 kHz mono PCM16 and sends fixed 20 ms
 * frames to the paired PC. Platform audio effects are optional and device-dependent.
 */
internal class MicrophoneCapture(
    private val context: Context,
    private val host: String,
    private val port: Int,
    private val config: MicrophoneConfig,
    private val onError: (String) -> Unit,
    private val onLevel: (Float, Float) -> Unit,
    private val onEffects: (MicrophoneEffectsState) -> Unit,
    private val onConnectionState: (Boolean) -> Unit,
) {
    companion object {
        private const val TAG = "GemaCastMic"
        private const val SAMPLE_RATE = 48_000
        private const val FRAME_SAMPLES = 960
        private const val FRAME_BYTES = FRAME_SAMPLES * 2
    }

    private val running = AtomicBoolean(false)
    @Volatile private var worker: Thread? = null
    @Volatile private var socket: Socket? = null
    @Volatile private var output: OutputStream? = null
    @Volatile private var recorder: AudioRecord? = null

    val isRunning: Boolean get() = running.get()

    fun start() {
        if (!running.compareAndSet(false, true)) return
        if (ContextCompat.checkSelfPermission(context, Manifest.permission.RECORD_AUDIO) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            running.set(false)
            onError("Microphone permission has not been granted")
            return
        }

        worker = Thread(::captureLoop, "GemaCast-Microphone").apply {
            priority = Thread.MAX_PRIORITY
            start()
        }
    }

    fun stop() {
        running.set(false)
        // Closing the socket also cancels a connect() that is still in progress.
        try { socket?.close() } catch (_: Exception) {}
        // AudioRecord.stop() unblocks a pending READ_BLOCKING call on supported devices.
        try { recorder?.stop() } catch (_: IllegalStateException) {}
        worker?.interrupt()
        worker = null
    }

    private fun captureLoop() {
        android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_AUDIO)
        var localRecorder: AudioRecord? = null
        var noiseSuppressor: NoiseSuppressor? = null
        var automaticGainControl: AutomaticGainControl? = null
        var echoCanceler: AcousticEchoCanceler? = null
        try {
            val minBuffer = AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            check(minBuffer > 0) { "AudioRecord rejected the 48 kHz mono PCM16 format: $minBuffer" }

            val audioRecord = AudioRecord(
                audioSource(config.inputSource),
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                maxOf(minBuffer * 2, FRAME_BYTES * 4),
            )
            localRecorder = audioRecord
            recorder = audioRecord
            if (!running.get()) return
            check(audioRecord.state == AudioRecord.STATE_INITIALIZED) {
                "Android could not initialize the microphone recorder"
            }

            if (config.noiseSuppression && NoiseSuppressor.isAvailable()) {
                noiseSuppressor = runCatching {
                    NoiseSuppressor.create(audioRecord.audioSessionId)?.also { it.enabled = true }
                }.onFailure { Log.w(TAG, "Noise suppression unavailable", it) }.getOrNull()
            }
            if (config.agc && AutomaticGainControl.isAvailable()) {
                automaticGainControl = runCatching {
                    AutomaticGainControl.create(audioRecord.audioSessionId)?.also { it.enabled = true }
                }.onFailure { Log.w(TAG, "Automatic gain control unavailable", it) }.getOrNull()
            }
            if (config.aec && AcousticEchoCanceler.isAvailable()) {
                echoCanceler = runCatching {
                    AcousticEchoCanceler.create(audioRecord.audioSessionId)?.also { it.enabled = true }
                }.onFailure { Log.w(TAG, "Acoustic echo cancellation unavailable", it) }.getOrNull()
            }
            onEffects(
                MicrophoneEffectsState(
                    noiseSuppression = noiseSuppressor != null,
                    agc = automaticGainControl != null,
                    aec = echoCanceler != null,
                )
            )

            if (!running.get()) return

            audioRecord.startRecording()
            val frame = ShortArray(FRAME_SAMPLES)
            val bytes = ByteArray(FRAME_BYTES)
            var limiterGain = 1.0

            while (running.get()) {
                val connected = Socket()
                socket = connected
                try {
                    connected.tcpNoDelay = true
                    connected.keepAlive = true
                    // Publish before connect so stop() can close the socket during the timeout.
                    connected.connect(InetSocketAddress(host, port), 5_000)
                    if (!running.get()) break
                    output = connected.getOutputStream()
                    onConnectionState(true)
                    // Discard audio accumulated while the TCP link was down so a
                    // reconnect never replays stale microphone speech.
                    while (running.get()) {
                        val discarded = audioRecord.read(
                            frame,
                            0,
                            frame.size,
                            AudioRecord.READ_NON_BLOCKING,
                        )
                        if (discarded <= 0) break
                    }
                } catch (error: java.io.IOException) {
                    if (running.get()) {
                        onConnectionState(false)
                        Log.w(TAG, "Microphone transport disconnected; retrying", error)
                    }
                    try {
                        connected.close()
                    } catch (_: Exception) {
                        // The connection may already have been closed by stop().
                    }
                    if (socket === connected) socket = null
                    output = null
                    if (running.get()) Thread.sleep(1_000)
                    continue
                }

                var filled = 0
                while (running.get() && !connected.isClosed) {
                    val read = audioRecord.read(
                        frame,
                        filled,
                        FRAME_SAMPLES - filled,
                        AudioRecord.READ_BLOCKING,
                    )
                    if (read < 0) {
                        if (running.get()) throw IllegalStateException("AudioRecord.read failed: $read")
                        break
                    }
                    if (read == 0) continue
                    filled += read
                    if (filled < FRAME_SAMPLES) continue

                    var inputPeak = 0.0
                    val gainLinear = 10.0.pow(config.gainDb.toDouble() / 20.0)
                    for (sample in frame) {
                        inputPeak = maxOf(
                            inputPeak,
                            abs(sample.toDouble()) / 32768.0 * gainLinear,
                        )
                    }

                    limiterGain = MicrophoneDsp.processFrame(
                        frame,
                        config.gainDb,
                        config.limiter,
                        limiterGain,
                    )

                    var sumSquares = 0.0
                    for (index in frame.indices) {
                        val processed = frame[index].toInt()
                        val magnitude = abs(processed.toDouble()) / 32768.0
                        sumSquares += magnitude * magnitude
                        bytes[index * 2] = (processed and 0xff).toByte()
                        bytes[index * 2 + 1] = ((processed ushr 8) and 0xff).toByte()
                    }

                    val rms = sqrt(sumSquares / FRAME_SAMPLES)
                    val peakDb = if (inputPeak > 0.0) (20.0 * log10(inputPeak)).toFloat() else -96f
                    val rmsDb = if (rms > 0.0) (20.0 * log10(rms)).toFloat() else -96f
                    onLevel(peakDb, rmsDb)

                    try {
                        output?.write(bytes)
                        output?.flush()
                    } catch (error: java.io.IOException) {
                        if (running.get()) onConnectionState(false)
                        Log.w(TAG, "Microphone transport write failed; reconnecting", error)
                        break
                    }
                    filled = 0
                }

                output = null
                if (socket === connected) socket = null
                try {
                    connected.close()
                } catch (_: Exception) {
                    // The peer may have already closed the connection.
                }
                if (running.get()) Thread.sleep(1_000)
            }
        } catch (error: Exception) {
            if (running.get()) {
                Log.e(TAG, "Microphone capture stopped", error)
                onError(error.message ?: "Microphone capture failed")
            }
        } finally {
            running.set(false)
            try { localRecorder?.stop() } catch (_: Exception) {}
            try { localRecorder?.release() } catch (_: Exception) {}
            if (recorder === localRecorder) recorder = null
            try { noiseSuppressor?.release() } catch (_: Exception) {}
            try { automaticGainControl?.release() } catch (_: Exception) {}
            try { echoCanceler?.release() } catch (_: Exception) {}
            try { socket?.close() } catch (_: Exception) {}
            socket = null
            output = null
        }
    }

    private fun audioSource(name: String): Int = when (name) {
        "VOICE_COMMUNICATION" -> MediaRecorder.AudioSource.VOICE_COMMUNICATION
        "VOICE_RECOGNITION" -> MediaRecorder.AudioSource.VOICE_RECOGNITION
        "CAMCORDER" -> MediaRecorder.AudioSource.CAMCORDER
        "UNPROCESSED" -> MediaRecorder.AudioSource.UNPROCESSED
        else -> MediaRecorder.AudioSource.MIC
    }
}
