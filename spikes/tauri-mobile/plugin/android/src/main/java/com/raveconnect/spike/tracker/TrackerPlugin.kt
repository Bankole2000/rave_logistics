package com.raveconnect.spike.tracker

import android.Manifest
import android.app.Activity
import android.content.Intent
import androidx.core.content.ContextCompat
import app.tauri.PermissionState
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.Permission
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class StartArgs {
    var url: String = ""
    var device: String = "android"
    var intervalSeconds: Int = 10
}

/**
 * Starts and stops [TrackerService]. Permissions: `location` (fine and coarse) and, on
 * Android 13+, `notifications` (the foreground service's notification and push).
 * `requestPermissions` and `checkPermissions` come from [Plugin].
 */
@TauriPlugin(
    permissions = [
        Permission(
            strings = [Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION],
            alias = "location",
        ),
        Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = "notifications"),
    ],
)
class TrackerPlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun start(invoke: Invoke) {
        val args = invoke.parseArgs(StartArgs::class.java)
        if (args.url.isBlank()) {
            invoke.reject("url is required (the receiver, e.g. http://192.168.1.10:18090)")
            return
        }
        if (getPermissionState("location") != PermissionState.GRANTED) {
            invoke.reject("location permission is not granted; call requestPermissions first")
            return
        }
        val intent = Intent(activity, TrackerService::class.java)
            .putExtra(TrackerService.EXTRA_URL, args.url.trimEnd('/'))
            .putExtra(TrackerService.EXTRA_DEVICE, args.device)
            .putExtra(TrackerService.EXTRA_INTERVAL, args.intervalSeconds.coerceAtLeast(1))
        ContextCompat.startForegroundService(activity, intent)
        invoke.resolve(TrackerService.status())
    }

    @Command
    fun stop(invoke: Invoke) {
        activity.stopService(Intent(activity, TrackerService::class.java))
        invoke.resolve(TrackerService.status())
    }

    @Command
    fun status(invoke: Invoke) {
        invoke.resolve(TrackerService.status())
    }
}

internal fun JSObject.putNullable(key: String, value: Any?): JSObject {
    put(key, value ?: org.json.JSONObject.NULL)
    return this
}
