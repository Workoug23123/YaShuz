package ru.yashuz.app

import android.content.Context

object YaShuzNative {
    init {
        System.loadLibrary("yashuz_android")
    }

    external fun init(context: Context, filesDir: String, cacheDir: String, sampleRate: Int)
    external fun isLoggedIn(): Boolean
    external fun startDeviceLogin(): String
    external fun pollDeviceLogin(deviceCode: String): String
    external fun playWave()
    external fun togglePlay()
    external fun next()
    external fun prev()
    external fun seek(seconds: Float)
    external fun setVolume(volume: Float)
    external fun statusJson(): String
}
