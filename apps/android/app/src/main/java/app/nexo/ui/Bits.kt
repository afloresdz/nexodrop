package app.nexo.ui

import androidx.annotation.DrawableRes
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.drawText
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.nexo.R

@Composable
fun Icon(@DrawableRes id: Int, size: Dp = 20.dp, color: Color = C.ink, modifier: Modifier = Modifier) =
    Image(painterResource(id), null, modifier.size(size), colorFilter = ColorFilter.tint(color))

@Composable
fun Line(text: String, style: TextStyle = Type.body, color: Color = C.ink, modifier: Modifier = Modifier, lines: Int = 1) =
    Text(text, modifier, color, style = style, maxLines = lines, overflow = TextOverflow.Ellipsis)

/** Se hunde un poco al tocarlo, como una tecla. */
@Composable
fun Modifier.press(shape: Shape = CircleShape, enabled: Boolean = true, label: String? = null, role: Role = Role.Button, onClick: () -> Unit): Modifier {
    val touch = remember { MutableInteractionSource() }
    val down by touch.collectIsPressedAsState()
    val scale by animateFloatAsState(if (down) .965f else 1f, spring(stiffness = Spring.StiffnessMedium), label = "toque")
    return graphicsLayer { scaleX = scale; scaleY = scale }.clip(shape)
        .clickable(touch, ripple(), enabled, label, role, onClick)
}

enum class Tone { plain, main, bad }

@Composable
fun Pill(text: String, modifier: Modifier = Modifier, @DrawableRes icon: Int? = null, tone: Tone = Tone.plain, big: Boolean = false, enabled: Boolean = true, @DrawableRes after: Int? = null, onClick: () -> Unit) {
    val ink = when (tone) { Tone.main -> C.onAccent; Tone.bad -> C.bad; Tone.plain -> C.ink }
    Row(
        modifier.alpha(if (enabled) 1f else .45f).defaultMinSize(minHeight = if (big) 52.dp else 44.dp).press(enabled = enabled, onClick = onClick)
            .background(if (tone == Tone.main) C.accent else C.fill).padding(horizontal = if (big) 22.dp else 16.dp),
        Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), Alignment.CenterVertically,
    ) {
        if (icon != null) Icon(icon, 17.dp, ink)
        Line(text, Type.strong, ink, Modifier.weight(1f, fill = false))
        if (after != null) Icon(after, 11.dp, ink)
    }
}

@Composable
fun RoundButton(@DrawableRes icon: Int, label: String, modifier: Modifier = Modifier, size: Dp = 44.dp, fill: Color = C.fill, ink: Color = C.ink, onClick: () -> Unit) {
    Box(modifier.size(size).press(onClick = onClick).background(fill).semantics { contentDescription = label }, Alignment.Center) { Icon(icon, size * .44f, ink) }
}

@Composable
fun Battery(level: Int, charging: Boolean, color: Color = C.soft) {
    val ink = if (level < 20 && !charging) C.bad else color
    Row(horizontalArrangement = Arrangement.spacedBy(4.dp), verticalAlignment = Alignment.CenterVertically) {
        Canvas(Modifier.size(21.dp, 10.5.dp)) {
            val r = CornerRadius(3.5.dp.toPx())
            drawRoundRect(ink, Offset(.5.dp.toPx(), .5.dp.toPx()), Size(size.width - 1.dp.toPx(), size.height - 1.dp.toPx()), r, Stroke(1.dp.toPx()))
            val pad = 2.2.dp.toPx()
            drawRoundRect(ink, Offset(pad, pad), Size((size.width - 2 * pad) * maxOf(8, level) / 100, size.height - 2 * pad), CornerRadius(1.5.dp.toPx()))
        }
        if (charging) Icon(R.drawable.ic_lightning, 11.dp, ink)
        Line("$level %", Type.small, ink)
    }
}

/** La N y el nombre completo. Solo en la bienvenida y en «Este móvil»; el resto de la app es de los equipos. */
@Composable
fun Logo(modifier: Modifier = Modifier) = Image(painterResource(R.drawable.logo), "NexoDrop", modifier)

