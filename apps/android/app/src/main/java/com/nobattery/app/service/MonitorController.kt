package com.nobattery.app.service

import android.content.Context
import com.nobattery.app.battery.BatteryReader
import com.nobattery.app.core.AppConfig
import com.nobattery.app.core.TriggerEngine

object MonitorController {
    fun shouldRun(context: Context): Boolean {
        val config = AppConfig.load(context)
        if (config.paused) {
            return false
        }
        val snap = BatteryReader.sticky(context) ?: return true
        if (!snap.present) {
            return false
        }
        if (config.ignoreWhenCharging && (!snap.onBattery || snap.isCharging)) {
            return false
        }
        return true
    }

    fun sync(context: Context) {
        reconcileLatch(context)
        if (shouldRun(context)) {
            MonitorService.start(context)
        } else {
            MonitorService.stop(context)
        }
    }

    fun onBoot(context: Context) {
        val config = AppConfig.load(context)
        if (!config.startAtBoot) {
            return
        }
        sync(context)
    }

    fun onPackageReplaced(context: Context) {
        sync(context)
    }

    fun setPaused(context: Context, paused: Boolean) {
        val config = AppConfig.load(context)
        config.paused = paused
        if (!paused) {
            config.latched = false
        }
        config.save(context)
        if (paused) {
            MonitorService.startWith(context, MonitorService.ACTION_DISMISS)
        }
        sync(context)
    }

    fun reconcileLatch(context: Context) {
        val config = AppConfig.load(context)
        val snap = BatteryReader.sticky(context) ?: return
        val engine = TriggerEngine(config.trigger()).also { it.setLatched(config.latched) }
        engine.evaluate(snap)
        if (config.latched != engine.latched) {
            config.latched = engine.latched
            config.save(context)
        }
    }
}
