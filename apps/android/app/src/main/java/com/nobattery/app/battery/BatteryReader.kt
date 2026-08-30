package com.nobattery.app.battery

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import com.nobattery.app.core.BatterySnapshot

object BatteryReader {
    fun sticky(context: Context): BatterySnapshot? {
        val intent =
            context.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED)) ?: return null
        return from(intent)
    }

    fun from(intent: Intent): BatterySnapshot {
        val status = intent.getIntExtra(BatteryManager.EXTRA_STATUS, BatteryManager.BATTERY_STATUS_UNKNOWN)
        val plugged = intent.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0)
        val present = intent.getBooleanExtra(BatteryManager.EXTRA_PRESENT, true)
        val level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
        val scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, 100).coerceAtLeast(1)
        val percent =
            if (level < 0) {
                0
            } else {
                ((level * 100) / scale).coerceIn(0, 100)
            }
        val isCharging =
            status == BatteryManager.BATTERY_STATUS_CHARGING ||
                status == BatteryManager.BATTERY_STATUS_FULL ||
                plugged != 0
        val onBattery = present && plugged == 0 && status != BatteryManager.BATTERY_STATUS_CHARGING
        return BatterySnapshot(
            percent = percent,
            onBattery = onBattery,
            isCharging = isCharging,
            present = present,
        )
    }
}
