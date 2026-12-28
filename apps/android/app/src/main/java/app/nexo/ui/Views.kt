package app.nexo.ui

import androidx.annotation.DrawableRes
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.findRootCoordinates
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import androidx.compose.ui.zIndex
import app.nexo.R
import app.nexo.engine.Form
import app.nexo.engine.Snapshot
import app.nexo.engine.TransferState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

/** Cómo se colocan los equipos. Los mismos iconos que en el escritorio. */
enum class View(@param:DrawableRes val icon: Int, val label: String) {
    row(R.drawable.ic_devices, "De uno en uno"),
    grid(R.drawable.ic_squares_four, "En cuadrícula"),
    list(R.drawable.ic_list_bullets, "En lista"),
}

@Composable
fun Views(now: View, set: (View) -> Unit) {
    val x by animateDpAsState(44.dp * now.ordinal, spring(.8f, 500f), label = "vista")
    Box(Modifier.background(C.fill, CircleShape).padding(3.dp)) {
        Box(Modifier.offset(x).size(44.dp, 38.dp).shadow(if (C.dark) 0.dp else 3.dp, CircleShape, spotColor = Color(0x40000000)).background(if (C.dark) C.fill2 else C.card, CircleShape))
        Row(Modifier.selectableGroup()) {
            for (v in View.entries) Box(
                Modifier.size(44.dp, 38.dp).clip(CircleShape).selectable(v == now, role = Role.Tab) { set(v) }.semantics { contentDescription = v.label }, Alignment.Center,
            ) { Icon(v.icon, 18.dp, if (v == now) C.ink else C.soft) }
        }
    }
}

/** Al cambiar de vista, cada aparato viaja de su sitio en una al que tiene en la otra. Si no se veía, aparece. */
class Trip(private val scope: CoroutineScope) {
    private val places = HashMap<String, LayoutCoordinates>()
    private var from = emptyMap<String, Rect>()
    private var job: Job? = null
    /** Cuánto llevan andado, de 0 a 1. */
    private var at by mutableFloatStateOf(1f)
    /** Las fichas y los nombres no viajan: aparecen. */
    private var fades by mutableStateOf(false)
    val fade get() = if (fades) at else 1f
    var running by mutableStateOf(false)
        private set

    /** Justo antes de que cambien de sitio. */
    fun start(fades: Boolean = true) {
        from = places.filterValues { it.isAttached }.mapValues { it.value.seen() }
        this.fades = fades
        running = true
        at = 0f
        job?.cancel()
        job = scope.launch {
            animate(0f, 1f, animationSpec = tween(460, easing = CubicBezierEasing(.32f, .72f, 0f, 1f))) { v, _ -> at = v }
            from = emptyMap()
            running = false
        }
    }

    fun move(key: String) = Modifier.layout { child, limits ->
        val m = child.measure(limits)
        layout(m.width, m.height) {
            val to = if (running) coordinates?.seen() else null
            m.placeWithLayer(0, 0) {
                val was = from[key]
                when {
                    at >= 1f || to == null || to.width <= 0f -> {}
                    was == null -> { alpha = at; compositingStrategy = CompositingStrategy.ModulateAlpha }
                    else -> {
                        // En la fila, los vecinos ya están encogidos por fuera.
                        val outer = to.width / m.width
                        val k = lerp(was.width / to.width, 1f, at)
                        scaleX = k; scaleY = k
                        translationX = (was.left - to.left) / outer * (1 - at)
                        translationY = (was.top - to.top) / outer * (1 - at)
                        transformOrigin = TransformOrigin(0f, 0f)
                    }
                }
            }
        }
    }.onPlaced { places[key] = it }

    private fun LayoutCoordinates.seen() = findRootCoordinates().localBoundingBoxOf(this, clipBounds = false)
}

fun Modifier.travel(trip: Trip, key: String) = this then trip.move(key)

/** Aparece poco a poco al cambiar de vista. */
fun Modifier.appear(trip: Trip) = bleed(28.dp).graphicsLayer { alpha = trip.fade }.padding(28.dp)

