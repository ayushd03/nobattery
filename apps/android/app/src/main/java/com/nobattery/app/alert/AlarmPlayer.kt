package com.nobattery.app.alert

import android.content.Context
import android.media.AudioAttributes
import android.media.MediaPlayer
import com.nobattery.app.core.Sounds

class AlarmPlayer {
    private var looping: MediaPlayer? = null

    fun start(context: Context, name: String) {
        stop()
        looping = create(context, name, looping = true)
        looping?.start()
    }

    fun pulse(context: Context, name: String) {
        val one = create(context, name, looping = false) ?: return
        one.setOnCompletionListener { it.release() }
        one.start()
    }

    fun stop() {
        looping?.let {
            it.stop()
            it.release()
        }
        looping = null
    }

    private fun create(context: Context, name: String, looping: Boolean): MediaPlayer? {
        val resId = rawId(context, name)
        if (resId == 0) {
            return null
        }
        return MediaPlayer.create(context, resId)?.apply {
            setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_ALARM)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build(),
            )
            isLooping = looping
            setVolume(1f, 1f)
        }
    }

    companion object {
        fun rawId(context: Context, name: String): Int {
            return context.resources.getIdentifier(
                Sounds.rawName(name),
                "raw",
                context.packageName,
            )
        }
    }
}
