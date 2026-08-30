package com.nobattery.app.core

data class TriggerConfig(
    val thresholdPercent: Int,
    val hysteresisPercent: Int,
    val ignoreWhenCharging: Boolean,
)

enum class TriggerEvent {
    None,
    CrossedBelow,
    Recovered,
    ;

    fun asWireName(): String =
        when (this) {
            None -> "None"
            CrossedBelow -> "CrossedBelow"
            Recovered -> "Recovered"
        }
}

class TriggerEngine(private var config: TriggerConfig) {
    var latched: Boolean = false
        private set

    fun setConfig(config: TriggerConfig) {
        this.config = config
    }

    fun setLatched(latched: Boolean) {
        this.latched = latched
    }

    fun evaluate(snap: BatterySnapshot): TriggerEvent {
        if (!snap.present) {
            return unlatch()
        }
        if (config.ignoreWhenCharging && (!snap.onBattery || snap.isCharging)) {
            return unlatch()
        }
        val below = snap.percent <= config.thresholdPercent
        val recovered =
            snap.percent >=
                (config.thresholdPercent + config.hysteresisPercent).coerceAtMost(100)
        if (below && !latched) {
            latched = true
            return TriggerEvent.CrossedBelow
        }
        if (recovered && latched) {
            latched = false
            return TriggerEvent.Recovered
        }
        return TriggerEvent.None
    }

    private fun unlatch(): TriggerEvent {
        return if (latched) {
            latched = false
            TriggerEvent.Recovered
        } else {
            TriggerEvent.None
        }
    }
}
