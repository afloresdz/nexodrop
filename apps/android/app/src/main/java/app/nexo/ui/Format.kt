package app.nexo.ui

import app.nexo.engine.Transfer
import app.nexo.engine.TransferState
import java.text.DateFormat
import java.text.NumberFormat
import java.util.Date
import java.util.Locale
import kotlin.math.ceil
import kotlin.math.roundToLong

private val spanish = Locale.forLanguageTag("es-ES")
private fun number(n: Double, digits: Int) = NumberFormat.getInstance(spanish).apply { maximumFractionDigits = digits }.format(n)

fun bytes(n: Long): String {
    val units = listOf("B", "KB", "MB", "GB", "TB")
    var v = n.toDouble()
    var i = 0
    while (v >= 1000 && i < units.lastIndex) { v /= 1000; i++ }
    return if (i < 2) "${v.roundToLong()} ${units[i]}" else "${number(v, 1)} ${units[i]}"
}

fun remaining(t: Transfer): String {
    if (t.rate <= 0 || t.state != TransferState.active) return ""
    val s = ceil((t.size - t.done).toDouble() / t.rate).toLong()
    return when {
        s < 60 -> "$s s"
        s < 3600 -> "${(s + 59) / 60} min"
        else -> "${number(s / 3600.0, 1)} h"
    }
}

fun ago(at: Long, now: Long): String {
    val m = (now - at) / 60_000
    return when {
        m < 1 -> "ahora"
        m < 60 -> "hace $m min"
        m < 24 * 60 -> DateFormat.getTimeInstance(DateFormat.SHORT, spanish).format(Date(at))
        else -> DateFormat.getDateInstance(DateFormat.SHORT, spanish).format(Date(at))
    }
}

/** Lo que se cuenta de un envío debajo de su nombre. */
fun detail(t: Transfer): String = when (t.state) {
    TransferState.waiting -> "Esperando respuesta"
    TransferState.active -> listOf("${t.percent} %", remaining(t)).filter(String::isNotEmpty).joinToString(", quedan ")
    TransferState.done -> if (t.files > 1) "${t.files} archivos, ${bytes(t.size)}" else bytes(t.size)
    TransferState.declined -> "Rechazado"
    TransferState.cancelled -> "Cancelado"
    TransferState.failed -> t.error?.replaceFirstChar(Char::uppercase) ?: "No se completó"
}

fun extension(name: String) = Regex("""\.([A-Za-z0-9]{1,5})$""").find(name)?.groupValues?.get(1)?.lowercase().orEmpty()
fun isImage(name: String) = extension(name) in setOf("jpg", "jpeg", "png", "webp", "gif", "heic", "heif", "avif")
fun isLink(text: String) = Regex("""https?://\S+""", RegexOption.IGNORE_CASE).matches(text.trim())

/** «Torre», «Torre y Pixel», «Torre, Pixel y 3 más». */
fun names(list: List<String>) = when (list.size) {
    0, 1 -> list.firstOrNull().orEmpty()
    2 -> "${list[0]} y ${list[1]}"
    3 -> "${list[0]}, ${list[1]} y ${list[2]}"
    else -> "${list[0]}, ${list[1]} y ${list.size - 2} más"
}
