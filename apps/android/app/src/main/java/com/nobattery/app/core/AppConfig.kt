package com.nobattery.app.core

import android.content.Context
import android.content.SharedPreferences

data class AppConfig(
    var thresholdPercent: Int = 20,
    var hysteresisPercent: Int = 3,
    var ignoreWhenCharging: Boolean = true,
    var flash: Boolean = true,
    var flashDurationSecs: Long = 30,
    var flashHz: Int = 2,
    var sound: Boolean = true,
    var soundName: String = Sounds.defaultId(),
    var soundRepeatSecs: Long = 1,
    var paused: Boolean = false,
    var startAtBoot: Boolean = true,
    var latched: Boolean = false,
) {
    fun trigger(): TriggerConfig =
        TriggerConfig(
            thresholdPercent = thresholdPercent,
            hysteresisPercent = hysteresisPercent,
            ignoreWhenCharging = ignoreWhenCharging,
        )

    fun sanitize() {
        if (thresholdPercent == 0) thresholdPercent = 1
        if (thresholdPercent > 100) thresholdPercent = 100
        if (hysteresisPercent > 50) hysteresisPercent = 50
        if (flashHz == 0) flashHz = 1
        if (flashHz > 10) flashHz = 10
        if (soundRepeatSecs > 30) soundRepeatSecs = 30
        soundName = Sounds.resolve(soundName).id
    }

    fun save(context: Context) {
        sanitize()
        prefs(context)
            .edit()
            .putInt(KEY_THRESHOLD, thresholdPercent)
            .putInt(KEY_HYSTERESIS, hysteresisPercent)
            .putBoolean(KEY_IGNORE_CHARGING, ignoreWhenCharging)
            .putBoolean(KEY_FLASH, flash)
            .putLong(KEY_FLASH_DURATION, flashDurationSecs)
            .putInt(KEY_FLASH_HZ, flashHz)
            .putBoolean(KEY_SOUND, sound)
            .putString(KEY_SOUND_NAME, soundName)
            .putLong(KEY_SOUND_REPEAT, soundRepeatSecs)
            .putBoolean(KEY_PAUSED, paused)
            .putBoolean(KEY_START_AT_BOOT, startAtBoot)
            .putBoolean(KEY_LATCHED, latched)
            .apply()
    }

    companion object {
        private const val PREFS = "nobattery"
        private const val KEY_THRESHOLD = "threshold_percent"
        private const val KEY_HYSTERESIS = "hysteresis_percent"
        private const val KEY_IGNORE_CHARGING = "ignore_when_charging"
        private const val KEY_FLASH = "flash"
        private const val KEY_FLASH_DURATION = "flash_duration_secs"
        private const val KEY_FLASH_HZ = "flash_hz"
        private const val KEY_SOUND = "sound"
        private const val KEY_SOUND_NAME = "sound_name"
        private const val KEY_SOUND_REPEAT = "sound_repeat_secs"
        private const val KEY_PAUSED = "paused"
        private const val KEY_START_AT_BOOT = "start_at_boot"
        private const val KEY_LATCHED = "latched"

        fun prefs(context: Context): SharedPreferences =
            context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

        fun load(context: Context): AppConfig {
            val p = prefs(context)
            val cfg =
                AppConfig(
                    thresholdPercent = p.getInt(KEY_THRESHOLD, 20),
                    hysteresisPercent = p.getInt(KEY_HYSTERESIS, 3),
                    ignoreWhenCharging = p.getBoolean(KEY_IGNORE_CHARGING, true),
                    flash = p.getBoolean(KEY_FLASH, true),
                    flashDurationSecs = p.getLong(KEY_FLASH_DURATION, 30),
                    flashHz = p.getInt(KEY_FLASH_HZ, 2),
                    sound = p.getBoolean(KEY_SOUND, true),
                    soundName = p.getString(KEY_SOUND_NAME, Sounds.defaultId()) ?: Sounds.defaultId(),
                    soundRepeatSecs = p.getLong(KEY_SOUND_REPEAT, 1),
                    paused = p.getBoolean(KEY_PAUSED, false),
                    startAtBoot = p.getBoolean(KEY_START_AT_BOOT, true),
                    latched = p.getBoolean(KEY_LATCHED, false),
                )
            cfg.sanitize()
            return cfg
        }
    }
}
