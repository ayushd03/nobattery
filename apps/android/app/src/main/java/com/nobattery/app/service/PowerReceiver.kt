package com.nobattery.app.service

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class PowerReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            Intent.ACTION_BOOT_COMPLETED -> MonitorController.onBoot(context)
            Intent.ACTION_MY_PACKAGE_REPLACED -> MonitorController.onPackageReplaced(context)
            Intent.ACTION_POWER_CONNECTED,
            Intent.ACTION_POWER_DISCONNECTED,
            -> MonitorController.sync(context)
        }
    }
}
