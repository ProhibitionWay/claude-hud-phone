package dev.claudehud.phone

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder

/** Does nothing itself: as long as it runs, Android lets the app keep its line to the PC while another app is on screen. */
class StayService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val it = Notices.connected(this, intent?.getStringExtra("text") ?: "")
        val done = runCatching {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                startForeground(Notices.CONNECTED, it, ServiceInfo.FOREGROUND_SERVICE_TYPE_REMOTE_MESSAGING)
            } else {
                startForeground(Notices.CONNECTED, it)
            }
        }
        runs = done.isSuccess
        if (!runs) stopSelf()
        // Without the app it has no use.
        return START_NOT_STICKY
    }

    /** The owner has swiped the app away. */
    override fun onTaskRemoved(rootIntent: Intent?) = stopSelf()

    override fun onDestroy() {
        runs = false
        super.onDestroy()
    }

    companion object {
        @Volatile var runs = false
    }
}

object Notices {
    const val TAB = "tab"
    const val CONNECTED = 1
    private const val QUIET = "connected"
    private const val ASKS = "asks"

    private fun manager(c: Context) = c.getSystemService(NotificationManager::class.java)

    fun allowed(c: Context) = manager(c).areNotificationsEnabled()

    fun prepare(c: Context) = manager(c).createNotificationChannels(
        listOf(
            NotificationChannel(QUIET, "Connected in the background", NotificationManager.IMPORTANCE_LOW).apply { setShowBadge(false) },
            NotificationChannel(ASKS, "Claude needs you", NotificationManager.IMPORTANCE_HIGH),
        )
    )

    private fun open(c: Context, tab: Int?): PendingIntent {
        val it = Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
        if (tab != null) it.putExtra(TAB, tab)
        return PendingIntent.getActivity(c, tab ?: -1, it, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
    }

    private fun plain(c: Context, channel: String, title: String) =
        Notification.Builder(c, channel).setSmallIcon(R.drawable.sign).setColor(0xFF4FD8FF.toInt()).setContentTitle(title)

    fun connected(c: Context, text: String): Notification =
        plain(c, QUIET, text).setOngoing(true).setShowWhen(false).setContentIntent(open(c, null)).build()

    fun state(c: Context, text: String) = manager(c).notify(CONNECTED, connected(c, text))

    /** On the lock screen, where the owner hides what is private, it says only that somebody is needed. */
    fun tell(c: Context, tab: Int, title: String, text: String) {
        val public = plain(c, ASKS, "Claude needs you").build()
        val it = plain(c, ASKS, title).setContentText(text).setAutoCancel(true).setContentIntent(open(c, tab))
            .setCategory(Notification.CATEGORY_MESSAGE).setVisibility(Notification.VISIBILITY_PRIVATE).setPublicVersion(public)
        manager(c).notify(ASKS, tab, it.build())
    }

    /** Null: all of them. */
    fun clear(c: Context, tab: Int?) {
        val all = tab?.let { listOf(it) } ?: manager(c).activeNotifications.filter { it.tag == ASKS }.map { it.id }
        all.forEach { manager(c).cancel(ASKS, it) }
    }
}
