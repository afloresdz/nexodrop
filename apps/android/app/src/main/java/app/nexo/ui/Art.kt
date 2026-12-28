package app.nexo.ui

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas as NativeCanvas
import android.graphics.Paint
import android.graphics.Path as NativePath
import android.graphics.RectF
import android.util.LruCache
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalInspectionMode
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.min
import app.nexo.engine.Drawn
import app.nexo.engine.Form
import app.nexo.engine.Headset
import app.nexo.engine.Platform
import app.nexo.engine.Snapshot
import kotlin.math.roundToInt
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** Medidas de un dibujo, en % de la imagen: el cuerpo del aparato, sin la sombra, y el hueco de la pantalla. */
@Serializable
class Art(
    /** Ancho natural del aparato junto a los demás. */
    val w: Float,
    val ratio: Float, val body: List<Float>, val screen: List<Float>? = null, val clip: List<Float>? = null,
) {
    val bodyRatio get() = body[2] / body[3] * ratio
    /** Alto natural, para que un móvil se vea más pequeño que un portátil. */
    val h get() = w / bodyRatio
}

/** Los dibujos del escritorio, que la app lleva dentro. */
object Gallery {
    @Volatile private var info: Map<String, Art>? = null
    private val cache = object : LruCache<String, Bitmap>(48 * 1024) {
        override fun sizeOf(key: String, value: Bitmap) = value.byteCount / 1024
    }

    fun all(context: Context): Map<String, Art> = info ?: synchronized(this) {
        info ?: context.assets.open("art.json").bufferedReader().use { Json.decodeFromString<Map<String, Art>>(it.readText()) }.also { info = it }
    }

    fun cached(name: String, sample: Int): Bitmap? = cache.get("$name/$sample")

    fun load(context: Context, name: String, sample: Int): Bitmap? = cached(name, sample) ?: runCatching {
        val options = BitmapFactory.Options().apply { inSampleSize = sample }
        context.assets.open("$name.webp").use { BitmapFactory.decodeStream(it, null, options) }
    }.getOrNull()?.also { cache.put("$name/$sample", it) }

    /** Dibujo de un equipo. Uno con una versión más nueva puede decir una familia que aquí no existe. */
    fun drawing(context: Context, d: Drawn): String = when {
        d.look in all(context) -> d.look
        d.form == Form.phone -> if (d.platform == Platform.ios) "phone-ios" else "phone-android"
        else -> d.form.name
    }

    fun cans(context: Context, look: String) = if (look in all(context)) look else "headphones"
}

/** Cada equipo tiene su fondo de pantalla, y de él sale el color de todo lo suyo. */
object Skins {
    private val colors = listOf(0xFF2F62FF, 0xFFFF5A1F, 0xFF0FA678, 0xFFEE2F7B, 0xFF6B7382, 0xFFEDA200).map { Color(it) }
    private val given = HashMap<String, Int>()

    /** Este móvil y sus equipos, siempre en el mismo orden: así conservan su color al volver a abrir la app. */
    fun arrive(s: Snapshot) { of(s.me.id); s.devices.forEach { of(it.id) } }

    /** Por orden de llegada, para que dos equipos a la vista no coincidan. */
    fun of(id: String): Int = synchronized(given) { given.getOrPut(id) { given.size } % colors.size }
    fun color(id: String) = colors[of(id)]
}

@Composable
fun art(name: String): Art = LocalContext.current.let { c -> remember(name) { Gallery.all(c).let { it[name] ?: it.getValue("desktop") } } }

@Composable
fun drawing(d: Drawn): String = LocalContext.current.let { c -> remember(d.look, d.form, d.platform) { Gallery.drawing(c, d) } }

@Composable
fun cans(h: Headset): String = LocalContext.current.let { c -> remember(h.look) { Gallery.cans(c, h.look) } }

/** Tamaño con el que un aparato cabe en un hueco. */
fun Art.fit(w: Dp, h: Dp): DpSize = min(h, w / bodyRatio).let { DpSize(it * bodyRatio, it) }

