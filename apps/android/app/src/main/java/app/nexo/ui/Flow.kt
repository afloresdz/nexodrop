package app.nexo.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.toRect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import app.nexo.engine.Transfer

/** Los mismos tramos en que lo parte el motor. */
const val STRETCHES = 60

/**
 * La transferencia dibujada: a lo ancho, cuánto ha pasado; a lo alto, a qué velocidad iba en ese momento.
 * Con el dedo encima se lee la de cualquier tramo: [seen] es el que se está mirando.
 */
@Composable
fun Flow(t: Transfer, seen: Int?, modifier: Modifier = Modifier, see: (Int?) -> Unit) {
    val (go, track, card, hair) = listOf(C.go, C.track, C.card, C.soft)
    // Entre dos medidas, la punta y la escala se deslizan en vez de saltar.
    val glide = tween<Float>(180, easing = LinearEasing)
    val x by animateFloatAsState(if (t.size > 0) t.done.toFloat() / t.size else 0f, glide, label = "avance")
    val y by animateFloatAsState(t.rate.toFloat(), glide, label = "velocidad")
    val top by animateFloatAsState(maxOf(t.rate, t.speeds.maxOrNull() ?: 0, 1).toFloat(), glide, label = "escala")
    Canvas(
        modifier.fillMaxWidth().height(62.dp)
            .semantics {
                contentDescription = listOf(speed(t.rate), remaining(t).let { if (it.isEmpty()) "" else "quedan $it" }).filter(String::isNotEmpty).joinToString(", ")
                progressBarRangeInfo = ProgressBarRangeInfo(t.percent / 100f, 0f..1f)
            }
            .pointerInput(t.id) {
                awaitEachGesture {
                    var at = awaitFirstDown(requireUnconsumed = false)
                    // Si el gesto resulta ser desplazar la lista, la lista se lo queda.
                    while (at.pressed && !at.isConsumed) {
                        see((at.position.x / size.width * STRETCHES).toInt().coerceIn(0, STRETCHES - 1))
                        at = awaitPointerEvent().changes.firstOrNull { it.id == at.id } ?: break
                    }
                    see(null)
                }
            },
    ) {
        val bar = 5.dp.toPx()
        val r = CornerRadius(bar)
        val base = size.height - bar
        val head = 6.dp.toPx() // Sitio para la punta.
        fun up(v: Float) = base - (base - head) * (v / top).coerceIn(0f, 1f)
        fun mid(i: Int) = (i + .5f) / STRETCHES * size.width

        val end = Offset(size.width * x, up(y))
        // Lo que ya estaba de un intento anterior vale 0: ahí no hay velocidad que contar.
        val from = t.speeds.indexOfFirst { it > 0 }
        if (from >= 0) {
            val start = from.toFloat() / STRETCHES * size.width
            val pts = (from until t.speeds.lastIndex).map { Offset(mid(it), up(t.speeds[it].toFloat())) }.filter { it.x < end.x }
            val line = listOf(Offset(start, pts.firstOrNull()?.y ?: end.y)) + pts + end
            // Curvas por los puntos medios: suavizan sin pasarse nunca de lo medido.
            fun Path.trace() {
                for (i in 1 until line.lastIndex) {
                    val (p, next) = line[i] to line[i + 1]
                    quadraticTo(p.x, p.y, (p.x + next.x) / 2, (p.y + next.y) / 2)
                }
                lineTo(end.x, end.y)
            }
            val area = Path().apply { moveTo(start, base); lineTo(line[0].x, line[0].y); trace(); lineTo(end.x, base); close() }
            drawPath(area, Brush.verticalGradient(listOf(go.copy(alpha = .34f), go.copy(alpha = .06f)), head, base))
            drawPath(Path().apply { moveTo(line[0].x, line[0].y); trace() }, go, style = Stroke(2.dp.toPx(), cap = StrokeCap.Round, join = StrokeJoin.Round))
        }

        clipPath(Path().apply { addRoundRect(RoundRect(Size(size.width, bar).toRect().translate(0f, base), r)) }) {
            drawRect(track, Offset(0f, base), Size(size.width, bar))
            drawRect(go, Offset(0f, base), Size(size.width * x, bar))
        }

        val dot = seen?.let { t.stretch(it) }?.let { (i, v) -> Offset(mid(i).coerceAtMost(end.x), up(v.toFloat())) }
        if (dot != null) drawLine(hair, Offset(dot.x, 0f), Offset(dot.x, base), 1.dp.toPx())
        if (from >= 0) (dot ?: end).let { drawCircle(card, 6.5.dp.toPx(), it); drawCircle(go, 4.5.dp.toPx(), it) }
    }
}

/** El tramo más cercano al que se señala de los que ya han pasado, y su velocidad. */
fun Transfer.stretch(at: Int): Pair<Int, Long>? {
    val i = at.coerceAtMost(speeds.lastIndex)
    return speeds.getOrNull(i)?.takeIf { it > 0 }?.let { i to it }
}
