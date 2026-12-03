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
import kotlin.math.roundToInt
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
) {
    companion object {
        private const val TAG = "GemaCastMic"
        private const val SAMPLE_RATE = 48_000
        private const val FRAME_SAMPLES = 960
        private const val FRAME_BYTES = FRAME_SAMPLES * 2
        private const val LIMITER_CEILING = 0.98
    }

    private val running = AtomicBoolean(false)
    private var worker: Thread? = null
    @Volatile private var socket: Socket? = null
    @Volatile private var output: OutputStream? = null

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
        try { socket?.close() } catch (_: Exception) {}
        worker?.interrupt()
        worker = null
    }

    private fun captureLoop() {
        var recorder: AudioRecord? = null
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
            recorder = audioRecord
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

            val connected = Socket()
            connected.tcpNoDelay = true
            connected.keepAlive = true
            connected.connect(InetSocketAddress(host, port), 5_000)
            socket = connected
            output = connected.getOutputStream()

            audioRecord.startRecording()
            val frame = ShortArray(FRAME_SAMPLES)
            val bytes = ByteArray(FRAME_BYTES)
            var filled = 0
            var limiterGain = 1.0
            val inputGain = 10.0.pow(config.gainDb.coerceIn(-24f, 12f).toDouble() / 20.0)

            while (running.get()) {
                val read = audioRecord.read(frame, filled, FRAME_SAMPLES - filled, AudioRecord.READ_BLOCKING)
                if (read < 0) throw IllegalStateException("AudioRecord.read failed: $read")
                if (read == 0) continue
                filled += read
                if (filled < FRAME_SAMPLES) continue

                var inputPeak = 0.0
                for (sample in frame) {
                    inputPeak = maxOf(inputPeak, abs(sample.toDouble()) / 32768.0)
                }

                val targetLimiterGain = if (
                    config.limiter && inputPeak * inputGain > LIMITER_CEILING
                ) {
                    LIMITER_CEILING / (inputPeak * inputGain)
                } else {
                    1.0
                }
                limiterGain = if (targetLimiterGain < limiterGain) {
                    targetLimiterGain
                } else {
                    minOf(1.0, limiterGain + 0.08)
                }

                var peak = 0.0
                var sumSquares = 0.0
                for (index in frame.indices) {
                    val processed = (frame[index].toDouble() * inputGain * limiterGain)
                        .roundToInt()
                        .coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt())
                    frame[index] = processed.toShort()
                    val magnitude = abs(processed.toDouble()) / 32768.0
                    peak = maxOf(peak, magnitude)
                    sumSquares += magnitude * magnitude
                    bytes[index * 2] = (processed and 0xff).toByte()
                    bytes[index * 2 + 1] = ((processed ushr 8) and 0xff).toByte()
                }

                val rms = sqrt(sumSquares / FRAME_SAMPLES)
                val peakDb = if (peak > 0.0) (20.0 * log10(peak)).toFloat() else -96f
                val rmsDb = if (rms > 0.0) (20.0 * log10(rms)).toFloat() else -96f
                onLevel(peakDb, rmsDb)

                output?.write(bytes)
                output?.flush()
                filled = 0
            }
        } catch (error: Exception) {
            if (running.get()) {
                Log.e(TAG, "Microphone capture stopped", error)
                onError(error.message ?: "Microphone capture failed")
            }
        } finally {
            running.set(false)
            try { recorder?.stop() } catch (_: Exception) {}
            try { recorder?.release() } catch (_: Exception) {}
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
