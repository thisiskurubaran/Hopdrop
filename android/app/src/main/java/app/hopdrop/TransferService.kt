package app.hopdrop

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
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager

/** Keeps the process, processor and Wi-Fi awake while a transfer runs. */
class TransferService : Service() {
    private val main = Handler(Looper.getMainLooper())
    private lateinit var wake: PowerManager.WakeLock
    private lateinit var wifi: WifiManager.WifiLock

    private val refresh = object : Runnable {
        override fun run() {
            if (!Engine.busy) return stopSelf()
            getSystemService(NotificationManager::class.java).notify(ID, notification())
            main.postDelayed(this, 1000)
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        running = true
        if (Build.VERSION.SDK_INT >= 26) {
            val channel = NotificationChannel(CHANNEL, t("Transfers"), NotificationManager.IMPORTANCE_LOW)
            getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
        }
        wake = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "hopdrop:transfer")
        wake.acquire(6 * 60 * 60 * 1000L)
        @Suppress("DEPRECATION")
        val mode = if (Build.VERSION.SDK_INT >= 29) WifiManager.WIFI_MODE_FULL_LOW_LATENCY
            else WifiManager.WIFI_MODE_FULL_HIGH_PERF
        wifi = applicationContext.getSystemService(WifiManager::class.java)
            .createWifiLock(mode, "hopdrop:transfer")
        wifi.acquire()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (Build.VERSION.SDK_INT >= 29)
            startForeground(ID, notification(), ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC)
        else startForeground(ID, notification())
        main.removeCallbacks(refresh)
        main.postDelayed(refresh, 1000)
        return START_NOT_STICKY
    }

    /** Android 15 and later allow six hours a day. Partial files stay resumable. */
    override fun onTimeout(startId: Int, type: Int) {
        // Starting again today would crash, so carry on only while the app is open.
        exhausted = true
        stopSelf()
    }

    override fun onDestroy() {
        running = false
        main.removeCallbacks(refresh)
        if (wake.isHeld) wake.release()
        if (wifi.isHeld) wifi.release()
        super.onDestroy()
    }

    private fun notification(): Notification {
        val p = Engine.status?.optJSONObject("progress")
        val size = p?.optLong("size") ?: 0
        val done = p?.optLong("bytes") ?: 0
        val open = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        @Suppress("DEPRECATION")
        val builder = if (Build.VERSION.SDK_INT >= 26) Notification.Builder(this, CHANNEL)
            else Notification.Builder(this)
        return builder
            .setSmallIcon(R.drawable.ic_mark)
            .setContentTitle(when (Engine.state) {
                "reconnecting" -> t("Waiting to resume")
                "waiting" -> t("Waiting for the other device")
                else -> if (p?.optBoolean("sending") == true) t("Sending") else t("Receiving")
            })
            .setContentText(p?.optString("title"))
            .setProgress(1000, if (size > 0) (done * 1000 / size).toInt() else 0, size == 0L)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(open)
            .build()
    }

    companion object {
        private const val ID = 1
        private const val CHANNEL = "transfers"
        private var running = false
        private var exhausted = false

        /** Call while the app is on screen; Android forbids it from the background. */
        fun ensureRunning(context: Context) {
            if (running || exhausted) return
            val service = Intent(context, TransferService::class.java)
            if (Build.VERSION.SDK_INT >= 26) context.startForegroundService(service)
            else context.startService(service)
            running = true
        }
    }
}