@Composable
private fun picture(name: String?, sample: Int): ImageBitmap? {
    name ?: return null
    val context = LocalContext.current
    Gallery.cached(name, sample)?.let { return remember(it) { it.asImageBitmap() } }
    if (LocalInspectionMode.current) return null
    val loaded by produceState<ImageBitmap?>(null, name, sample) {
        value = withContext(Dispatchers.IO) { Gallery.load(context, name, sample) }?.asImageBitmap()
    }
    return loaded
}

private class ScreenShape(val points: List<Float>) : Shape {
    override fun createOutline(size: Size, layoutDirection: LayoutDirection, density: Density) =
        androidx.compose.ui.graphics.Outline.Generic(outline(points, Rect(Offset.Zero, size)))
}

private fun outline(points: List<Float>, box: Rect) = Path().apply {
    for (i in points.indices step 2) {
        val x = box.left + points[i] / 100 * box.width
        val y = box.top + points[i + 1] / 100 * box.height
        if (i == 0) moveTo(x, y) else lineTo(x, y)
    }
    close()
}

/**
 * Un aparato renderizado. Ocupa lo que mide su cuerpo; la sombra sobresale.
 * [skin] es el fondo de la pantalla encendida, o `null` si está apagada; [screen] se pinta encima de ella.
 */
@Composable
fun Shot(name: String, size: DpSize, modifier: Modifier = Modifier, skin: Int? = null, screen: (@Composable BoxScope.() -> Unit)? = null) {
    val a = art(name)
    // Las imágenes miden unos 3 px por punto a tamaño natural: en miniatura basta con la mitad o un cuarto.
    val sample = when { size.width < 40.dp -> 4; size.width < 100.dp || size.width.value <= a.w * .5f -> 2; else -> 1 }
    val image = picture(name, sample)
    val wall = picture(skin?.takeIf { a.screen != null }?.let { "fondo-$it" }, sample)
    val path = remember { arrayOfNulls<Any>(2) }
    Box(modifier.size(size)) {
        Canvas(Modifier.matchParentSize()) {
            val full = Size(this.size.width * 100 / a.body[2], this.size.height * 100 / a.body[3])
            val origin = Offset(-a.body[0] / 100 * full.width, -a.body[1] / 100 * full.height)
            val hole = a.screen?.let { (x, y, w, h) -> Rect(origin + Offset(x / 100 * full.width, y / 100 * full.height), Size(w / 100 * full.width, h / 100 * full.height)) }
            if (hole != null && image != null) {
                if (path[0] != hole) { path[0] = hole; path[1] = a.clip?.let { outline(it, hole) } ?: Path().apply { addRect(hole) } }
                clipPath(path[1] as Path) {
                    drawRect(Brush.linearGradient(listOf(Color(0xFF1B1B1F), Color(0xFF060607)), hole.topLeft, hole.bottomRight), hole.topLeft, hole.size)
                    if (wall != null) {
                        // Como `object-fit: cover`.
                        val k = maxOf(hole.width / wall.width, hole.height / wall.height)
                        val part = IntSize((hole.width / k).roundToInt().coerceAtMost(wall.width), (hole.height / k).roundToInt().coerceAtMost(wall.height))
                        drawImage(wall, IntOffset((wall.width - part.width) / 2, (wall.height - part.height) / 2), part, hole.topLeft.round(), hole.size.round())
                    }
                    drawRect(Brush.linearGradient(0f to Color(0x29FFFFFF), .38f to Color(0x08FFFFFF), .384f to Color.Transparent, 1f to Color.Transparent, start = hole.topLeft, end = hole.bottomRight), hole.topLeft, hole.size)
                }
            }
            if (image != null) drawImage(image, dstOffset = origin.round(), dstSize = full.round(), filterQuality = FilterQuality.High)
        }
        val box = a.screen
        if (screen != null && box != null) {
            val shape = remember(name) { a.clip?.let(::ScreenShape) }
            Box(
                Modifier.layout { measurable, limits ->
                    val fw = limits.maxWidth * 100 / a.body[2]
                    val fh = limits.maxHeight * 100 / a.body[3]
                    val inner = measurable.measure(Constraints.fixed((box[2] / 100 * fw).roundToInt(), (box[3] / 100 * fh).roundToInt()))
                    layout(limits.maxWidth, limits.maxHeight) {
                        inner.place(((box[0] - a.body[0]) / 100 * fw).roundToInt(), ((box[1] - a.body[1]) / 100 * fh).roundToInt())
                    }
                }.graphicsLayer { if (shape != null) { this.shape = shape; clip = true } },
                content = screen,
            )
        }
    }
}

