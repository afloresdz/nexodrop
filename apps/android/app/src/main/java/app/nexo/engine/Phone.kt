package app.nexo.engine

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.media.AudioManager
import android.net.Uri
import android.os.BatteryManager
import androidx.core.content.FileProvider
import app.nexo.system.Headsets
import java.io.File
import java.io.IOException

/** Lo que el motor le pide al teléfono. Rust llama a estos métodos por su nombre, desde sus propios hilos. */
internal class Phone(
    private val context: Context,
    private val headsets: Headsets,
    private val onChange: () -> Unit,
    private val onEvent: (Happened) -> Unit,
) {
    private val clipboard = context.getSystemService(ClipboardManager::class.java)
    private val audio = context.getSystemService(AudioManager::class.java)
    private val power = context.getSystemService(BatteryManager::class.java)

    fun changed() = onChange()

    fun event(raw: String) {
        runCatching { json.decodeFromString<Happened>(raw) }.onSuccess(onEvent)
    }

    /** Porcentaje, más mil si está cargando. */
    fun battery(): Int {
        val level = power.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
        return if (level !in 0..100) -1 else level + if (power.isCharging) 1000 else 0
    }

    fun writeText(text: String) = clipboard.setPrimaryClip(ClipData.newPlainText("NexoDrop", text))

    fun writeImage(png: ByteArray) {
        val dir = File(context.cacheDir, "copiado").apply { mkdirs() }
        // Nombre nuevo cada vez: otra app puede estar leyendo todavía la imagen anterior.
        val file = File(dir, "imagen-${System.currentTimeMillis()}.png").apply { writeBytes(png) }
        dir.listFiles()?.sortedByDescending { it.name }?.drop(3)?.forEach { it.delete() }
        val uri = FileProvider.getUriForFile(context, "${context.packageName}.archivos", file)
        clipboard.setPrimaryClip(ClipData.newUri(context.contentResolver, "NexoDrop", uri))
    }

    /** Descriptor de un archivo que presta otra app; pasa a ser del motor. */
    fun open(uri: String): Int = try {
        context.contentResolver.openFileDescriptor(Uri.parse(uri), "r")?.detachFd() ?: -1
    } catch (e: SecurityException) {
        throw IOException("la app ya no presta el archivo", e)
    }

    fun headsets(): String = headsets.list()
    fun connect(address: String) = headsets.connect(address)
    fun disconnect(address: String) = headsets.disconnect(address)
    fun playing(): Boolean = audio.isMusicActive
    fun inCall(): Boolean = audio.mode != AudioManager.MODE_NORMAL
}
