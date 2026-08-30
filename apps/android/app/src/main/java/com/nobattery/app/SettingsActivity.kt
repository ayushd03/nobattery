package com.nobattery.app

import android.Manifest
import android.app.StatusBarManager
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.graphics.drawable.Icon
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.ProgressBar
import android.widget.Spinner
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.appcompat.widget.SwitchCompat
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import com.nobattery.app.alert.AlarmPlayer
import com.nobattery.app.battery.BatteryReader
import com.nobattery.app.core.AppConfig
import com.nobattery.app.core.DURATION_PRESETS
import com.nobattery.app.core.DurationPreset
import com.nobattery.app.core.HYSTERESIS
import com.nobattery.app.core.Sounds
import com.nobattery.app.core.THRESHOLDS
import com.nobattery.app.core.durationLabel
import com.nobattery.app.service.MonitorController
import com.nobattery.app.service.MonitorService
import com.nobattery.app.service.Notifications
import com.nobattery.app.tile.StatusTileService

class SettingsActivity : AppCompatActivity() {
    private lateinit var percent: TextView
    private lateinit var status: TextView
    private lateinit var fill: ProgressBar
    private lateinit var pausedHint: TextView
    private lateinit var thresholdPicker: Spinner
    private lateinit var hysteresisPicker: Spinner
    private lateinit var sound: SwitchCompat
    private lateinit var flash: SwitchCompat
    private lateinit var ignoreCharging: SwitchCompat
    private lateinit var startAtBoot: SwitchCompat
    private lateinit var pause: SwitchCompat
    private lateinit var soundPicker: Spinner
    private lateinit var durationPicker: Spinner
    private lateinit var batteryOpt: Button
    private var applying = false
    private var durationOptions: List<DurationPreset> = DURATION_PRESETS
    private val previewPlayer = AlarmPlayer()
    private val batteryReceiver =
        object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (intent.action == Intent.ACTION_BATTERY_CHANGED) {
                    refreshStatus()
                }
            }
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_settings)
        Notifications.ensureChannels(this)
        requestPostNotifications()

        percent = findViewById(R.id.percent)
        status = findViewById(R.id.status)
        fill = findViewById(R.id.fill)
        pausedHint = findViewById(R.id.paused_hint)
        thresholdPicker = findViewById(R.id.threshold_picker)
        hysteresisPicker = findViewById(R.id.hysteresis_picker)
        sound = findViewById(R.id.sound)
        flash = findViewById(R.id.flash)
        ignoreCharging = findViewById(R.id.ignore_charging)
        startAtBoot = findViewById(R.id.start_at_boot)
        pause = findViewById(R.id.pause)
        soundPicker = findViewById(R.id.sound_picker)
        durationPicker = findViewById(R.id.duration_picker)
        batteryOpt = findViewById(R.id.battery_opt)

        thresholdPicker.adapter =
            ArrayAdapter(
                this,
                android.R.layout.simple_spinner_dropdown_item,
                THRESHOLDS.map { getString(R.string.threshold_pct, it) },
            )
        soundPicker.adapter =
            ArrayAdapter(
                this,
                android.R.layout.simple_spinner_dropdown_item,
                Sounds.all.map { it.label },
            )

        hysteresisPicker.adapter =
            ArrayAdapter(
                this,
                android.R.layout.simple_spinner_dropdown_item,
                HYSTERESIS.map { getString(R.string.hysteresis_pct, it) },
            )

        thresholdPicker.onItemSelectedListener = spinnerListener {
            val config = AppConfig.load(this)
            config.thresholdPercent = THRESHOLDS[it]
            config.save(this)
            MonitorController.sync(this)
            refreshStatus()
        }
        hysteresisPicker.onItemSelectedListener = spinnerListener {
            val config = AppConfig.load(this)
            config.hysteresisPercent = HYSTERESIS[it]
            config.save(this)
            MonitorController.sync(this)
            refreshStatus()
        }
        sound.setOnCheckedChangeListener { _, checked ->
            if (applying) return@setOnCheckedChangeListener
            val config = AppConfig.load(this)
            config.sound = checked
            config.save(this)
        }
        flash.setOnCheckedChangeListener { _, checked ->
            if (applying) return@setOnCheckedChangeListener
            val config = AppConfig.load(this)
            config.flash = checked
            config.save(this)
        }
        ignoreCharging.setOnCheckedChangeListener { _, checked ->
            if (applying) return@setOnCheckedChangeListener
            val config = AppConfig.load(this)
            config.ignoreWhenCharging = checked
            config.save(this)
            MonitorController.sync(this)
            refreshStatus()
        }
        startAtBoot.setOnCheckedChangeListener { _, checked ->
            if (applying) return@setOnCheckedChangeListener
            val config = AppConfig.load(this)
            config.startAtBoot = checked
            config.save(this)
        }
        pause.setOnCheckedChangeListener { _, checked ->
            if (applying) return@setOnCheckedChangeListener
            MonitorController.setPaused(this, checked)
            refreshStatus()
        }
        soundPicker.onItemSelectedListener = spinnerListener { position ->
            val config = AppConfig.load(this)
            config.soundName = Sounds.all[position].id
            config.sound = true
            config.save(this)
            applying = true
            sound.isChecked = true
            applying = false
            previewPlayer.stop()
            previewPlayer.pulse(this, config.soundName)
        }
        durationPicker.onItemSelectedListener = spinnerListener { position ->
            val config = AppConfig.load(this)
            config.flashDurationSecs = durationOptions[position].secs
            config.save(this)
        }

        findViewById<Button>(R.id.test).setOnClickListener {
            MonitorService.startWith(this, MonitorService.ACTION_TEST)
        }
        findViewById<Button>(R.id.dismiss).setOnClickListener {
            MonitorService.startWith(this, MonitorService.ACTION_DISMISS)
        }
        batteryOpt.setOnClickListener {
            startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
        }
        findViewById<Button>(R.id.qs_hint).setOnClickListener { requestTile() }
        findViewById<TextView>(R.id.privacy).text = getString(R.string.privacy_note)
    }

    override fun onResume() {
        super.onResume()
        bindConfig()
        MonitorController.sync(this)
        refreshStatus()
        ContextCompat.registerReceiver(
            this,
            batteryReceiver,
            IntentFilter(Intent.ACTION_BATTERY_CHANGED),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
    }

    override fun onPause() {
        unregisterReceiver(batteryReceiver)
        super.onPause()
    }

    override fun onDestroy() {
        previewPlayer.stop()
        super.onDestroy()
    }

    private fun bindConfig() {
        applying = true
        val config = AppConfig.load(this)
        val thresholdIndex = THRESHOLDS.indexOf(config.thresholdPercent).coerceAtLeast(0)
        thresholdPicker.setSelection(thresholdIndex)
        val hysteresisIndex = HYSTERESIS.indexOf(config.hysteresisPercent).coerceAtLeast(0)
        hysteresisPicker.setSelection(hysteresisIndex)
        sound.isChecked = config.sound
        flash.isChecked = config.flash
        ignoreCharging.isChecked = config.ignoreWhenCharging
        startAtBoot.isChecked = config.startAtBoot
        pause.isChecked = config.paused
        val soundIndex = Sounds.all.indexOfFirst { it.id == config.soundName }.coerceAtLeast(0)
        soundPicker.setSelection(soundIndex)
        durationOptions = durationChoices(config)
        durationPicker.adapter =
            ArrayAdapter(
                this,
                android.R.layout.simple_spinner_dropdown_item,
                durationOptions.map { it.label },
            )
        val durationIndex =
            durationOptions.indexOfFirst { it.secs == config.flashDurationSecs }.coerceAtLeast(0)
        durationPicker.setSelection(durationIndex)
        batteryOpt.visibility = if (needsBatteryExemption()) View.VISIBLE else View.GONE
        durationPicker.post { applying = false }
    }

    private fun refreshStatus() {
        val config = AppConfig.load(this)
        val snap = BatteryReader.sticky(this)
        if (snap == null || !snap.present) {
            percent.text = getString(R.string.percent_unknown)
            fill.progress = 0
        } else {
            percent.text = getString(R.string.percent_fmt, snap.percent)
            fill.progress = snap.percent
        }
        status.text =
            snap?.caption(config.thresholdPercent, config.paused, config.ignoreWhenCharging)
                ?: getString(R.string.status_starting, config.thresholdPercent)
        pausedHint.visibility = if (config.paused) View.VISIBLE else View.GONE
    }

    private fun durationChoices(config: AppConfig): List<DurationPreset> {
        val presets = DURATION_PRESETS.toMutableList()
        if (presets.none { it.secs == config.flashDurationSecs }) {
            presets.add(DurationPreset(config.flashDurationSecs, durationLabel(config.flashDurationSecs)))
            presets.sortBy { it.secs }
        }
        return presets
    }

    private fun spinnerListener(onPick: (Int) -> Unit): AdapterView.OnItemSelectedListener {
        return object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(
                parent: AdapterView<*>?,
                view: View?,
                position: Int,
                id: Long,
            ) {
                if (applying) return
                onPick(position)
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
    }

    private fun needsBatteryExemption(): Boolean {
        val pm = getSystemService(PowerManager::class.java) ?: return false
        return !pm.isIgnoringBatteryOptimizations(packageName)
    }

    private fun requestTile() {
        if (Build.VERSION.SDK_INT >= 33) {
            val manager = getSystemService(StatusBarManager::class.java)
            manager.requestAddTileService(
                ComponentName(this, StatusTileService::class.java),
                getString(R.string.app_name),
                Icon.createWithResource(this, R.drawable.ic_battery),
                ContextCompat.getMainExecutor(this),
            ) { }
            return
        }
        startActivity(Intent(Settings.ACTION_SETTINGS))
    }

    private fun requestPostNotifications() {
        if (Build.VERSION.SDK_INT < 33) {
            return
        }
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) ==
            PackageManager.PERMISSION_GRANTED
        ) {
            return
        }
        ActivityCompat.requestPermissions(this, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
    }
}
