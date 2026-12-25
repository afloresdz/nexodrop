package app.nexo.system

import android.app.PendingIntent
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.ImageDecoder
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.lifecycle.lifecycleScope
import app.nexo.App
import app.nexo.R
import java.io.ByteArrayOutputStream
import java.io.IOException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

/** Mandar lo copiado. Android solo deja leer el portapapeles a la app que está delante: por eso hace falta un toque. */
object Copied {
    private const val SENSITIVE = "android.content.extra.IS_SENSITIVE"

    /** ¿Hay algo que mandar? Mirarlo no lee el contenido, así que Android no avisa a la persona. */
    fun kind(context: Context): String? {
        val about = context.getSystemService(ClipboardManager::class.java).primaryClipDescription ?: return null
        return when {
            about.extras?.getBoolean(SENSITIVE) == true -> null
            about.hasMimeType("image/*") -> "Imagen"
            about.hasMimeType("text/*") -> "Texto"
            else -> null
        }
    }

    sealed interface Content
    data class Text(val text: String) : Content
    data class Image(val uri: Uri) : Content

    /** Lo copiado. Solo se puede leer con la ventana delante. */
    suspend fun read(context: Context): Content {
        val clip = context.getSystemService(ClipboardManager::class.java).primaryClip
        val item = clip?.takeIf { it.itemCount > 0 }?.getItemAt(0) ?: throw IOException("no hay nada copiado")
        if (clip.description.extras?.getBoolean(SENSITIVE) == true) throw IOException("es una contraseña: no sale de este móvil")
        item.uri?.takeIf { clip.description.hasMimeType("image/*") }?.let { return Image(it) }
        val text = withContext(Dispatchers.IO) { item.coerceToText(context)?.toString() }.orEmpty()
        if (text.isBlank()) throw IOException("no hay texto ni imágenes en lo copiado")
        return Text(text)
    }

    /** Lo envía y devuelve lo que hay que contarle a la persona. */
    suspend fun send(context: Context, to: String? = null) = send(context, read(context), to)

    suspend fun send(context: Context, what: Content, to: String? = null) = when (what) {
        is Image -> report(to) { App.nexo.shareImage(png(context, what.uri), to) }
        is Text -> send(what.text, to)
    }

    suspend fun send(text: String, to: String? = null) = report(to) { App.nexo.shareText(text, to) }

    private suspend fun report(to: String?, send: suspend () -> Int): String {
        // Con la app recién despertada, los equipos tardan un instante en volver.
        withTimeoutOrNull(4000) { App.nexo.also { it.start() }.state.first { s -> s?.devices?.any { it.trusted && it.online && (to == null || it.id == to) } == true } }
        val count = send()
        val near = App.nexo.state.value?.devices.orEmpty().filter { it.trusted && it.online && it.prefs.clipboard && (to == null || it.id == to) }
        return when {
            count == 0 -> throw IOException("no hay ningún equipo conectado")
            count == 1 && near.size == 1 -> "Copiado en ${near[0].name}"
            count == 1 -> "Copiado en un equipo"
            else -> "Copiado en $count equipos"
        }
    }

    private suspend fun png(context: Context, uri: Uri): ByteArray = withContext(Dispatchers.IO) {
        val bitmap = ImageDecoder.decodeBitmap(ImageDecoder.createSource(context.contentResolver, uri)) { d, info, _ ->
            d.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
            val most = maxOf(info.size.width, info.size.height)
            if (most > 4096) d.setTargetSampleSize((most + 4095) / 4096)
        }
        ByteArrayOutputStream().also { bitmap.compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()
    }
}

/** Pantalla invisible: existe solo para poder leer el portapapeles, y se va. */
class ClipActivity : ComponentActivity() {
    private var done = false

    override fun onWindowFocusChanged(focused: Boolean) {
        super.onWindowFocusChanged(focused)
        if (!focused || done) return
        done = true
        lifecycleScope.launch { say { Copied.send(this@ClipActivity) } }
    }
}

/** «Copiar en mis equipos», en el menú que sale al seleccionar texto. */
class TextActivity : ComponentActivity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        val text = intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
        lifecycleScope.launch { say { Copied.send(text) } }
    }
}

private suspend fun ComponentActivity.say(work: suspend () -> String) {
    val text = try { work() } catch (e: Exception) { e.message?.replaceFirstChar(Char::uppercase) ?: "No se ha podido enviar" }
    Toast.makeText(applicationContext, text, Toast.LENGTH_SHORT).show()
    finish()
}

/** Botón «Enviar lo copiado» en los ajustes rápidos. */
class ClipTile : TileService() {
    override fun onStartListening() {
        val near = App.nexo.state.value?.devices.orEmpty().filter { it.trusted && it.online }
        qsTile?.apply {
            state = Tile.STATE_INACTIVE
            label = getString(R.string.lo_copiado)
            subtitle = when (near.size) { 0 -> null; 1 -> "A ${near[0].name}"; else -> "A ${near.size} equipos" }
            updateTile()
        }
    }

    override fun onClick() {
        val intent = Intent(this, ClipActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startActivityAndCollapse(PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_IMMUTABLE))
        } else {
            @Suppress("DEPRECATION", "StartActivityAndCollapseDeprecated")
            startActivityAndCollapse(intent)
        }
    }
}
