package app.nexo.ui

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PageSize
import androidx.compose.foundation.pager.PagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import androidx.compose.ui.util.lerp
import app.nexo.R
import app.nexo.engine.Device
import app.nexo.engine.Drawn
import app.nexo.engine.Form
import app.nexo.engine.Headset
import app.nexo.engine.Me
import app.nexo.engine.Snapshot
import app.nexo.engine.Transfer
import app.nexo.engine.TransferState
import kotlin.math.absoluteValue
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** Lo que se puede poner sobre la mesa. */
sealed interface Item {
    val key: String

    data class Other(val d: Device) : Item { override val key get() = d.id }
    data class Mine(val me: Me) : Item { override val key get() = me.id }
    data class Cans(val h: Headset) : Item { override val key get() = h.address }
}

/** Primero los demás equipos, que es a quien se manda; los cascos, detrás del que los tiene; este móvil, al final. */
fun Snapshot.items(): List<Item> {
    val worn = headsets.groupBy { it.on }
    fun cans(id: String?) = worn[id].orEmpty().map { Item.Cans(it) }
    return buildList {
        for (d in devices) { add(Item.Other(d)); addAll(cans(d.id)) }
        add(Item.Mine(me)); addAll(cans(me.id))
        for (h in headsets) if (none { it.key == h.address }) add(Item.Cans(h))
    }
}

/** El que está en el centro es con el que se trabaja; los de al lado asoman. */
@Composable
fun Stage(s: Snapshot, items: List<Item>, pager: PagerState, thrown: Thrown?, height: Dp, open: (Item) -> Unit) {
    val scope = rememberCoroutineScope()
    BoxWithConstraints(Modifier.fillMaxWidth().height(height)) {
        val wide = maxWidth
        val page = if (wide > 600.dp) 340.dp else wide * .74f
        HorizontalPager(
            pager, Modifier.fillMaxSize(), PaddingValues(horizontal = (maxWidth - page) / 2), PageSize.Fixed(page),
            beyondViewportPageCount = 2, key = { items.getOrNull(it)?.key ?: it }, verticalAlignment = Alignment.Bottom,
        ) { i ->
            val item = items.getOrNull(i) ?: return@HorizontalPager
            val room = DpSize(page * 1.02f, height - CAPTION - 20.dp)
            Column(
                Modifier.fillMaxSize().clickable(remember { MutableInteractionSource() }, null) {
                    if (pager.currentPage == i) open(item) else scope.launch { pager.animateScrollToPage(i) }
                },
                Arrangement.Bottom, Alignment.CenterHorizontally,
            ) {
                // Los vecinos se arriman para que siempre asome un trozo: así se ve que hay más.
                val width = when (item) {
                    is Item.Other -> art(drawing(item.d)); is Item.Mine -> art(drawing(item.me)); is Item.Cans -> art(cans(item.h))
                }.shown(room).width
                val pull = if (wide > 600.dp) 0.dp else page - width * .36f - wide / 2 + PEEK
                val offset = { (pager.currentPage - i) + pager.currentPageOffsetFraction }
                val away = { offset().absoluteValue.coerceIn(0f, 1f) }
                Box(
                    Modifier.bleed(BLEED).graphicsLayer {
                        val k = lerp(1f, .72f, away())
                        scaleX = k; scaleY = k; alpha = lerp(1f, .5f, away())
                        translationX = pull.toPx() * offset().coerceIn(-1f, 1f)
                        transformOrigin = TransformOrigin(.5f, 1 - BLEED.toPx() / size.height)
                    }.padding(BLEED),
                    Alignment.Center,
                ) {
                    when (item) {
                        is Item.Other -> OnTable(item.d, item.d.online, room, s.transfers.filter { it.device == item.d.id })
                        is Item.Mine -> OnTable(item.me, true, room, emptyList())
                        is Item.Cans -> cans(item.h).let { name ->
                            Box(contentAlignment = Alignment.Center) {
                                Shot(name, art(name).shown(room))
                                if (item.h.moving) Box(Modifier.size(64.dp).background(Color(0x8C000000), CircleShape), Alignment.Center) { Ring(null, 40.dp) }
                            }
                        }
                    }
                    if (thrown?.to == item.key) Fall(thrown)
                }
                Caption(item, s, Modifier.graphicsLayer { alpha = 1f - away() * 1.6f })
            }
        }
    }
}

private val CAPTION = 92.dp
private val PEEK = 34.dp
private val BLEED = 48.dp

/** Deja sitio alrededor para las sombras sin que cuente en la composición: una capa translúcida recorta lo que se sale. */
private fun Modifier.bleed(by: Dp) = layout { child, limits ->
    val px = by.roundToPx()
    val m = child.measure(limits.offset(2 * px, 2 * px))
    layout(m.width - 2 * px, m.height - 2 * px) { m.place(-px, -px) }
}

