package app.nexo.ui

import android.graphics.BitmapFactory
import android.net.Uri
import android.util.Size
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.core.net.toUri
import app.nexo.App
import app.nexo.R
import app.nexo.engine.Clip
import app.nexo.engine.Snapshot
import app.nexo.engine.Transfer
import app.nexo.engine.TransferState
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** Miniatura de una imagen; mientras carga, o si no se puede, nada. */
@Composable
fun thumbnail(key: Any?, load: suspend (android.content.Context) -> android.graphics.Bitmap?): ImageBitmap? {
    val context = LocalContext.current
    return produceState<ImageBitmap?>(null, key) {
        value = key?.let { withContext(Dispatchers.IO) { runCatching { load(context) }.getOrNull() } }?.asImageBitmap()
    }.value
}

@Composable
fun uriThumbnail(uri: Uri?, px: Int): ImageBitmap? = thumbnail(uri) { c ->
    if (uri?.scheme == "file") decode(File(uri.path!!).readBytes(), px) else c.contentResolver.loadThumbnail(uri!!, Size(px, px), null)
}

private fun decode(raw: ByteArray, px: Int): android.graphics.Bitmap? {
    val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(raw, 0, raw.size, o)
    o.inSampleSize = Integer.highestOneBit(maxOf(1, minOf(o.outWidth, o.outHeight) / px))
    o.inJustDecodeBounds = false
    return BitmapFactory.decodeByteArray(raw, 0, raw.size, o)
}

@Composable
private fun Tile(size: Dp, color: Color, content: @Composable () -> Unit) =
    Box(Modifier.size(size).clip(RoundedCornerShape(14.dp)).background(color), Alignment.Center) { content() }

@Composable
private fun Card(modifier: Modifier, enabled: Boolean, onClick: () -> Unit, content: @Composable () -> Unit) {
    val shape = RoundedCornerShape(20.dp)
    Box(
        modifier.fillMaxWidth().shadow(if (C.dark) 0.dp else 10.dp, shape, spotColor = Color(0x30000000), ambientColor = Color(0x18000000))
            .press(shape, enabled, onClick = onClick).background(C.card).border(.6.dp, C.line, shape),
    ) { content() }
}

/** Un envío: qué es, cómo va y, si ya ha llegado, se abre al tocarlo. */
@Composable
fun FileCard(t: Transfer, now: Long, modifier: Modifier = Modifier, open: () -> Unit, cancel: () -> Unit) {
    val ready = t.state == TransferState.done && !t.outgoing && t.paths.isNotEmpty()
    val photo = t.paths.firstOrNull()?.takeIf { ready && t.files == 1 && isImage(it) }
    val thumb = uriThumbnail(photo?.let { File(it).toUri() }, 160)
    Card(modifier, ready, open) {
        Column(Modifier.padding(12.dp)) {
            Row(horizontalArrangement = Arrangement.spacedBy(14.dp), verticalAlignment = Alignment.CenterVertically) {
                if (thumb != null) Image(thumb, null, Modifier.size(54.dp).clip(RoundedCornerShape(14.dp)), contentScale = ContentScale.Crop)
                else Box(Modifier.size(54.dp), Alignment.Center) { FileIcon(t.title, t.files, 50.dp) }
                Column(Modifier.weight(1f), Arrangement.spacedBy(1.dp)) {
                    Line(t.title + if (t.files > 1 && '.' in t.title) " y ${t.files - 1} más" else "", Type.strong)
                    if (t.state != TransferState.active) Line(detail(t), Type.small, if (t.state == TransferState.failed) C.bad else C.soft, lines = 2)
                    if (!t.live) Line("${if (t.outgoing) "A" else "De"} ${t.deviceName}, ${ago(t.at, now)}", Type.small, C.soft)
                    else Line("${if (t.outgoing) "A" else "De"} ${t.deviceName}", Type.small, C.soft)
                }
                if (t.live) RoundButton(R.drawable.ic_x, "Cancelar ${t.title}", size = 38.dp, ink = C.soft, onClick = cancel)
                else if (ready) Icon(if (t.files == 1) R.drawable.ic_arrow_square_out else R.drawable.ic_folder_open, 20.dp, C.soft, Modifier.padding(end = 6.dp))
            }
            if (t.state == TransferState.waiting) Bar(null, Modifier.padding(top = 12.dp, start = 2.dp, end = 2.dp, bottom = 2.dp))
            if (t.state == TransferState.active) Column(Modifier.padding(start = 4.dp, end = 4.dp, top = 4.dp, bottom = 3.dp)) {
                var seen by remember { mutableStateOf<Int?>(null) }
                val mark = seen?.let(t::stretch)
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                    Line("${t.percent} %", Type.figure)
                    Column(horizontalAlignment = Alignment.End) {
                        Line(speed(mark?.second ?: t.rate), Type.strong)
                        Line(when {
                            mark != null -> "Al ${(mark.first * 100 + 50) / STRETCHES} %"
                            else -> remaining(t).let { if (it.isEmpty()) detail(t) else "Quedan $it" }
                        }, Type.small, C.soft)
                    }
                }
                Flow(t, seen, Modifier.padding(top = 2.dp)) { seen = it }
            }
        }
    }
}

/** Algo copiado en cualquiera de los equipos. Al tocarlo se vuelve a copiar. */
@Composable
fun ClipCard(c: Clip, s: Snapshot, now: Long, modifier: Modifier = Modifier, copy: () -> Unit) {
    val text = c.text.trim()
    val link = isLink(text)
    val color = remember(text) { Regex("#([0-9a-fA-F]{6})").matchEntire(text)?.let { Color(0xFF000000 or it.groupValues[1].toLong(16)) } }
    val image = if (c.image != null) thumbnail(c.id) { App.nexo.clipImage(c.id)?.let { decode(it, 200) } } else null
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) { if (copied) { delay(1600); copied = false } }
    Card(modifier, true, { copied = true; copy() }) {
        Row(Modifier.padding(12.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
            when {
                image != null -> Image(image, null, Modifier.size(54.dp).clip(RoundedCornerShape(14.dp)), contentScale = ContentScale.Crop)
                color != null -> Tile(54.dp, color) {}
                else -> Tile(54.dp, if (link) Skins.color(c.origin) else C.fill) {
                    Icon(if (link) R.drawable.ic_link_simple else R.drawable.ic_clipboard_text, 24.dp, if (link) Color.White else C.soft)
                }
            }
            Column(Modifier.weight(1f), Arrangement.spacedBy(1.dp)) {
                val site = if (link) text.toUri() else null
                Line(site?.host?.removePrefix("www.") ?: if (c.image != null) "Imagen copiada" else text, Type.strong, lines = if (link || c.image != null) 1 else 2)
                val more = site?.path?.trim('/')?.ifEmpty { null } ?: c.image?.let { (w, h) -> "$w × $h" }
                if (more != null) Line(more, Type.small, C.soft)
                Line("${if (c.origin == s.me.id) "Este móvil" else s.nameOf(c.origin).ifEmpty { "Otro equipo" }}, ${ago(c.at, now)}", Type.small, C.soft)
            }
            Icon(if (copied) R.drawable.ic_check else R.drawable.ic_copy, 20.dp, if (copied) C.good else C.soft, Modifier.padding(end = 6.dp))
        }
    }
}
