package dev.claudehud.phone

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.Uri
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.security.MessageDigest
import kotlin.concurrent.thread

/**
 * Hands a downloaded app to Android, the other side of `lib/update.dart`. Android asks the owner, and takes it only if it is
 * signed with the same key as this one.
 */
object Updates {
    /** The call that waits for what Android makes of it. */
    private var waits: MethodChannel.Result? = null

    fun install(context: Context, file: String, sha256: String, result: MethodChannel.Result) {
        val app = context.applicationContext
        if (!app.packageManager.canRequestPackageInstalls()) {
            val page = Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${app.packageName}"))
            context.startActivity(page)
            return result.success("Allow Claude HUD to install apps, come back and tap Update again")
        }
        thread {
            val problem = runCatching { write(app, File(file), sha256, result) }.getOrElse { "Android did not take the file" }
            if (problem != null) Handler(Looper.getMainLooper()).post { result.success(problem) }
        }
    }

    /** Null: it is with Android now, which answers to [Installed]. */
    private fun write(app: Context, file: File, sha256: String, result: MethodChannel.Result): String? {
        val installer = app.packageManager.packageInstaller
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        // No other app can come in under this name.
        params.setAppPackageName(app.packageName)
        val id = installer.createSession(params)
        installer.openSession(id).use { session ->
            // What is checked is what Android gets: the hash is made of the bytes as they are written.
            val hash = MessageDigest.getInstance("SHA-256")
            session.openWrite("app", 0, file.length()).use { out ->
                file.inputStream().use { from ->
                    val part = ByteArray(1 shl 16)
                    while (true) {
                        val n = from.read(part)
                        if (n < 0) break
                        hash.update(part, 0, n)
                        out.write(part, 0, n)
                    }
                }
                session.fsync(out)
            }
            file.delete()
            if (hash.digest().joinToString("") { "%02x".format(it) } != sha256) {
                session.abandon()
                return "The file is not the one that was published"
            }
            val answer = Intent(app, Installed::class.java)
            // Android writes its answer into it, so it may not be fixed. It names its receiver.
            val flags = PendingIntent.FLAG_UPDATE_CURRENT or
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
            waits = result
            session.commit(PendingIntent.getBroadcast(app, id, answer, flags).intentSender)
        }
        return null
    }

    fun answered(context: Context, intent: Intent) {
        val problem = when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                @Suppress("DEPRECATION")
                val ask = intent.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)
                val shown = ask != null &&
                    runCatching { context.startActivity(ask.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }.isSuccess
                // The owner is being asked. What comes of it is another answer, and the call waits for that one.
                if (shown) return
                "Android could not ask you"
            }
            PackageInstaller.STATUS_SUCCESS -> null
            PackageInstaller.STATUS_FAILURE_ABORTED -> "Not installed"
            PackageInstaller.STATUS_FAILURE_STORAGE -> "The phone has too little room"
            else -> "Android did not install it. An app built with another key can't replace this one"
        }
        val call = waits ?: return
        waits = null
        call.success(problem)
    }
}

class Installed : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = Updates.answered(context, intent)
}
