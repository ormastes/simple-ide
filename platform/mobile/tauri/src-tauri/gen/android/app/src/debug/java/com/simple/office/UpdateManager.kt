package com.simple.office

import android.app.Activity
import android.content.Context
import android.util.Log
import com.google.android.gms.tasks.Task
import com.google.android.play.core.appupdate.AppUpdateInfo
import com.google.android.play.core.appupdate.AppUpdateManager
import com.google.android.play.core.appupdate.AppUpdateManagerFactory
import com.google.android.play.core.appupdate.AppUpdateOptions
import com.google.android.play.core.appupdate.testing.FakeAppUpdateManager
import com.google.android.play.core.install.model.AppUpdateType

/**
 * Debug builds only: `adb shell setprop debug.simple.office.update <build>`
 * makes Google's fake Play offer that build (scripts/test-android-gui.shs).
 */
fun updateManager(context: Context): AppUpdateManager {
  val build = ProcessBuilder("getprop", "debug.simple.office.update").start().inputStream.bufferedReader().readText().trim().toIntOrNull()
  if (build == null || build <= 0) return AppUpdateManagerFactory.create(context)
  val fake = FakeAppUpdateManager(context).apply { setUpdateAvailable(build, AppUpdateType.FLEXIBLE) }
  return object : AppUpdateManager by fake {
    override fun startUpdateFlow(info: AppUpdateInfo, activity: Activity, options: AppUpdateOptions): Task<Int> =
      fake.startUpdateFlow(info, activity, options).also {
        fake.userAcceptsUpdate()
        fake.downloadStarts()
        fake.downloadCompletes()
      }

    override fun completeUpdate(): Task<Void> {
      Log.i("SimpleOffice", "fake Play installs build $build")
      return fake.completeUpdate()
    }
  }
}
