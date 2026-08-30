package com.nobattery.app.alert

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.graphics.Color
import android.graphics.PixelFormat
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.View
import android.view.WindowManager
import androidx.core.content.ContextCompat
import com.nobattery.app.R
import com.nobattery.app.core.AppConfig
import com.nobattery.app.service.MonitorService

class AlertActivity : Activity() {
    private val handler = Handler(Looper.getMainLooper())
    private var flashOn = true
    private lateinit var veil: View
    private val finishReceiver =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (intent.action == ACTION_FINISH) {
                    finish()
                }
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        window.setFormat(PixelFormat.TRANSLUCENT)
        window.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
        super.onCreate(savedInstanceState)
        setShowWhenLocked(true)
        setTurnScreenOn(true)
        if (Build.VERSION.SDK_INT < 27) {
            @Suppress("DEPRECATION")
            window.addFlags(
                WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or
                    WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON,
            )
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        setContentView(R.layout.activity_alert)
        veil = findViewById(R.id.veil)
        veil.alpha = 1f
        val percent = intent.getIntExtra(EXTRA_PERCENT, -1)
        findViewById<android.widget.TextView>(R.id.percent).text =
            if (percent in 0..100) getString(R.string.percent_fmt, percent) else getString(R.string.alert_title)
        val dismiss = {
            MonitorService.startWith(this, MonitorService.ACTION_DISMISS)
            finish()
        }
        findViewById<View>(R.id.veil).setOnClickListener { dismiss() }
        findViewById<View>(R.id.root).setOnClickListener { dismiss() }
        findViewById<View>(R.id.dismiss).setOnClickListener { dismiss() }
        ContextCompat.registerReceiver(
            this,
            finishReceiver,
            IntentFilter(ACTION_FINISH),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        scheduleBlink()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        unregisterReceiver(finishReceiver)
        super.onDestroy()
    }

    private fun scheduleBlink() {
        val hz = AppConfig.load(this).flashHz.coerceIn(1, 10)
        val phase = (500L / hz).coerceAtLeast(50L)
        val tick =
            object : Runnable {
                override fun run() {
                    flashOn = !flashOn
                    veil.alpha = if (flashOn) 1f else 0f
                    handler.postDelayed(this, phase)
                }
            }
        handler.post(tick)
    }

    companion object {
        const val ACTION_FINISH = "com.nobattery.app.FINISH_ALERT"
        const val EXTRA_PERCENT = "percent"

        fun intent(context: Context, percent: Int = -1): Intent {
            return Intent(context, AlertActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                .putExtra(EXTRA_PERCENT, percent)
        }

        fun show(context: Context, percent: Int = -1) {
            context.startActivity(intent(context, percent))
        }

        fun dismiss(context: Context) {
            context.sendBroadcast(Intent(ACTION_FINISH).setPackage(context.packageName))
        }
    }
}
