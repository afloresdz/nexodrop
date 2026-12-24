package app.nexo.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.nexo.App
import app.nexo.R
import app.nexo.engine.Device
import app.nexo.engine.Snapshot
import app.nexo.engine.Visibility
import java.net.Inet4Address
import java.net.NetworkInterface
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Buscar equipos: este móvil en el centro y los que van apareciendo alrededor. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AddScreen(s: Snapshot, act: Act, close: () -> Unit) {
    BackHandler(onBack = close)
    val trusted = s.devices.filter { it.trusted }.map { it.id }
    val before = rememberSaveable { trusted }
    // Cierra también si es el otro equipo quien inicia el emparejado.
    LaunchedEffect(trusted) { if (trusted.any { it !in before }) close() }
    LaunchedEffect(Unit) { act.run { App.nexo.setVisibility(Visibility.everyone) } }
    val found = s.devices.filter { !it.trusted }
    var busy by remember { mutableStateOf(false) }
    var manual by rememberSaveable { mutableStateOf(false) }
    var address by rememberSaveable { mutableStateOf("") }
    fun pair(work: suspend () -> Unit) { busy = true; act.run({ busy = false }) { work() } }

    Box(Modifier.fillMaxSize().background(C.card).imePadding()) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.fillMaxWidth().height(470.dp).background(Brush.verticalGradient(listOf(C.fill, Color.Transparent))), Alignment.TopCenter) {
            Waves(Modifier.fillMaxSize())
            FlowRow(Modifier.statusBarsPadding().padding(top = 70.dp, start = 12.dp, end = 12.dp), Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally), Arrangement.spacedBy(8.dp)) {
                for (d in found) Found(d, !busy) { pair { App.nexo.pair(d.id) } }
            }
            DeviceArt(s.me, 200.dp, 128.dp, Modifier.align(Alignment.BottomCenter).padding(bottom = 0.dp))
        }
        Column(Modifier.widthIn(max = 460.dp).navigationBarsPadding().padding(horizontal = 26.dp, vertical = 30.dp), Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally) {
            Title(if (found.isEmpty()) "Buscando equipos cerca" else "Toca el equipo que quieres añadir")
            Note("Abre NexoDrop en el otro equipo, en la misma wifi, y pulsa «Añadir». Este móvil será visible para todos durante diez minutos.")
            Pill("¿No aparece?", after = R.drawable.ic_caret_down) { manual = !manual }
            AnimatedVisibility(manual) {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Note("Algunas redes de empresa y de invitados impiden que los equipos se encuentren. Escribe la dirección que muestra el otro.")
                    val go = { if (address.isNotBlank() && !busy) pair { App.nexo.pairAddress(address.trim()) } }
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                        Field(address, { address = it }, "192.168.1.20:47821", Modifier.weight(1f), KeyboardOptions(autoCorrectEnabled = false, keyboardType = KeyboardType.Uri), go)
                        Pill("Conectar", tone = Tone.main, big = true, enabled = !busy && address.isNotBlank(), onClick = go)
                    }
                    val mine by produceState(emptyList<String>()) { value = addresses() }
                    if (mine.isNotEmpty()) Note("La de este móvil es ${mine.joinToString(" o ") { "$it:${s.me.port}" }}", Modifier.fillMaxWidth())
                }
            }
        }
    }
    Box(Modifier.align(Alignment.TopEnd).statusBarsPadding().padding(12.dp).background(C.card, CircleShape)) { RoundButton(R.drawable.ic_x, "Cerrar", onClick = close) }
    }
}

@Composable
private fun Found(d: Device, enabled: Boolean, pick: () -> Unit) {
    Column(Modifier.width(128.dp).press(RoundedCornerShape(20.dp), enabled, "Emparejar", onClick = pick).padding(vertical = 12.dp, horizontal = 4.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.height(96.dp).padding(bottom = 12.dp), Alignment.BottomCenter) { DeviceArt(d, 116.dp, 84.dp) }
        Line(d.name, Type.strong)
        Line(d.platform.label, Type.small, C.soft)
    }
}

@Composable
private fun Waves(modifier: Modifier) {
    val at = rememberInfiniteTransition(label = "radar").animateFloat(0f, 1f, infiniteRepeatable(tween(3900, easing = LinearEasing)), label = "ondas")
    val color = C.tint
    val fade = Brush.verticalGradient(.78f to Color.Black, 1f to Color.Transparent)
    // Las ondas se pierden al llegar al texto.
    Canvas(modifier.graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)) {
        val center = Offset(size.width / 2, size.height - 64.dp.toPx())
        for (i in 0..2) {
            val p = (at.value + i / 3f) % 1f
            val r = (60 + 330 * (1 - (1 - p) * (1 - p))).dp.toPx()
            val a = if (p < .12f) p / .12f else 1 - (p - .12f) / .88f
            drawCircle(Brush.radialGradient(.55f to Color.Transparent, 1f to color.copy(alpha = .13f * a), center = center, radius = r), r, center)
            drawCircle(color.copy(alpha = .55f * a), r, center, style = Stroke(2.5.dp.toPx()))
        }
        drawRect(fade, blendMode = BlendMode.DstIn)
    }
}

private suspend fun addresses(): List<String> = withContext(Dispatchers.IO) {
    runCatching {
        NetworkInterface.getNetworkInterfaces().toList().filter { it.isUp && !it.isLoopback && !it.name.startsWith("rmnet") && !it.name.startsWith("ccmni") }
            .flatMap { it.inetAddresses.toList() }.filterIsInstance<Inet4Address>().mapNotNull { it.hostAddress }.distinct().take(3)
    }.getOrDefault(emptyList())
}
