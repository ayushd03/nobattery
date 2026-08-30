package com.nobattery.app.core

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Test

class TriggerEngineTest {
    @Test
    fun goldenTriggerCases() {
        val raw =
            javaClass.getResource("/trigger-cases.json")?.readText()
                ?: error("testdata/trigger-cases.json missing from test resources")
        val cases = JSONObject(raw).getJSONArray("cases")
        assert(cases.length() > 0)
        for (i in 0 until cases.length()) {
            val case = cases.getJSONObject(i)
            val name = case.getString("name")
            val cfg = case.getJSONObject("config")
            val engine =
                TriggerEngine(
                    TriggerConfig(
                        thresholdPercent = cfg.getInt("threshold_percent"),
                        hysteresisPercent = cfg.getInt("hysteresis_percent"),
                        ignoreWhenCharging = cfg.getBoolean("ignore_when_charging"),
                    ),
                )
            val steps = case.getJSONArray("steps")
            for (s in 0 until steps.length()) {
                val step = steps.getJSONObject(s)
                if (step.has("set_config")) {
                    val next = step.getJSONObject("set_config")
                    engine.setConfig(
                        TriggerConfig(
                            thresholdPercent = next.getInt("threshold_percent"),
                            hysteresisPercent = next.getInt("hysteresis_percent"),
                            ignoreWhenCharging = next.getBoolean("ignore_when_charging"),
                        ),
                    )
                    continue
                }
                val snap = step.getJSONObject("eval")
                val event =
                    engine.evaluate(
                        BatterySnapshot(
                            percent = snap.getInt("percent"),
                            onBattery = snap.getBoolean("on_battery"),
                            isCharging = snap.getBoolean("is_charging"),
                            present = snap.getBoolean("present"),
                        ),
                    )
                assertEquals("$name step $s", step.getString("expect"), event.asWireName())
            }
        }
    }
}
