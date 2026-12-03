package com.apir.gemacast

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.util.Log
import androidx.core.content.ContextCompat
import java.io.OutputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.abs
import kotlin.math.log10
import kotlin.math.sqrt

/**
 * Captures the phone microphone as 48 kHz mono PCM16 and sends fixed 20 ms
 * frames to the paired PC. The PC renders these frames into the VB-Cable input.
 */
internal class MicrophoneCapture(
    private val context: Context,
    private val host: String,
    private val port: Int,
    private val onError: (String) -> Unit,
    private val onLevel: (Float, Float) -> Unit,
) {
    companion object {
        private const val TAG = "GemaCastMic"
        private const val SAMPLE_RATE = 48_000
        private const val FRAME_SAMPLES = 960
        private const val FRAME_BYTES = FRAME_SAMPLES * 2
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
        try {
            val minBuffer = AudioRecord.getMinBufferSize(
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
            )
            check(minBuffer > 0) { "AudioRecord rejected the 48 kHz mono PCM16 format: $minBuffer" }

            val audioRecord = AudioRecord(
                MediaRecorder.AudioSource.MIC,
                SAMPLE_RATE,
                AudioFormat.CHANNEL_IN_MONO,
                AudioFormat.ENCODING_PCM_16BIT,
                maxOf(minBuffer * 2, FRAME_BYTES * 4),
            )
            recorder = audioRecord
            check(audioRecord.state == AudioRecord.STATE_INITIALIZED) {
                "Android could not initialize the microphone recorder"
            }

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

            while (running.get()) {
                val read = audioRecord.read(frame, filled, FRAME_SAMPLES - filled, AudioRecord.READ_BLOCKING)
                if (read < 0) throw IllegalStateException("AudioRecord.read failed: $read")
                if (read == 0) continue
                filled += read
                if (filled < FRAME_SAMPLES) continue

                var peak = 0.0
                var sumSquares = 0.0
                for (index in frame.indices) {
                    val sample = frame[index].toInt()
                    val magnitude = abs(sample).toDouble() / 32768.0
                    peak = maxOf(peak, magnitude)
                    sumSquares += magnitude * magnitude
                    val value = sample.toShort().toInt()
                    bytes[index * 2] = (value and 0xff).toByte()
                    bytes[index * 2 + 1] = ((value ushr 8) and 0xff).toByte()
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
            try { socket?.close() } catch (_: Exception) {}
            socket = null
            output = null
        }
    }
}
