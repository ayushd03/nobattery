package com.nobattery.app.service

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import com.nobattery.app.R
import com.nobattery.app.alert.AlertActivity
import com.nobattery.app.core.AppConfig

object Notifications {
    const val CHANNEL_STATUS = "status"
    const val CHANNEL_ALERT = "alert"
    const val STATUS_ID = 1
    const val ALERT_ID = 2

    fun ensureChannels(context: Context) {
        if (Build.VERSION.SDK_INT < 26) {
            return
        }
        val nm = context.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(
            NotificationChannel(
                CHANNEL_STATUS,
                context.getString(R.string.channel_status),
                NotificationManager.IMPORTANCE_LOW,
            ),
        )
        val alert =
            NotificationChannel(
                CHANNEL_ALERT,
                context.getString(R.string.channel_alert),
                NotificationManager.IMPORTANCE_HIGH,
            )
        alert.setSound(null, null)
        alert.enableVibration(false)
        nm.createNotificationChannel(alert)
    }

    fun notifyAlert(context: Context, config: AppConfig, percent: Int) {
        ensureChannels(context)
        val fullScreen =
            PendingIntent.getActivity(
                context,
                10,
                AlertActivity.intent(context, percent),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val dismiss =
            PendingIntent.getService(
                context,
                11,
                Intent(context, MonitorService::class.java).setAction(MonitorService.ACTION_DISMISS),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        val text =
            if (percent in 0..100) {
                context.getString(R.string.alert_text, percent)
            } else {
                context.getString(R.string.alert_text, config.thresholdPercent)
            }
        val notif =
            NotificationCompat.Builder(context, CHANNEL_ALERT)
                .setSmallIcon(R.drawable.ic_battery)
                .setContentTitle(context.getString(R.string.alert_title))
                .setContentText(text)
                .setCategory(NotificationCompat.CATEGORY_ALARM)
                .setPriority(NotificationCompat.PRIORITY_MAX)
                .setFullScreenIntent(fullScreen, true)
                .setContentIntent(fullScreen)
                .setOngoing(true)
                .addAction(0, context.getString(R.string.dismiss), dismiss)
                .build()
        NotificationManagerCompat.from(context).notify(ALERT_ID, notif)
    }

    fun cancelAlert(context: Context) {
        NotificationManagerCompat.from(context).cancel(ALERT_ID)
    }
}
