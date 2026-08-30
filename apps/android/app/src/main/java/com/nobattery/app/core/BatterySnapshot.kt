package com.nobattery.app.core

data class BatterySnapshot(
    val percent: Int,
    val onBattery: Boolean,
    val isCharging: Boolean,
    val present: Boolean,
) {
    fun statusLine(threshold: Int, paused: Boolean): String {
        if (!present) {
            return if (paused) "Paused · no battery" else "No battery"
        }
        if (paused) {
            return "Paused · $percent%"
        }
        val power = if (isCharging || !onBattery) "charging" else "on battery"
        return "$percent% $power · alert at $threshold%"
    }

    fun caption(threshold: Int, paused: Boolean, ignoreCharging: Boolean): String {
        if (paused) return "Alerts paused"
        if (!present) return "No battery"
        if (isCharging || !onBattery) {
            return if (ignoreCharging) {
                "Charging · alerts wait until you unplug"
            } else {
                "Charging · alerts at $threshold%"
            }
        }
        return if (percent <= threshold) {
            "At the $threshold% limit · plug in"
        } else {
            "Will alert at $threshold%"
        }
    }
}
