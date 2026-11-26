package dev.astrojr0.wauther

import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.os.Build
import android.os.PersistableBundle

// marked sensitive so Android 13+ keeps the text out of the keyboard's clipboard preview
fun Context.copySecret(text: String) {
    val clip = ClipData.newPlainText("wauther", text)
    if (Build.VERSION.SDK_INT >= 33) {
        clip.description.extras = PersistableBundle().apply {
            putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true)
        }
    }
    getSystemService(ClipboardManager::class.java).setPrimaryClip(clip)
}
