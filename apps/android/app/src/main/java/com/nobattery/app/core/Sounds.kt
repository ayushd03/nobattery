package com.nobattery.app.core

data class SoundOption(val id: String, val label: String)

object Sounds {
    val all: List<SoundOption> =
        listOf(
            SoundOption("siren", "Siren"),
            SoundOption("two-tone", "Two-tone"),
            SoundOption("klaxon", "Klaxon"),
            SoundOption("whoop", "Whoop"),
            SoundOption("pulse", "Pulse"),
            SoundOption("horn", "Horn"),
            SoundOption("beacon", "Beacon"),
            SoundOption("sweep", "Sweep"),
        )

    fun defaultId(): String = all.first().id

    fun resolve(name: String): SoundOption {
        val found =
            all.firstOrNull {
                it.id.equals(name, ignoreCase = true) || it.label.equals(name, ignoreCase = true)
            }
        return found ?: all.first()
    }

    fun rawName(id: String): String = resolve(id).id.replace("-", "_")
}

val THRESHOLDS: IntArray = intArrayOf(5, 10, 15, 20, 25, 30)
val HYSTERESIS: IntArray = intArrayOf(1, 2, 3, 5)

data class DurationPreset(val secs: Long, val label: String)

val DURATION_PRESETS: List<DurationPreset> =
    listOf(
        DurationPreset(0, "Until dismissed"),
        DurationPreset(30, "30 seconds"),
        DurationPreset(120, "2 minutes"),
        DurationPreset(300, "5 minutes"),
    )

fun durationLabel(secs: Long): String =
    DURATION_PRESETS.firstOrNull { it.secs == secs }?.label ?: "$secs seconds"
