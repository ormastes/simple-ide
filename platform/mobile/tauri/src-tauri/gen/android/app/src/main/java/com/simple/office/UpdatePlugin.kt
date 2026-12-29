package com.simple.office

import android.app.Activity
import android.os.Process
import android.os.SystemClock
import android.provider.Settings
import androidx.core.content.pm.PackageInfoCompat
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import com.google.android.play.core.appupdate.AppUpdateManager
import com.google.android.play.core.appupdate.AppUpdateOptions
import com.google.android.play.core.install.InstallStateUpdatedListener
import com.google.android.play.core.install.model.AppUpdateType
import com.google.android.play.core.install.model.InstallStatus
import com.google.android.play.core.install.model.UpdateAvailability

/**
 * Asks Google Play about updates and starts Play's own flow. Whether anything
 * is shown is decided by the engine (src/office/pocket/store_update.spl).
 * Nothing here runs before the page asks, which it does after its first screen.
 */
@TauriPlugin
class UpdatePlugin(private val activity: Activity) : Plugin(activity) {
  private val play: AppUpdateManager by lazy { updateManager(activity.applicationContext) }
  private val flexible = AppUpdateOptions.defaultOptions(AppUpdateType.FLEXIBLE)
  private var waiting: InstallStateUpdatedListener? = null

  private fun text(value: String) = JSObject().apply { put("value", value) }

  /** build, session, session start, boot, boot start; a session is one process. */
  @Command
  fun facts(invoke: Invoke) {
    val build = PackageInfoCompat.getLongVersionCode(activity.packageManager.getPackageInfo(activity.packageName, 0))
    val bootStart = System.currentTimeMillis() - SystemClock.elapsedRealtime()
    val started = Process.getStartElapsedRealtime()
    val boot = Settings.Global.getInt(activity.contentResolver, Settings.Global.BOOT_COUNT, 0)
    val bootId = if (boot > 0) "boot$boot" else ""
    invoke.resolve(text("$build,$boot-$started-${Process.myPid()},${bootStart + started},$bootId,$bootStart"))
  }

  /** The newer build number, "0" for none, or "downloaded" when one waits for a restart. */
  @Command
  fun check(invoke: Invoke) {
    play.appUpdateInfo
      .addOnSuccessListener { info ->
        val offered = info.updateAvailability() == UpdateAvailability.UPDATE_AVAILABLE && info.isUpdateTypeAllowed(flexible)
        invoke.resolve(text(when {
          info.installStatus() == InstallStatus.DOWNLOADED -> "downloaded"
          offered -> info.availableVersionCode().toString()
          else -> "0"
        }))
      }
      // Not installed by Play, no Play Store, no account, offline: all silent.
      .addOnFailureListener { invoke.resolve(text("")) }
  }

  /** Play's dialog and download. Answers "downloaded", or "" when the person or Play stopped it. */
  @Command
  fun start(invoke: Invoke) {
    stopWaiting()
    var open = true
    fun answer(value: String) {
      if (!open) return
      open = false
      stopWaiting()
      invoke.resolve(text(value))
    }
    play.appUpdateInfo
      .addOnFailureListener { answer("") }
      .addOnSuccessListener { info ->
        if (info.installStatus() == InstallStatus.DOWNLOADED) return@addOnSuccessListener answer("downloaded")
        if (info.updateAvailability() != UpdateAvailability.UPDATE_AVAILABLE || !info.isUpdateTypeAllowed(flexible)) {
          return@addOnSuccessListener answer("")
        }
        val listener = InstallStateUpdatedListener { state ->
          when (state.installStatus()) {
            InstallStatus.DOWNLOADED -> answer("downloaded")
            InstallStatus.CANCELED, InstallStatus.FAILED -> answer("")
          }
        }
        waiting = listener
        play.registerListener(listener)
        play.startUpdateFlow(info, invoke.activity ?: activity, flexible)
          .addOnSuccessListener { result -> if (result != Activity.RESULT_OK) answer("") }
          .addOnFailureListener { answer("") }
      }
  }

  /** Installs the downloaded update; Play restarts the app. */
  @Command
  fun restart(invoke: Invoke) {
    play.completeUpdate()
      .addOnSuccessListener { invoke.resolve(text("")) }
      .addOnFailureListener { invoke.reject("The update could not be installed. Try again from Google Play.") }
  }

  private fun stopWaiting() {
    waiting?.let { play.unregisterListener(it) }
    waiting = null
  }
}
