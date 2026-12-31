package dev.claudehud.phone

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import io.flutter.embedding.android.FlutterFragmentActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

/** The other side of `lib/background.dart`. The lock (`local_auth`) needs a FragmentActivity. */
class MainActivity : FlutterFragmentActivity() {
    private var channel: MethodChannel? = null
    private var asked: MethodChannel.Result? = null

    /** The tab of the notification that was tapped, until the app has taken it. */
    private var opened: Int? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        // Before the app asks for it. Turned on its side it is still the old one, which was taken already.
        if (savedInstanceState == null) opened = tabOf(intent)
        super.onCreate(savedInstanceState)
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        Notices.prepare(this)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "claude_hud/update").setMethodCallHandler { call, result ->
            when (call.method) {
                "install" -> Updates.install(this, call.argument<String>("file")!!, call.argument<String>("sha256")!!, result)
                else -> result.notImplemented()
            }
        }
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "claude_hud/video").setMethodCallHandler { call, result ->
            val path = call.arguments as? String
            if (call.method != "play" || path == null) return@setMethodCallHandler result.notImplemented()
            startActivity(Intent(this, VideoScreen::class.java).putExtra(VideoScreen.PATH, path))
            result.success(null)
        }
        val channel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "claude_hud/background")
        this.channel = channel
        channel.setMethodCallHandler { call, result ->
            when (call.method) {
                "allowed" -> result.success(Notices.allowed(this))
                "ask" -> ask(result)
                "opened" -> result.success(opened.also { opened = null })
                "start" -> {
                    val go = Intent(this, StayService::class.java).putExtra("text", call.argument<String>("text"))
                    // Refused if the app is in the background already: then it is as without it.
                    result.success(runCatching { startService(go) }.getOrNull() != null)
                }
                "state" -> {
                    if (StayService.runs) Notices.state(this, call.argument<String>("text") ?: "")
                    result.success(null)
                }
                "stop" -> {
                    stopService(Intent(this, StayService::class.java))
                    result.success(null)
                }
                "tell" -> {
                    Notices.tell(this, call.argument<Int>("key")!!, call.argument<String>("title")!!, call.argument<String>("text")!!)
                    result.success(null)
                }
                "clear" -> {
                    Notices.clear(this, call.argument<Int>("key"))
                    result.success(null)
                }
                else -> result.notImplemented()
            }
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // Back from another app the room kept for the keyboard can be an old figure: Android tells it again.
        if (hasFocus) window.decorView.requestApplyInsets()
    }

    private fun tabOf(intent: Intent?): Int? = intent?.getIntExtra(Notices.TAB, -1)?.takeIf { it >= 0 }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        tabOf(intent)?.let { channel?.invokeMethod("open", it) }
    }

    private fun ask(result: MethodChannel.Result) {
        // Before 13 Android does not ask: there it is allowed until the owner says otherwise.
        if (Notices.allowed(this) || Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU || asked != null) {
            return result.success(Notices.allowed(this))
        }
        asked = result
        requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), ASK)
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != ASK) return
        asked?.success(grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED)
        asked = null
    }

    override fun onDestroy() {
        // The line ends with it, so nothing may say "Connected" any more.
        stopService(Intent(this, StayService::class.java))
        channel?.setMethodCallHandler(null)
        super.onDestroy()
    }

    private companion object {
        const val ASK = 4711
    }
}