/** [order] es el de los equipos: si cambia, como cuando unos cascos pasan de uno a otro, también se deslizan. */
@Composable
fun rememberTrip(order: List<String>, view: View): Trip {
    val scope = rememberCoroutineScope()
    val trip = remember { Trip(scope) }
    val last = remember { arrayOf(order) }
    if (last[0] != order) { last[0] = order; if (view != View.row) trip.start(false) }
    return trip
}

/** Lo más que ocupan las fichas en una tableta. */
val SHELF = 980.dp
private val ROUND = 22.dp
private val GAP = 12.dp
/** Lo menos que mide una ficha para que quepan el nombre y la batería. */
private val CELL = 156.dp

/** Todos los equipos a la vez: en fichas o en una lista. Al tocar uno se abre su hoja. */
@Composable
fun Table(s: Snapshot, items: List<Item>, view: View, trip: Trip, thrown: Thrown?, wide: Dp, send: (String) -> Unit, open: (Item) -> Unit) {
    val grid = view == View.grid
    val width = minOf(wide - 32.dp, if (grid) SHELF else 620.dp)
    val columns = if (grid) ((width + GAP) / (CELL + GAP)).toInt().coerceAtLeast(1) else 1
    val cell = (width - GAP * (columns - 1)) / columns
    Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 6.dp), Alignment.TopCenter) {
        Box(Modifier.width(width)) {
            if (!grid) Box(Modifier.matchParentSize().appear(trip).card(RoundedCornerShape(ROUND), C.card.let { Brush.verticalGradient(listOf(it, it)) }))
            Tiles(columns, if (grid) GAP else 0.dp) {
                items.forEachIndexed { i, item ->
                    key(item.key, view) {
                        val touch = remember { MutableInteractionSource() }
                        val down by touch.collectIsPressedAsState()
                        val sunk by animateFloatAsState(if (down) .94f else 1f, spring(stiffness = 700f), label = "toque")
                        val told = item.told(s, grid)
                        val shape = if (grid) RoundedCornerShape(ROUND) else RoundedCornerShape(
                            topStart = if (i == 0) ROUND else 0.dp, topEnd = if (i == 0) ROUND else 0.dp,
                            bottomStart = if (i == items.lastIndex) ROUND else 0.dp, bottomEnd = if (i == items.lastIndex) ROUND else 0.dp,
                        )
                        // La ficha va aparte y debajo de todos los aparatos, para que ninguna tape al que pasa por delante.
                        val line = C.line
                        Box(
                            Modifier.appear(trip).then(if (grid) Modifier.card(shape, Brush.verticalGradient(.38f to C.card, 1f to C.bg)) else Modifier)
                                .clip(shape).clickable(touch, ripple(), role = Role.Button) { open(item) }
                                .drawBehind { if (!grid && i > 0) drawLine(line, Offset(TEXT.toPx(), 0f), Offset(size.width, 0f), 1.dp.toPx()) }
                                .semantics { contentDescription = listOfNotNull(told.name, told.note, told.figure, told.battery?.let { "batería al $it %" }).joinToString(", ") },
                        )
                        val falls = thrown?.takeIf { it.to == item.key }
                        val front = Modifier.zIndex(if (falls != null) 1f else 0f)
                        val figure = @Composable { w: Dp, h: Dp ->
                            Box(Modifier.graphicsLayer { scaleX = sunk; scaleY = sunk }, Alignment.Center) {
                                Figure(item, s, { it.fit(w, h) }, Modifier.travel(trip, item.key))
                                if (falls != null) Fall(falls)
                            }
                        }
                        if (grid) Column(front.padding(start = 7.dp, end = 7.dp, top = 18.dp, bottom = 13.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                            val tall = minOf(cell * .68f, 128.dp)
                            Box(Modifier.height(tall), Alignment.BottomCenter) { figure(cell - 18.dp, tall) }
                            Told(told, Modifier.padding(top = 13.dp).appear(trip), true)
                        } else Row(front.heightIn(min = 72.dp).padding(start = 14.dp, end = 12.dp, top = 9.dp, bottom = 9.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) {
                            Box(Modifier.width(TEXT - 28.dp), Alignment.Center) { figure(TEXT - 32.dp, 50.dp) }
                            Told(told, Modifier.weight(1f).appear(trip), false)
                            if (item is Item.Other && item.d.trusted && item.d.online)
                                RoundButton(R.drawable.ic_paper_plane_tilt, "Enviar archivos a ${told.name}", Modifier.appear(trip), ink = C.tint) { send(item.key) }
                        }
                    }
                }
            }
        }
    }
}

/** Dónde empieza el texto en la lista. */
private val TEXT = 108.dp

@Composable
private fun Modifier.card(shape: Shape, fill: Brush) =
    shadow(if (C.dark) 0.dp else 10.dp, shape, spotColor = Color(0x30000000), ambientColor = Color(0x18000000)).background(fill, shape).border(.6.dp, C.line, shape)

/** Por cada elemento, dos piezas: su ficha y lo que va encima. Las fichas quedan todas debajo. */
@Composable
private fun Tiles(columns: Int, gap: Dp, content: @Composable () -> Unit) = Layout(content) { all, limits ->
    val space = gap.roundToPx()
    val w = (limits.maxWidth - space * (columns - 1)) / columns
    val fronts = all.filterIndexed { i, _ -> i % 2 == 1 }.map { it.measure(Constraints.fixedWidth(w)) }
    val rows = fronts.chunked(columns) { row -> row.maxOf { it.height } }
    val backs = all.filterIndexed { i, _ -> i % 2 == 0 }.mapIndexed { i, it -> it.measure(Constraints.fixed(w, rows[i / columns])) }
    layout(limits.maxWidth, rows.sum() + space * (rows.size - 1).coerceAtLeast(0)) {
        var y = 0
        rows.forEachIndexed { r, h ->
            for (i in r * columns until minOf((r + 1) * columns, fronts.size)) {
                val x = (i % columns) * (w + space)
                backs[i].place(x, y)
                fronts[i].place(x, y + if (columns == 1) (h - fronts[i].height) / 2 else 0, 1f)
            }
            y += h + space
        }
    }
}

/** Lo que se cuenta de cada uno junto a su dibujo. */
private class Told(val name: String, val note: String?, val figure: String? = null, val press: Boolean = false, val battery: Int? = null, val charging: Boolean = false)

private fun Item.told(s: Snapshot, grid: Boolean): Told = when (this) {
    is Item.Other -> {
        val now = s.transfers.find { it.device == d.id && it.live }
        when {
            !d.trusted -> Told(d.name, "Emparejar", press = true)
            now != null -> Told(d.name, if (now.outgoing) "Enviando" else "Recibiendo", if (now.state == TransferState.active) "${now.percent} %" else null)
            !d.online -> Told(d.name, "Desconectado")
            // En una ficha no caben los dos: si no está en la red local, eso va antes que la batería.
            else -> Told(d.name, d.via?.label ?: d.platform.label, battery = d.battery.takeIf { d.via == null || !grid }, charging = d.charging)
        }
    }
    is Item.Mine -> Told(me.name, if (me.form == Form.tablet) "Esta tableta" else "Este móvil", battery = me.battery, charging = me.charging)
    is Item.Cans -> when {
        h.moving -> Told(h.name, "Cambiando de equipo")
        h.on == null -> Told(h.name, "Sin conectar")
        grid -> Told(h.name, if (h.battery == null) "Conectados" else null, battery = h.battery)
        else -> Told(h.name, if (h.on == s.me.id) "En este móvil" else "En ${s.nameOf(h.on)}", battery = h.battery)
    }
}

@Composable
private fun Told(t: Told, modifier: Modifier, centered: Boolean) =
    Column(modifier.clearAndSetSemantics {}, Arrangement.spacedBy(1.dp), if (centered) Alignment.CenterHorizontally else Alignment.Start) {
        Line(t.name, Type.strong)
        // Con letra grande, lo segundo pasa a la línea de abajo.
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp, if (centered) Alignment.CenterHorizontally else Alignment.Start), itemVerticalAlignment = Alignment.CenterVertically) {
            if (t.note != null) Line(t.note, Type.small, if (t.press) C.tint else C.soft)
            if (t.figure != null) Line(t.figure, Type.small)
            if (t.battery != null) Battery(t.battery, t.charging)
        }
    }
