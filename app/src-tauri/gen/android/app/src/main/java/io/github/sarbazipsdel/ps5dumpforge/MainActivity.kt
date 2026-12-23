package io.github.sarbazipsdel.ps5dumpforge

import android.Manifest
import android.annotation.SuppressLint
import android.app.AlertDialog
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.os.Process
import android.provider.Settings
import android.system.Os
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
  private var webView: WebView? = null
  private var asked = false
  private var prompt: AlertDialog? = null

  private val runtimePermissions =
    registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) {}

  override fun onCreate(savedInstanceState: Bundle?) {
    environment()
    enableEdgeToEdge(
      SystemBarStyle.dark(Color.TRANSPARENT),
      SystemBarStyle.dark(Color.TRANSPARENT),
    )
    // Below the WebView's own callback, which passes Back on when the page has no history (it never has).
    onBackPressedDispatcher.addCallback(this, back)
    super.onCreate(savedInstanceState)
    keepClearOfBars()
    asked = savedInstanceState?.getBoolean(ASKED) ?: false
  }

  override fun onSaveInstanceState(outState: Bundle) {
    super.onSaveInstanceState(outState)
    outState.putBoolean(ASKED, asked)
  }

  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    webView.setBackgroundColor(ContextCompat.getColor(this, R.color.background))
    // The page asks for its fonts within its first seconds, on a slow device later.
    val main = Handler(Looper.getMainLooper())
    for (seconds in listOf(2L, 4L, 7L, 12L, 25L, 60L)) {
      main.postDelayed(::releaseFontProvider, seconds * 1000)
    }
  }

  override fun onResume() {
    super.onResume()
    askOnce()
  }

  override fun onDestroy() {
    prompt?.dismiss()
    val closing = isFinishing
    super.onDestroy()
    // Swiped away: the app's state lives with its one window, so a process left without it would open
    // blank next time. An unfinished job leaves its .part, as a killed one does.
    if (closing) {
      stopService(Intent(this, JobService::class.java))
      Process.killProcess(Process.myPid())
    }
  }

  /** What the Rust side reads as it would on a desktop; before its library loads (super.onCreate). */
  @Suppress("DEPRECATION")
  private fun environment() {
    val device =
      Settings.Global.getString(contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL ?: ""
    Os.setenv("HOME", Environment.getExternalStorageDirectory().path, true)
    Os.setenv("TMPDIR", cacheDir.path, true)
    Os.setenv("FORGE_DEVICE_NAME", device, true)
  }

  /** The page never draws under the bars, a cutout or the keyboard. */
  private fun keepClearOfBars() {
    val content = findViewById<View>(android.R.id.content)
    content.setBackgroundColor(ContextCompat.getColor(this, R.color.background))
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val taken =
        insets.getInsets(
          WindowInsetsCompat.Type.systemBars() or
            WindowInsetsCompat.Type.displayCutout() or
            WindowInsetsCompat.Type.ime()
        )
      view.setPadding(taken.left, taken.top, taken.right, taken.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }

  /** Back is the page's Escape (a dialog, the picker, an open tool); what it leaves alone goes to the background. */
  private val back =
    object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        val page = webView
        if (page == null) {
          moveTaskToBack(true)
          return
        }
        page.evaluateJavascript(ESCAPE) { handled -> if (handled != "true") moveTaskToBack(true) }
      }
    }

  /** Once per start: the storage access first (its screen is Android's own), then the runtime ones. */
  private fun askOnce() {
    if (prompt?.isShowing == true) return
    if (!asked && !storageGranted()) {
      asked = true
      prompt =
        AlertDialog.Builder(this)
          .setTitle(R.string.storage_title)
          .setMessage(R.string.storage_message)
          .setPositiveButton(R.string.storage_allow) { _, _ -> requestStorage() }
          .setNegativeButton(R.string.storage_later) { _, _ -> requestRuntime() }
          .setOnCancelListener { requestRuntime() }
          .show()
      return
    }
    requestRuntime()
  }

  private fun storageGranted(): Boolean =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) Environment.isExternalStorageManager()
    else granted(Manifest.permission.WRITE_EXTERNAL_STORAGE)

  @SuppressLint("InlinedApi")
  private fun requestStorage() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
      requestRuntime(listOf(Manifest.permission.WRITE_EXTERNAL_STORAGE))
      return
    }
    // Coming back from it is an onResume, which asks for the rest.
    try {
      startActivity(
        Intent(
          Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
          Uri.fromParts("package", packageName, null),
        )
      )
    } catch (_: Exception) {
      startActivity(Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION))
    }
  }

  private var requestedRuntime = false

  private fun requestRuntime(more: List<String> = emptyList()) {
    if (requestedRuntime) return
    requestedRuntime = true
    val wanted =
      buildList {
          addAll(more)
          // A job's progress notification, and since Android 17 anything on the local network.
          if (Build.VERSION.SDK_INT >= 33) add("android.permission.POST_NOTIFICATIONS")
          if (Build.VERSION.SDK_INT >= 37) add("android.permission.ACCESS_LOCAL_NETWORK")
        }
        .filterNot(::granted)
    if (wanted.isNotEmpty()) runtimePermissions.launch(wanted.toTypedArray())
  }

  private fun granted(permission: String) =
    ContextCompat.checkSelfPermission(this, permission) == PackageManager.PERMISSION_GRANTED

  private companion object {
    const val ASKED = "forgeAskedStorage"
    const val ESCAPE =
      "(function(){var t=document.activeElement||document.body;" +
        "return !t.dispatchEvent(new KeyboardEvent('keydown'," +
        "{key:'Escape',code:'Escape',bubbles:true,cancelable:true}))})()"
  }
}
