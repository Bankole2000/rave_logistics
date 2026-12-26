package com.raveconnect.spike.tracker

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.location.Location
import android.os.BatteryManager
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import app.tauri.plugin.JSObject
import com.google.android.gms.location.LocationCallback
import com.google.android.gms.location.LocationRequest
import com.google.android.gms.location.LocationResult
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger

/**
 * TASK-005 spike: a foreground service of type `location`, so Android keeps delivering fused
 * location updates every `intervalSeconds` while the app is backgrounded or the screen is
 * locked. Each fix is posted to the receiver's `POST /position` from here, not from the
 * webview, which Android pauses in the background.
 */
class TrackerService : Service() {

    companion object {
        const val EXTRA_URL = "url"
        const val EXTRA_DEVICE = "device"
        const val EXTRA_INTERVAL = "intervalSeconds"
        private const val CHANNEL_ID = "tracker"
        private const val NOTIFICATION_ID = 1005
        private const val TAG = "TrackerSpike"

        @Volatile private var running = false
        private val sent = AtomicInteger(0)
        private val failed = AtomicInteger(0)
        @Volatile private var lastError: String? = null
        @Volatile private var lastSentAt: Long? = null

        fun status(): JSObject = JSObject()
            .put("running", running)
            .put("sent", sent.get())
            .put("failed", failed.get())
            .putNullable("lastError", lastError)
            .putNullable("lastSentAt", lastSentAt)
    }

    private val network = Executors.newSingleThreadExecutor()
    private val seq = AtomicInteger(0)
    private var url = ""
    private var device = "android"
    private var callback: LocationCallback? = null

    override fun onBind(intent: Intent?): IBinder? = null

    @SuppressLint("MissingPermission") // TrackerPlugin.start checks the location permission
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        url = intent?.getStringExtra(EXTRA_URL) ?: url
        device = intent?.getStringExtra(EXTRA_DEVICE) ?: device
        val intervalSeconds = intent?.getIntExtra(EXTRA_INTERVAL, 10) ?: 10

        ServiceCompat.startForeground(
            this, NOTIFICATION_ID, notification(intervalSeconds),
            ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION,
        )

        val client = LocationServices.getFusedLocationProviderClient(this)
        callback?.let { client.removeLocationUpdates(it) }
        val intervalMs = intervalSeconds * 1000L
        val request = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, intervalMs)
            .setMinUpdateIntervalMillis(intervalMs)
            .setMaxUpdateDelayMillis(intervalMs) // no batching: deliver each fix as it comes
            .setWaitForAccurateLocation(false)
            .build()
        val cb = object : LocationCallback() {
            override fun onLocationResult(result: LocationResult) {
                result.lastLocation?.let { post(it) }
            }
        }
        callback = cb
        client.requestLocationUpdates(request, cb, Looper.getMainLooper())
        running = true
        sent.set(0)
        failed.set(0)
        lastError = null
        Log.i(TAG, "tracking every ${intervalSeconds}s to $url as $device")
        return START_REDELIVER_INTENT
    }

    override fun onDestroy() {
        callback?.let { LocationServices.getFusedLocationProviderClient(this).removeLocationUpdates(it) }
        callback = null
        running = false
        network.shutdown()
        super.onDestroy()
    }

    private fun post(location: Location) {
        val body = JSONObject()
            .put("device", device)
            .put("platform", "android")
            .put("seq", seq.incrementAndGet())
            .put("lat", location.latitude)
            .put("lon", location.longitude)
            .put("accuracy", location.accuracy.toDouble())
            .put("fixTime", location.time)
            .put("sentAt", System.currentTimeMillis())
            .put("battery", battery())
            .toString()
        // Keep the CPU awake until the request finishes, also with the screen locked.
        val wake = (getSystemService(POWER_SERVICE) as PowerManager)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "$TAG:post")
        wake.acquire(15_000)
        network.execute {
            try {
                val conn = URL("$url/position").openConnection() as HttpURLConnection
                conn.requestMethod = "POST"
                conn.connectTimeout = 5_000
                conn.readTimeout = 5_000
                conn.doOutput = true
                conn.setRequestProperty("content-type", "application/json")
                conn.outputStream.use { it.write(body.toByteArray()) }
                val code = conn.responseCode
                conn.disconnect()
                if (code in 200..299) {
                    sent.incrementAndGet()
                    lastSentAt = System.currentTimeMillis()
                } else {
                    failed.incrementAndGet()
                    lastError = "receiver answered HTTP $code"
                }
            } catch (e: Exception) {
                failed.incrementAndGet()
                lastError = e.toString()
                Log.w(TAG, "post failed", e)
            } finally {
                if (wake.isHeld) wake.release()
            }
        }
    }

    private fun battery(): Int =
        (getSystemService(BATTERY_SERVICE) as BatteryManager)
            .getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)

    private fun notification(intervalSeconds: Int): Notification {
        val manager = getSystemService(NOTIFICATION_SERVICE) as NotificationManager
        manager.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, "Location spike", NotificationManager.IMPORTANCE_LOW),
        )
        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_menu_mylocation)
            .setContentTitle("Location spike running")
            .setContentText("Sending the position every ${intervalSeconds}s")
            .setOngoing(true)
            .build()
    }
}
