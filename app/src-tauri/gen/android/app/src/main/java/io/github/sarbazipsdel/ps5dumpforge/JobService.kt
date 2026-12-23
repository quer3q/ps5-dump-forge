package io.github.sarbazipsdel.ps5dumpforge

import android.annotation.SuppressLint
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import kotlin.concurrent.thread

/**
 * The WebView reads its fonts from Play Services and leaves the connection to the garbage collector. Until it is
 * closed Android kills this process, its job too, whenever Play Services restart or update. Some milliseconds.
 */
fun releaseFontProvider() {
  thread(name = "forge-release") {
    // The first ends the connection's hold, the second the client's.
    repeat(2) {
      Runtime.getRuntime().gc()
      Runtime.getRuntime().runFinalization()
    }
  }
}

/**
 * Runs while a job does, so Android neither stops the app in the background nor lets the CPU or the
 * Wi-Fi sleep under it. The job itself runs in Rust.
 */
class JobService : Service() {
  private var cpu: PowerManager.WakeLock? = null
  private var wifi: WifiManager.WifiLock? = null

  override fun onBind(intent: Intent?): IBinder? = null

  // Held until the last job ends, however long: a full game can take hours.
  @SuppressLint("WakelockTimeout")
  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
      startForeground(ID, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
    } else {
      startForeground(ID, notification())
    }
    if (cpu == null) {
      cpu =
        getSystemService(PowerManager::class.java)
          .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "PS5DumpForge:job")
          .apply { acquire() }
    }
    if (wifi == null) {
      @Suppress("DEPRECATION") val mode = WifiManager.WIFI_MODE_FULL_HIGH_PERF
      wifi =
        (applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager)
          .createWifiLock(mode, "PS5DumpForge:job")
          .apply { acquire() }
    }
    releaseFontProvider()
    return START_NOT_STICKY
  }

  override fun onDestroy() {
    cpu?.release()
    wifi?.release()
    super.onDestroy()
  }

  private fun notification(): Notification {
    getSystemService(NotificationManager::class.java)
      .createNotificationChannel(
        NotificationChannel(CHANNEL, getString(R.string.job_channel), NotificationManager.IMPORTANCE_LOW)
      )
    val open =
      PendingIntent.getActivity(
        this,
        0,
        Intent(this, MainActivity::class.java),
        PendingIntent.FLAG_IMMUTABLE,
      )
    return Notification.Builder(this, CHANNEL)
      .setSmallIcon(R.drawable.ic_job)
      .setContentTitle(getString(R.string.app_name))
      .setContentText(getString(R.string.job_running))
      .setContentIntent(open)
      .setOngoing(true)
      .setProgress(0, 0, true)
      .build()
  }

  private companion object {
    const val CHANNEL = "jobs"
    const val ID = 1
  }
}
