package com.simple.office

import android.content.Context
import com.google.android.play.core.appupdate.AppUpdateManager
import com.google.android.play.core.appupdate.AppUpdateManagerFactory

fun updateManager(context: Context): AppUpdateManager = AppUpdateManagerFactory.create(context)
