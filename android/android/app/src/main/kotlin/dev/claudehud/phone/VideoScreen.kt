package dev.claudehud.phone

import android.app.Activity
import android.os.Bundle
import android.view.Gravity
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.MediaController
import android.widget.Toast
import android.widget.VideoView

/** The other side of `lib/video.dart`: one video file of this app, with Android's own player and its buttons. */
class VideoScreen : Activity() {
    private lateinit var video: VideoView

    /** Where it was when the screen went away. */
    private var at = 0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        val path = intent.getStringExtra(PATH) ?: return finish()
        video = VideoView(this)
        val whole = FrameLayout(this)
        whole.addView(video, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER))
        setContentView(whole, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        val buttons = MediaController(this)
        buttons.setAnchorView(whole)
        video.setMediaController(buttons)
        video.setOnPreparedListener { video.start() }
        video.setOnErrorListener { _, _, _ ->
            Toast.makeText(this, "This video can't be played here", Toast.LENGTH_LONG).show()
            finish()
            true
        }
        at = savedInstanceState?.getInt(AT) ?: 0
        video.setVideoPath(path)
    }

    override fun onPause() {
        super.onPause()
        if (::video.isInitialized) at = video.currentPosition
    }

    override fun onResume() {
        super.onResume()
        if (::video.isInitialized && at > 0) video.seekTo(at)
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putInt(AT, at)
    }

    companion object {
        const val PATH = "path"
        private const val AT = "at"
    }
}
