package io.github.sarbazipsdel.ps5dumpforge

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.os.storage.StorageManager
import android.os.storage.StorageVolume
import android.provider.DocumentsContract
import androidx.core.content.ContextCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@InvokeArg
class UrlArgs {
  var url: String = ""
}

@InvokeArg
class PathArgs {
  var path: String = ""
}

@InvokeArg
class AwakeArgs {
  var on: Boolean = false
}

/** The Android side of `src/android.rs`; its commands are called from Rust only, never by the page. */
@TauriPlugin
class ForgePlugin(private val activity: Activity) : Plugin(activity) {
  private val storage = activity.getSystemService(StorageManager::class.java)

  @Command
  fun volumes(invoke: Invoke) {
    val list = JSArray()
    for (volume in mounted()) {
      val dir = directory(volume) ?: continue
      list.put(
        JSObject().apply {
          put("path", dir.path)
          put("name", volume.getDescription(activity) ?: dir.name)
        }
      )
    }
    invoke.resolve(JSObject().apply { put("volumes", list) })
  }

  @Command
  fun openUrl(invoke: Invoke) {
    val url = invoke.parseArgs(UrlArgs::class.java).url
    open(invoke, Intent(Intent.ACTION_VIEW, Uri.parse(url)))
  }

  /** In Android's file manager: `primary:Dumps/Out`, or an SD card's `1A2B-3C4D:Dumps`. */
  @Command
  fun openFolder(invoke: Invoke) {
    val folder = File(invoke.parseArgs(PathArgs::class.java).path)
    for (volume in mounted()) {
      val root = directory(volume) ?: continue
      if (!folder.startsWith(root)) continue
      val id = (if (volume.isPrimary) "primary" else volume.uuid) ?: continue
      val uri =
        DocumentsContract.buildDocumentUri(
          "com.android.externalstorage.documents",
          "$id:${folder.relativeTo(root).path}",
        )
      open(
        invoke,
        Intent(Intent.ACTION_VIEW)
          .setDataAndType(uri, DocumentsContract.Document.MIME_TYPE_DIR)
          .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION),
      )
      return
    }
    invoke.reject("${folder.path} is on no storage volume")
  }

  @Command
  fun keepAwake(invoke: Invoke) {
    val service = Intent(activity, JobService::class.java)
    try {
      if (invoke.parseArgs(AwakeArgs::class.java).on) {
        ContextCompat.startForegroundService(activity, service)
      } else {
        activity.stopService(service)
      }
      invoke.resolve()
    } catch (e: Exception) {
      // Android 12 and later refuse it to an app in the background (a peer's job): it runs without.
      invoke.reject(e.message ?: e.toString())
    }
  }

  private fun open(invoke: Invoke, intent: Intent) {
    try {
      activity.startActivity(intent)
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message ?: e.toString())
    }
  }

  private fun mounted(): List<StorageVolume> =
    storage.storageVolumes
      .filter { it.state == Environment.MEDIA_MOUNTED }
      .sortedByDescending { it.isPrimary }

  @Suppress("DEPRECATION")
  private fun directory(volume: StorageVolume): File? =
    when {
      Build.VERSION.SDK_INT >= Build.VERSION_CODES.R -> volume.directory
      volume.isPrimary -> Environment.getExternalStorageDirectory()
      else -> volume.uuid?.let { File("/storage/$it") }
    }
}
