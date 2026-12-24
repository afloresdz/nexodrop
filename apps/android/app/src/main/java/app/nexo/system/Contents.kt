package app.nexo.system

import android.content.ContentResolver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import app.nexo.App
import java.io.File
import java.io.IOException
import java.util.UUID
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Archivos prestados por otras apps: qué son y cómo seguir pudiendo leerlos hasta que hayan salido. */
object Contents {
    data class Item(val uri: Uri, val name: String, val size: Long, val modified: Long = 0, val type: String? = null)

    private const val MOST = 20_000
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    suspend fun describe(context: Context, uris: List<Uri>): List<Item> = withContext(Dispatchers.IO) {
        unique(uris.distinct().map { describe(context, it) })
    }

    private fun describe(context: Context, uri: Uri): Item {
        // Otra app podría pedir que se envíen los archivos privados de Nexo haciéndolos pasar por suyos.
        if (uri.scheme != ContentResolver.SCHEME_CONTENT) throw IOException("esa app no presta el archivo de forma segura")
        val resolver = context.contentResolver
        val type = resolver.getType(uri)
        var name: String? = null
        var size = -1L
        var modified = 0L
        resolver.query(uri, null, null, null, null)?.use { c ->
            if (!c.moveToFirst()) return@use
            fun at(column: String) = c.getColumnIndex(column).takeIf { it >= 0 && !c.isNull(it) }
            name = at(OpenableColumns.DISPLAY_NAME)?.let(c::getString)
            size = at(OpenableColumns.SIZE)?.let(c::getLong) ?: -1
            modified = at(Document.COLUMN_LAST_MODIFIED)?.let { c.getLong(it) / 1000 } ?: at("date_modified")?.let(c::getLong) ?: 0
        }
        var title = name?.takeIf { it.isNotBlank() } ?: uri.lastPathSegment?.substringAfterLast('/') ?: "archivo"
        if ('.' !in title) MimeTypeMap.getSingleton().getExtensionFromMimeType(type)?.let { title += ".$it" }
        if (size > 0) return Item(uri, title, size, modified, type)

        // No dice cuánto ocupa (pasa con lo que está en la nube): se trae antes entero.
        val copy = File(context.cacheDir, "salida/${UUID.randomUUID()}").apply { parentFile?.mkdirs() }
        val input = resolver.openInputStream(uri) ?: throw IOException("no se puede leer $title")
        input.use { from -> copy.outputStream().use(from::copyTo) }
        return Item(Uri.fromFile(copy), title, copy.length(), modified, type)
    }

    /** Todo lo que cuelga de una carpeta elegida por la persona, con su ruta. */
    suspend fun folder(context: Context, tree: Uri): List<Item> = withContext(Dispatchers.IO) {
        val resolver = context.contentResolver
        val root = DocumentsContract.getTreeDocumentId(tree)
        val columns = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE, Document.COLUMN_LAST_MODIFIED)
        val name = resolver.query(DocumentsContract.buildDocumentUriUsingTree(tree, root), columns, null, null, null)
            ?.use { if (it.moveToFirst()) it.getString(1) else null } ?: "Carpeta"
        val found = mutableListOf<Item>()
        val pending = ArrayDeque(listOf(root to name))
        while (pending.isNotEmpty()) {
            val (id, path) = pending.removeLast()
            resolver.query(DocumentsContract.buildChildDocumentsUriUsingTree(tree, id), columns, null, null, null)?.use { c ->
                while (c.moveToNext()) {
                    val (child, title, type) = Triple(c.getString(0), "$path/${c.getString(1).replace('/', '_')}", c.getString(2))
                    if (type == Document.MIME_TYPE_DIR) { pending.addLast(child to title); continue }
                    val uri = DocumentsContract.buildDocumentUriUsingTree(tree, child)
                    found += if (c.getLong(3) > 0) Item(uri, title, c.getLong(3), c.getLong(4) / 1000, type) else describe(context, uri).copy(name = title)
                    if (found.size > MOST) throw IOException("la carpeta tiene más de $MOST archivos")
                }
            }
        }
        if (found.isEmpty()) throw IOException("la carpeta está vacía")
        found
    }

    /**
     * Envía y se ocupa del permiso: el que da otra app caduca al cerrarse la pantalla que lo recibió, así que
     * Nexo se lo concede a sí mismo hasta que el envío acaba.
     */
    suspend fun send(context: Context, device: String, items: List<Item>): Long {
        val app = context.applicationContext
        val lent = items.map { it.uri }.filter { it.scheme == ContentResolver.SCHEME_CONTENT }
        withContext(Dispatchers.IO) {
            for (uri in lent) runCatching { app.grantUriPermission(app.packageName, uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) }
        }
        val id = App.nexo.send(device, items)
        scope.launch {
            App.nexo.state.filterNotNull().first { s -> s.transfers.none { it.id == id && it.live } }
            for (uri in lent) runCatching { app.revokeUriPermission(app.packageName, uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) }
            for (item in items) if (item.uri.scheme == ContentResolver.SCHEME_FILE) item.uri.path?.let { File(it).delete() }
        }
        return id
    }

    /** Dos fotos de álbumes distintos pueden llamarse igual. */
    private fun unique(items: List<Item>): List<Item> {
        val seen = mutableSetOf<String>()
        return items.map { item ->
            var name = item.name
            var n = 2
            while (!seen.add(name)) {
                val dot = item.name.lastIndexOf('.').takeIf { it > 0 } ?: item.name.length
                name = "${item.name.take(dot)} (${n++})${item.name.drop(dot)}"
            }
            item.copy(name = name)
        }
    }
}