/** Tan grande como quepa, pero sin que un móvil acabe del tamaño de un portátil. */
private fun Art.shown(room: DpSize): DpSize = fit(minOf(room.width, (w * 1.22f).dp), minOf(room.height, (h * 1.22f).dp))

@Composable
private fun OnTable(d: Drawn, online: Boolean, room: DpSize, transfers: List<Transfer>) {
    val name = drawing(d)
    val now = transfers.find { it.live }
    // Al terminar un envío, la pantalla lo celebra un momento.
    var last by remember { mutableStateOf<Long?>(null) }
    var done by remember { mutableStateOf(false) }
    LaunchedEffect(now?.id, transfers.firstOrNull()?.state) {
        if (now != null) { last = now.id; done = false; return@LaunchedEffect }
        val ended = transfers.find { it.id == last } ?: return@LaunchedEffect
        last = null
        if (ended.state == TransferState.done) done = true
    }
    // Aparte, para que un cambio en la lista no deje la marca puesta.
    LaunchedEffect(done) { if (done) { delay(1900); done = false } }
    val color = Skins.color(d.key)
    Shot(name, art(name).shown(room), if (online) Modifier.glow(color) else Modifier, if (online) Skins.of(d.key) else null) {
        BoxWithConstraints(Modifier.fillMaxSize(), Alignment.Center) {
            val side = minOf(maxWidth, maxHeight) * .56f
            if (now != null) Veil { Ring(if (now.state == TransferState.waiting) null else now.percent, minOf(side, 104.dp)) }
            AnimatedVisibility(done && now == null, Modifier.fillMaxSize(), fadeIn(), fadeOut()) {
                Veil { Box(Modifier.animateEnterExit(scaleIn(tween(320), .4f)).size(minOf(side, 72.dp)).background(Color.White, CircleShape), Alignment.Center) { Icon(R.drawable.ic_check, 28.dp, color) } }
            }
        }
    }
}

@Composable
private fun Veil(content: @Composable BoxScope.() -> Unit) = Box(Modifier.fillMaxSize().background(Color(0x66000000)), Alignment.Center, content = content)

@Composable
private fun Caption(item: Item, s: Snapshot, modifier: Modifier) {
    val (name, note) = when (item) {
        is Item.Other -> item.d.name to when { !item.d.trusted -> "Cerca de aquí"; item.d.online -> item.d.via?.label ?: item.d.platform.label; else -> "Desconectado" }
        is Item.Mine -> item.me.name to if (item.me.form == Form.tablet) "Esta tableta" else "Este móvil"
        is Item.Cans -> item.h.name to when {
            item.h.moving -> "Cambiando de equipo"
            item.h.on == null -> "Sin conectar"
            item.h.on == s.me.id -> "Suenan en este móvil"
            else -> "Suenan en ${s.nameOf(item.h.on)}"
        }
    }
    val (level, charging) = when (item) {
        is Item.Other -> (if (item.d.online) item.d.battery else null) to item.d.charging
        is Item.Mine -> item.me.battery to item.me.charging
        is Item.Cans -> item.h.battery to false
    }
    Column(modifier.height(CAPTION).padding(top = 26.dp).semantics(true) { contentDescription = listOfNotNull(name, note, level?.let { "batería al $it %" }).joinToString(", ") }, horizontalAlignment = Alignment.CenterHorizontally) {
        Line(name, Type.name)
        Spacer(Modifier.height(3.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalAlignment = Alignment.CenterVertically) {
            Line(note, Type.small, if (item is Item.Other && !item.d.trusted) C.tint else C.soft)
            if (level != null) Battery(level, charging)
        }
    }
}

/** El archivo elegido sube y cae dentro de la pantalla del equipo. */
class Thrown(val to: String, val title: String, val files: Int, val end: () -> Unit)

@Composable
private fun Fall(t: Thrown) {
    val at = remember(t) { Animatable(0f) }
    LaunchedEffect(t) { at.animateTo(1f, tween(620, easing = CubicBezierEasing(.4f, 0f, .3f, 1f))); t.end() }
    FileIcon(t.title, t.files, 82.dp, Modifier.graphicsLayer {
        val p = at.value
        translationY = lerp(330.dp.toPx(), 0f, p)
        rotationZ = lerp(0f, -8f, (p * 2).coerceAtMost(1f)) * (1 - p)
        val k = if (p < .5f) 1.1f else lerp(1.1f, .1f, (p - .5f) * 2)
        scaleX = k; scaleY = k
        alpha = if (p < .8f) 1f else lerp(1f, 0f, (p - .8f) * 5)
    })
}
