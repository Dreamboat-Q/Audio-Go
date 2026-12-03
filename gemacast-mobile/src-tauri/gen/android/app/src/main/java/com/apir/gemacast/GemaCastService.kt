package com.apir.gemacast

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import android.os.Binder
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import android.support.v4.media.MediaMetadataCompat
import android.support.v4.media.session.MediaSessionCompat
import android.support.v4.media.session.PlaybackStateCompat
import androidx.core.app.NotificationCompat
import androidx.media.app.NotificationCompat.MediaStyle

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import android.content.Context
import android.net.wifi.WifiManager

class GemaCastService : Service() {
    companion object {
        const val CHANNEL_ID = "GemaCastChannel"
        const val NOTIFICATION_ID = 1
        @Volatile
        var isRunning = false
            private set
        @Volatile var microphoneActive = false
            private set
        @Volatile var microphonePeakDb = -96f
            private set
        @Volatile var microphoneRmsDb = -96f
            private set
        @Volatile var microphoneError: String? = null
            private set
        @Volatile var microphoneNoiseSuppression = false
            private set
        @Volatile var microphoneAgc = false
            private set
        @Volatile var microphoneAec = false
            private set
    }

    inner class LocalBinder : Binder() {
        fun getService(): GemaCastService = this@GemaCastService
    }

    private val binder = LocalBinder()

    // Null between streams. `stopStreaming()` releases the session outright rather
    // than merely deactivating it, because `MainActivity` binds with
    // BIND_AUTO_CREATE and Android does not destroy a started+bound service on
    // `stopSelf()` — so `onDestroy()` (the old release site) never runs while the
    // app is in the foreground, and the panel kept rendering a dead session.
    // A released MediaSessionCompat cannot be reactivated, so each stream gets a
    // fresh one via `ensureMediaSession()`; null is the "no session held" guard.
    private var mediaSession: MediaSessionCompat? = null
    private lateinit var audioManager: AudioManager
    private var audioFocusRequest: AudioFocusRequest? = null
    private var wakeLock: PowerManager.WakeLock? = null
    private var highPerfWifiLock: WifiManager.WifiLock? = null
    private var lowLatencyWifiLock: WifiManager.WifiLock? = null
    private val scope = CoroutineScope(Dispatchers.IO)

    private var isPlayingState = true
    private var microphoneCapture: MicrophoneCapture? = null

    override fun onCreate() {
        super.onCreate()
        audioManager = getSystemService(AUDIO_SERVICE) as AudioManager
        createNotificationChannel()
    }

    // Creates the media session if this service is not currently holding one.
    // Idempotent — the START branch may arrive repeatedly for one stream.
    private fun ensureMediaSession(): MediaSessionCompat {
        mediaSession?.let { return it }
        val session = MediaSessionCompat(this, "GemaCastSession").apply {
            setCallback(object : MediaSessionCompat.Callback() {
                override fun onPlay() {
                    sendUdpCommand("RESUME")
                }

                override fun onPause() {
                    sendUdpCommand("STOP_STREAM")
                }

                override fun onStop() {
                    sendUdpCommand("DISCONNECT")
                }
            })
        }
        mediaSession = session
        return session
    }

    // Releases the session and drops it from the system's MediaSessionManager.
    // Null-guarded, so the `stopStreaming()` → `onDestroy()` double-release path
    // is a no-op on the second call.
    private fun releaseMediaSession() {
        val session = mediaSession ?: return
        mediaSession = null
        session.isActive = false
        // Clear the text the panel draws, and disarm the transport controls so a
        // stale panel cannot fire RESUME into a torn-down session.
        session.setMetadata(null)
        session.setCallback(null)
        session.release()
    }

    private fun updatePlaybackState(playing: Boolean) {
        // No session means no stream: nothing to render, nothing to update.
        val session = mediaSession ?: return
        isPlayingState = playing
        val state = if (playing) PlaybackStateCompat.STATE_PLAYING else PlaybackStateCompat.STATE_PAUSED
        session.setPlaybackState(
            PlaybackStateCompat.Builder()
                // 0f playback speed tells the system the seekbar shouldn't progress
                .setState(state, PlaybackStateCompat.PLAYBACK_POSITION_UNKNOWN, 0f)
                .setActions(
                    PlaybackStateCompat.ACTION_PLAY or
                    PlaybackStateCompat.ACTION_PAUSE or
                    PlaybackStateCompat.ACTION_PLAY_PAUSE or
                    PlaybackStateCompat.ACTION_STOP
                )
                .build()
        )
        // explicitly clearing duration and providing title/artist
        // to encourage the lockscreen to treat it as a live radio broadcast
        session.setMetadata(
            MediaMetadataCompat.Builder()
                .putString(MediaMetadataCompat.METADATA_KEY_TITLE, "Streaming audio from PC…")
                .putString(MediaMetadataCompat.METADATA_KEY_ARTIST, "Gemacast Live")
                .putLong(MediaMetadataCompat.METADATA_KEY_DURATION, -1L)
                .build()
        )
        if (isRunning) {
            buildAndShowNotification()
        }
    }

    private fun acquireWakeLock() {
        if (wakeLock?.isHeld != true) {
            val pm = getSystemService(POWER_SERVICE) as PowerManager
            wakeLock = pm.newWakeLock(
                PowerManager.PARTIAL_WAKE_LOCK,
                "GemaCast::StreamingWakeLock"
            ).also {
                // A fixed four-hour timeout silently breaks longer background sessions.
                // This service owns the lock and releases it in stopStreaming() / onDestroy().
                it.acquire()
            }
        }

        val wifiManager = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            if (lowLatencyWifiLock?.isHeld != true) {
                lowLatencyWifiLock = wifiManager.createWifiLock(WifiManager.WIFI_MODE_FULL_LOW_LATENCY, "GemaCast::StreamingLowLatencyWifiLock").also {
                    it.acquire()
                }
            }
        } else {
            @Suppress("DEPRECATION")
            if (highPerfWifiLock?.isHeld != true) {
                highPerfWifiLock = wifiManager.createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "GemaCast::StreamingHighPerfWifiLock").also {
                    it.acquire()
                }
            }
        }
    }

    private fun releasePlaybackLocks() {
        wakeLock?.let { if (it.isHeld) it.release() }
        wakeLock = null
        highPerfWifiLock?.let { if (it.isHeld) it.release() }
        highPerfWifiLock = null
        lowLatencyWifiLock?.let { if (it.isHeld) it.release() }
        lowLatencyWifiLock = null        releasePlaybackLocks()        releasePlaybackLocks()
        releaseMediaSession()
        scope.cancel()
    }
}