private fun Offset.round() = IntOffset(x.roundToInt(), y.roundToInt())
private fun Size.round() = IntSize(width.roundToInt(), height.roundToInt())

@Composable
fun DeviceArt(d: Drawn, w: Dp, h: Dp, modifier: Modifier = Modifier, online: Boolean = true, screen: (@Composable BoxScope.() -> Unit)? = null) {
    val name = drawing(d)
    Shot(name, art(name).fit(w, h), modifier, if (online) remember(d.key) { Skins.of(d.key) } else null, screen)
}

/** El mismo dibujo como mapa de bits, para los avisos y el menú Compartir de Android. */
object ArtBitmap {
    fun of(context: Context, d: Drawn, px: Int): Bitmap = Bitmap.createBitmap(px, px, Bitmap.Config.ARGB_8888).also { draw(context, d, NativeCanvas(it), px * .94f, px.toFloat()) }

    /** Icono adaptable: Android recorta el borde con la forma de cada marca. */
    fun icon(context: Context, d: Drawn): Bitmap {
        val px = (108 * context.resources.displayMetrics.density).roundToInt()
        return Bitmap.createBitmap(px, px, Bitmap.Config.ARGB_8888).also {
            val canvas = NativeCanvas(it)
            canvas.drawColor(0xFFF1F1F4.toInt())
            draw(context, d, canvas, px * .5f, px.toFloat())
        }
    }

    private fun draw(context: Context, d: Drawn, canvas: NativeCanvas, most: Float, side: Float) {
        val name = Gallery.drawing(context, d)
        val a = Gallery.all(context).getValue(name)
        val image = Gallery.load(context, name, 1) ?: return
        val h = minOf(most, most / a.bodyRatio)
        val (fw, fh) = h * a.bodyRatio * 100 / a.body[2] to h * 100 / a.body[3]
        val x = side / 2 - (a.body[0] + a.body[2] / 2) / 100 * fw
        val y = side / 2 - (a.body[1] + a.body[3] / 2) / 100 * fh
        val paint = Paint(Paint.FILTER_BITMAP_FLAG or Paint.ANTI_ALIAS_FLAG)
        a.screen?.let { (sx, sy, sw, sh) ->
            val hole = RectF(x + sx / 100 * fw, y + sy / 100 * fh, x + (sx + sw) / 100 * fw, y + (sy + sh) / 100 * fh)
            val path = NativePath()
            a.clip?.let { p ->
                for (i in p.indices step 2) {
                    val (px, py) = hole.left + p[i] / 100 * hole.width() to hole.top + p[i + 1] / 100 * hole.height()
                    if (i == 0) path.moveTo(px, py) else path.lineTo(px, py)
                }
                path.close()
            } ?: path.addRect(hole, NativePath.Direction.CW)
            canvas.save()
            canvas.clipPath(path)
            Gallery.load(context, "fondo-${Skins.of(d.key)}", 2)?.let { wall ->
                val k = maxOf(hole.width() / wall.width, hole.height() / wall.height)
                val (ww, wh) = wall.width * k to wall.height * k
                canvas.drawBitmap(wall, null, RectF(hole.centerX() - ww / 2, hole.centerY() - wh / 2, hole.centerX() + ww / 2, hole.centerY() + wh / 2), paint)
            }
            canvas.restore()
        }
        canvas.drawBitmap(image, null, RectF(x, y, x + fw, y + fh), paint)
    }
}
