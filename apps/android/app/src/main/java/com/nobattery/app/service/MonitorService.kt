package com.nobattery.app.service

import android.app.Notification
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.service.quicksettings.TileService
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import com.nobattery.app.R
import com.nobattery.app.SettingsActivity
import com.nobattery.app.alert.AlarmPlayer
import com.nobattery.app.alert.AlertActivity
import com.nobattery.app.battery.BatteryReader
import com.nobattery.app.core.AppConfig
import com.nobattery.app.core.BatterySnapshot
import com.nobattery.app.core.TriggerEngine
import com.nobattery.app.core.TriggerEvent
import com.nobattery.app.tile.StatusTileService

class MonitorService : Service() {
    private val handler = Handler(Looper.getMainLooper())
    private val player = AlarmPlayer()
    private var engine: TriggerEngine? = null
    private var lastSnap: BatterySnapshot? = null
    private var alerting = false
    private var alertStartedAt = 0L
    private val receiver =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (intent.action != Intent.ACTION_BATTERY_CHANGED) {
                    return
                }
                onSnapshot(BatteryReader.from(intent))
            }
        }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        Notifications.ensureChannels(this)
        val config = AppConfig.load(this)
        engine = TriggerEngine(config.trigger()).also { it.setLatched(config.latched) }
        publishForeground(statusNotification(config, BatteryReader.sticky(this)))
        ContextCompat.registerReceiver(
            this,
            receiver,
            IntentFilter(Intent.ACTION_BATTERY_CHANGED),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        refreshTile()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_PAUSE -> {
                val config = AppConfig.load(this)
                config.paused = !config.paused
                if (config.paused) {
                    config.save(this)
                    stopAlert()
                    stopSelf()
                } else {
                    config.latched = false
                    config.save(this)
                    BatteryReader.sticky(this)?.let { onSnapshot(it) }
                }
            }
            ACTION_DISMISS -> stopAlert()
            ACTION_TEST -> {
                startAlert(AppConfig.load(this), test = true)
                return START_STICKY
            }
            else -> BatteryReader.sticky(this)?.let { onSnapshot(it) }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        unregisterReceiver(receiver)
        stopAlert()
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }

    private fun onSnapshot(snap: BatterySnapshot) {
        lastSnap = snap
        val config = AppConfig.load(this)
        val eng = engine ?: TriggerEngine(config.trigger()).also { engine = it }
        eng.setConfig(config.trigger())
        val event = eng.evaluate(snap)
        config.latched = eng.latched
        config.save(this)
        when (event) {
            TriggerEvent.None -> {}
            TriggerEvent.CrossedBelow -> {
                if (!config.paused) {
                    startAlert(config, test = false)
                }
            }
            TriggerEvent.Recovered -> stopAlert()
        }
        publishForeground(statusNotification(config, snap))
        refreshTile()
        if (!alerting && config.ignoreWhenCharging && (!snap.onBattery || snap.isCharging)) {
            stopSelf()
        }
    }

    private fun startAlert(config: AppConfig, test: Boolean) {
        if (alerting && !test) {
            return
        }
        stopAlert()
        alerting = true
        alertStartedAt = System.currentTimeMillis()
        if (config.sound) {
            player.start(this, config.soundName)
        }
        if (config.flash) {
            AlertActivity.show(this, lastSnap?.percent ?: -1)
        }
        Notifications.notifyAlert(this, config, lastSnap?.percent ?: -1)
        scheduleAlertTicks(config)
    }

    private fun stopAlert() {
        alerting = false
        handler.removeCallbacksAndMessages(null)
        player.stop()
        AlertActivity.dismiss(this)
        Notifications.cancelAlert(this)
    }

    private fun scheduleAlertTicks(config: AppConfig) {
        val phaseMs = (500.0 / config.flashHz.coerceAtLeast(1)).toLong().coerceAtLeast(50L)
        val soundEvery = (config.soundRepeatSecs.coerceAtLeast(1L) * 1000L)
        val tick =
            object : Runnable {
                override fun run() {
                    if (!alerting) {
                        return
                    }
                    val elapsed = System.currentTimeMillis() - alertStartedAt
                    if (config.flashDurationSecs > 0 && elapsed >= config.flashDurationSecs * 1000L) {
                        stopAlert()
                        return
                    }
                    if (config.sound) {
                        player.pulse(this@MonitorService, config.soundName)
                    }
                    handler.postDelayed(this, minOf(phaseMs, soundEvery))
                }
            }
        handler.postDelayed(tick, minOf(phaseMs, soundEvery))
    }

    private fun statusNotification(config: AppConfig, snap: BatterySnapshot?): Notification {
        val title =
            if (snap != null && snap.present) {
                getString(R.string.percent_fmt, snap.percent)
            } else {
                getString(R.string.app_name)
            }
        val text =
            snap?.caption(config.thresholdPercent, config.paused, config.ignoreWhenCharging)
                ?: getString(R.string.status_starting, config.thresholdPercent)
        val open =
            PendingIntent.getActivity(
                this,
                0,
                Intent(this, SettingsActivity::class.java),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val pause =
            PendingIntent.getService(
                this,
                1,
                Intent(this, MonitorService::class.java).setAction(ACTION_PAUSE),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val dismiss =
            PendingIntent.getService(
                this,
                2,
                Intent(this, MonitorService::class.java).setAction(ACTION_DISMISS),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val builder =
            NotificationCompat.Builder(this, Notifications.CHANNEL_STATUS)
                .setSmallIcon(R.drawable.ic_battery)
                .setContentTitle(title)
                .setContentText(text)
                .setOngoing(true)
                .setSilent(true)
                .setContentIntent(open)
                .addAction(
                    0,
                    getString(if (config.paused) R.string.resume else R.string.pause),
                    pause,
                )
        if (alerting) {
            builder.addAction(0, getString(R.string.dismiss), dismiss)
        }
        return builder.build()
    }

    private fun publishForeground(notif: Notification) {
        if (Build.VERSION.SDK_INT >= 34) {
            ServiceCompat.startForeground(
                this,
                Notifications.STATUS_ID,
                notif,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(Notifications.STATUS_ID, notif)
        }
    }

    private fun refreshTile() {
        TileService.requestListeningState(
            this,
            android.content.ComponentName(this, StatusTileService::class.java),
        )
    }

    companion object {
        const val ACTION_PAUSE = "com.nobattery.app.PAUSE"
        const val ACTION_DISMISS = "com.nobattery.app.DISMISS"
        const val ACTION_TEST = "com.nobattery.app.TEST"

        fun start(context: Context) {
            startWith(context, null)
        }

        fun startWith(context: Context, action: String?) {
            val intent = Intent(context, MonitorService::class.java)
            if (action != null) {
                intent.action = action
            }
            ContextCompat.startForegroundService(context, intent)
        }

        fun stop(context: Context) {
            context.stopService(Intent(context, MonitorService::class.java))
        }
    }
}
