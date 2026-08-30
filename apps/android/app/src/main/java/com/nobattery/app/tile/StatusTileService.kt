package com.nobattery.app.tile

import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import com.nobattery.app.R
import com.nobattery.app.battery.BatteryReader
import com.nobattery.app.core.AppConfig
import com.nobattery.app.service.MonitorController

class StatusTileService : TileService() {
    override fun onStartListening() {
        refresh()
    }

    override fun onClick() {
        val config = AppConfig.load(this)
        config.paused = !config.paused
        config.save(this)
        MonitorController.sync(this)
        refresh()
    }

    private fun refresh() {
        val tile = qsTile ?: return
        val config = AppConfig.load(this)
        val snap = BatteryReader.sticky(this)
        tile.state =
            when {
                config.paused -> Tile.STATE_INACTIVE
                else -> Tile.STATE_ACTIVE
            }
        tile.label =
            when {
                config.paused -> getString(R.string.tile_paused)
                snap != null && snap.present -> getString(R.string.percent_fmt, snap.percent)
                else -> getString(R.string.app_name)
            }
        val line =
            snap?.caption(config.thresholdPercent, config.paused, config.ignoreWhenCharging)
                ?: getString(R.string.status_starting, config.thresholdPercent)
        if (Build.VERSION.SDK_INT >= 29) {
            tile.subtitle = line
        }
        tile.updateTile()
    }
}