/** Progreso de un envío. Sin porcentaje todavía, da vueltas. */
@Composable
fun Ring(percent: Int?, size: Dp, color: Color = Color.White, track: Color = Color(0x47FFFFFF), text: Boolean = true) {
    val sweep by animateFloatAsState((percent ?: 22) * 3.6f, tween(220), label = "avance")
    val turn = if (percent == null) rememberInfiniteTransition(label = "espera").animateFloat(0f, 360f, infiniteRepeatable(tween(1100, easing = androidx.compose.animation.core.LinearEasing)), label = "giro").value else 0f
    Box(Modifier.size(size), Alignment.Center) {
        Canvas(Modifier.matchParentSize()) {
            val w = this.size.minDimension * .09f
            val at = Offset(w / 2, w / 2)
            val s = Size(this.size.width - w, this.size.height - w)
            drawArc(track, 0f, 360f, false, at, s, style = Stroke(w))
            rotate(turn) { drawArc(color, -90f, sweep, false, at, s, style = Stroke(w, cap = StrokeCap.Round)) }
        }
        if (percent != null && text) Text("$percent", color = color, style = TextStyle(fontSize = (size.value * .3f).sp, fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum", letterSpacing = (-.5).sp))
    }
}

@Composable
fun Bar(percent: Int?, modifier: Modifier = Modifier) {
    val track = C.track
    val color = C.go
    val at by animateFloatAsState((percent ?: 0) / 100f, tween(220), label = "avance")
    val seek = if (percent == null) rememberInfiniteTransition(label = "espera").animateFloat(0f, .7f, infiniteRepeatable(tween(1200, easing = FastOutSlowInEasing), RepeatMode.Reverse), label = "ida y vuelta").value else 0f
    Canvas(modifier.fillMaxWidth().heightIn(5.dp, 5.dp)) {
        val r = CornerRadius(size.height)
        drawRoundRect(track, cornerRadius = r)
        drawRoundRect(color, Offset(size.width * seek, 0f), Size(size.width * if (percent == null) .3f else at, size.height), r)
    }
}

/** Conjunto de filas en una misma tarjeta. */
@Composable
fun Group(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) =
    Column(modifier.fillMaxWidth().clip(RoundedCornerShape(20.dp)).background(C.fill), content = content)

@Composable
fun Entry(title: String, note: String? = null, modifier: Modifier = Modifier, before: (@Composable () -> Unit)? = null, after: (@Composable () -> Unit)? = null, tint: Color = C.ink, enabled: Boolean = true, onClick: (() -> Unit)? = null) {
    Row(
        modifier.fillMaxWidth().alpha(if (enabled) 1f else .5f).then(if (onClick != null) Modifier.clickable(enabled = enabled, onClick = onClick) else Modifier)
            .heightIn(min = 60.dp).padding(horizontal = 16.dp, vertical = 10.dp),
        Arrangement.spacedBy(14.dp), Alignment.CenterVertically,
    ) {
        before?.invoke()
        Column(Modifier.weight(1f)) {
            Line(title, Type.strong, tint, lines = 2)
            if (note != null) Line(note, Type.small, if (tint == C.ink) C.soft else tint, lines = 3)
        }
        after?.invoke()
    }
}

@Composable
fun Toggle(title: String, note: String? = null, on: Boolean, enabled: Boolean = true, set: (Boolean) -> Unit) {
    val x by animateDpAsState(if (on) 20.dp else 0.dp, spring(.75f, 600f), label = "interruptor")
    Entry(
        title, note, Modifier.toggleable(on, enabled, Role.Switch, onValueChange = set), enabled = enabled,
        after = {
            Box(Modifier.size(50.dp, 30.dp).clip(CircleShape).background(if (on) C.accent else C.fill2).padding(3.dp)) {
                Box(Modifier.offset(x).size(24.dp).background(Color.White, CircleShape))
            }
        },
    )
}

@Composable
fun Field(value: String, set: (String) -> Unit, hint: String, modifier: Modifier = Modifier, options: KeyboardOptions = KeyboardOptions.Default, done: () -> Unit) {
    BasicTextField(
        value, set, modifier.fillMaxWidth().semantics { contentDescription = hint }, singleLine = true, textStyle = Type.body.copy(color = C.ink), cursorBrush = SolidColor(C.tint),
        keyboardOptions = options, keyboardActions = KeyboardActions { done() },
        decorationBox = { inner ->
            Box(Modifier.clip(RoundedCornerShape(16.dp)).background(C.fill).heightIn(min = 52.dp).padding(horizontal = 16.dp), Alignment.CenterStart) {
                if (value.isEmpty()) Line(hint, Type.body, C.soft)
                inner()
            }
        },
    )
}

private val tints = buildMap {
    fun put(color: Long, vararg names: String) = names.forEach { this[it] = Color(color) }
    put(0xFF8A3FFC, "mov", "mp4", "mkv", "webm"); put(0xFFEE2F7B, "mp3", "wav", "flac", "m4a", "ogg"); put(0xFFE0312B, "pdf")
    put(0xFFF07A13, "key", "ppt", "pptx", "pages"); put(0xFF2F62FF, "doc", "docx", "odt"); put(0xFF0FA678, "xls", "xlsx", "csv")
    put(0xFF0A95C9, "jpg", "jpeg", "png", "heic", "webp", "gif"); put(0xFF6B7382, "zip", "rar", "7z", "dmg", "exe", "apk")
}

/** Un folio con su extensión, o una carpeta. */
@Composable
fun FileIcon(title: String, files: Int, height: Dp, modifier: Modifier = Modifier) {
    val ext = extension(title)
    val measure = rememberTextMeasurer(4)
    Canvas(modifier.size(height * 64 / 72, height)) {
        val u = size.height / 72
        fun p(build: Path.() -> Unit) = Path().apply(build)
        if (ext.isEmpty()) {
            drawPath(p { moveTo(4*u, 20*u); quadraticTo(4*u, 14*u, 10*u, 14*u); lineTo(24*u, 14*u); quadraticTo(27*u, 14*u, 29*u, 17*u); lineTo(32*u, 20.5f*u); lineTo(54*u, 20.5f*u); quadraticTo(60*u, 20.5f*u, 60*u, 27*u); lineTo(60*u, 40*u); lineTo(4*u, 40*u); close() }, Color(0xFF2C74D8))
            drawRect(Color.White.copy(alpha = .9f), Offset(12*u, 23*u), Size(40*u, 16*u))
            drawRoundRect(Brush.verticalGradient(listOf(Color(0xFF7CC0FF), Color(0xFF3D8FF5)), 26*u, 60*u), Offset(4*u, 26*u), Size(56*u, 34*u), CornerRadius(6*u))
            return@Canvas
        }
        fun sheet() = p { moveTo(14*u, 4*u); lineTo(39*u, 4*u); lineTo(54*u, 19*u); lineTo(54*u, 62*u); quadraticTo(54*u, 68*u, 48*u, 68*u); lineTo(14*u, 68*u); quadraticTo(8*u, 68*u, 8*u, 62*u); lineTo(8*u, 10*u); quadraticTo(8*u, 4*u, 14*u, 4*u); close() }
        if (files > 1) rotate(7f, Offset(32*u, 36*u)) { drawPath(sheet(), Color(0xFFC3C6D0)) }
        drawPath(sheet(), Brush.verticalGradient(listOf(Color.White, Color(0xFFE6E7EC))))
        drawPath(sheet(), Color(0x21000000), style = Stroke(u))
        drawPath(p { moveTo(39*u, 4*u); lineTo(54*u, 19*u); lineTo(43*u, 19*u); quadraticTo(39*u, 19*u, 39*u, 15*u); close() }, Color(0xFFC9CCD6))
        for ((y, end) in listOf(30f to 46f, 37f to 38f)) drawLine(Color(0xFFC9CCD6), Offset(16*u, y*u), Offset(end*u, y*u), 2.5f*u, StrokeCap.Round)
        drawRect(tints[ext] ?: Color(0xFF51586A), Offset(8*u, 46*u), Size(46*u, 15*u))
        val text = measure.measure(ext.uppercase(), TextStyle(Color.White, (10.5f * u).toSp(), FontWeight.Bold))
        drawText(text, topLeft = Offset(31*u - text.size.width / 2f, 53.5f*u - text.size.height / 2f))
    }
}

/** La luz de la pantalla que cae sobre la mesa. */
@Composable
fun Modifier.glow(color: Color, strength: Float = 1f): Modifier {
    val most = C.glow * strength
    return drawBehind {
        val w = size.width * 1.44f
        val h = size.height * .34f
        val at = Offset(size.width / 2, size.height * 1.13f - h / 2)
        drawContext.canvas.save()
        drawContext.transform.scale(1f, h / w, at)
        drawCircle(Brush.radialGradient(listOf(color.copy(alpha = most), Color.Transparent), at, w / 2), w / 2, at)
        drawContext.canvas.restore()
    }
}
