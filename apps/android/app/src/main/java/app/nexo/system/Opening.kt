package app.nexo.system

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import android.webkit.MimeTypeMap
import androidx.core.content.FileProvider
import app.nexo.App
import java.io.File

/** Abrir lo recibido: el archivo en su app o, si son varios, su carpeta. */
object Opening {
    fun intent(context: Context, paths: List<String>): Intent {
        val one = paths.singleOrNull()?.let(::File)
        val intent = if (one != null && one.isFile) {
            val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(one.extension.lowercase()) ?: "*/*"
            Intent(Intent.ACTION_VIEW).setDataAndType(uri(context, one), type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        } else {
            folder(one ?: App.nexo.received)
        }
        return intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }

    /** Lanza si no hay ninguna app que sepa abrirlo. */
    fun open(context: Context, paths: List<String>) = context.startActivity(intent(context, paths))

    fun uri(context: Context, file: File): Uri = FileProvider.getUriForFile(context, "${context.packageName}.archivos", file)

    private fun folder(dir: File): Intent {
        val id = "primary:Download/NexoDrop" + dir.path.removePrefix(App.nexo.received.path)
        val uri = DocumentsContract.buildDocumentUri("com.android.externalstorage.documents", id)
        return Intent(Intent.ACTION_VIEW).setDataAndType(uri, DocumentsContract.Document.MIME_TYPE_DIR)
    }
}
