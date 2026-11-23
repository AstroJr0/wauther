package dev.astrojr0.wauther

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import java.io.File
import uniffi.wauther_ffi.Entry
import uniffi.wauther_ffi.Vault
import uniffi.wauther_ffi.VaultException

private class Removed(val index: Int, val entry: Entry)

class KeysModel(app: Application) : AndroidViewModel(app) {
    private val vault = Vault.open(File(app.filesDir, "keys.json").path)
    private val removed = ArrayDeque<Removed>()

    var entries by mutableStateOf(vault.entries(nowSecs()))
        private set

    // the key that was just added or restored, so its row can grow in
    var grow by mutableStateOf<String?>(null)
        private set

    fun refresh() {
        entries = vault.entries(nowSecs())
    }

    // each of these returns an error message, or null on success
    fun add(name: String, key: String): String? = try {
        vault.add(name, key)
        grow = name.trim()
        refresh()
        null
    } catch (e: VaultException) {
        e.text()
    }

    fun addUri(uri: String, name: String): String? = try {
        grow = vault.addUri(uri, name)
        refresh()
        null
    } catch (e: VaultException) {
        e.text()
    }

    fun remove(entry: Entry): Boolean = try {
        val index = entries.indexOfFirst { it.name == entry.name }
        vault.remove(entry.name)
        removed.addLast(Removed(index, entry))
        refresh()
        true
    } catch (e: VaultException) {
        false
    }

    fun undo(): Boolean {
        val last = removed.removeLastOrNull() ?: return false
        return try {
            vault.restore(last.index.toUInt(), last.entry.name, last.entry.secret)
            grow = last.entry.name
            refresh()
            true
        } catch (e: VaultException) {
            false
        }
    }
}

private fun nowSecs(): ULong = (System.currentTimeMillis() / 1000).toULong()

private fun VaultException.text(): String =
    (this as? VaultException.Failed)?.reason?.replaceFirstChar { it.uppercase() }
        ?: "Something went wrong"
