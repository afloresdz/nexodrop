package app.nexo.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.nexo.R
import app.nexo.engine.Kind
import app.nexo.engine.Prompt
import app.nexo.engine.Snapshot

/** Hoja que sube desde abajo y no se cierra sin querer: hay que contestar. */
@Composable
fun Ask(prompt: Prompt?, s: Snapshot, answer: (Prompt, accept: Boolean, mine: Boolean) -> Unit) {
    // Mientras se va, sigue enseñando la última pregunta.
    var last by remember { mutableStateOf(prompt) }
    if (prompt != null) last = prompt
    val focus = LocalFocusManager.current
    LaunchedEffect(prompt?.id) { if (prompt != null) focus.clearFocus() }
    AnimatedVisibility(prompt != null, enter = fadeIn(tween(200)), exit = fadeOut(tween(200))) {
        Box(Modifier.fillMaxSize().background(C.veil).pointerInput(Unit) { detectTapGestures { } })
    }
    AnimatedVisibility(prompt != null, Modifier.fillMaxSize(), slideInVertically(tween(380)) { it }, slideOutVertically(tween(260)) { it }) {
        val p = last ?: return@AnimatedVisibility
        BackHandler(prompt != null) { answer(p, false, false) }
        Box(Modifier.fillMaxSize(), Alignment.BottomCenter) {
            Column(
                Modifier.navigationBarsPadding().padding(10.dp).widthIn(max = 460.dp).fillMaxWidth().clip(RoundedCornerShape(34.dp)).background(C.card)
                    .pointerInput(Unit) { detectTapGestures { } }.padding(start = 22.dp, end = 22.dp, top = 36.dp, bottom = 20.dp),
                Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally,
            ) {
                when (val k = p.kind) {
                    is Kind.Pair -> Pairing(p, k, s) { yes, mine -> answer(p, yes, mine) }
                    is Kind.Files -> Incoming(p, k) { answer(p, it, false) }
                }
            }
        }
    }
}

@Composable
private fun Pairing(p: Prompt, k: Kind.Pair, s: Snapshot, answer: (accept: Boolean, mine: Boolean) -> Unit) {
    var mine by remember(p.id) { mutableStateOf(k.joinable) }
    // En el dibujo del otro equipo no va el código: hay que mirarlo en el de verdad.
    Row(Modifier.height(136.dp).clearAndSetSemantics { }, Arrangement.spacedBy(30.dp), Alignment.Bottom) {
        DeviceArt(s.me, 150.dp, 136.dp) { Mark("${k.code.take(3)}\n${k.code.drop(3)}", 13.sp) }
        DeviceArt(p, 170.dp, 136.dp) { Mark("?", 30.sp) }
    }
    Title("¿Muestra ${p.deviceName} el mismo código?", Modifier.padding(top = 18.dp))
    Row(Modifier.padding(vertical = 4.dp).semantics(true) { contentDescription = k.code.toList().joinToString(" ") }, Arrangement.spacedBy(6.dp)) {
        k.code.forEachIndexed { i, n ->
            Box(Modifier.padding(start = if (i == 3) 10.dp else 0.dp).clip(RoundedCornerShape(14.dp)).background(C.fill).padding(horizontal = 12.dp, vertical = 9.dp), Alignment.Center) {
                Text("$n", color = C.ink, style = TextStyle(fontSize = 28.sp, fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"))
            }
        }
    }
    Note(if (k.answered) "Falta que lo confirmen en ${p.deviceName}." else "Míralo en su pantalla. Si es distinto, no lo aceptes: alguien puede estar interceptando la conexión.")
    if (k.joinable && !k.answered) Group {
        val family = s.devices.filter { it.family }.map { it.name }
        val note = when {
            !mine -> "Solo podrá enviarte archivos, y tendrás que aceptarlos"
            family.isNotEmpty() -> "Se empareja también con ${names(family)}"
            else -> "Se empareja con todos los tuyos, también con los que añadas después"
        }
        Toggle("Es uno de mis equipos", note, mine) { mine = it }
    }
    Answers(if (k.answered) "Cancelar" else "Es distinto", if (k.answered) "Esperando" else "Es el mismo", !k.answered) { answer(it, mine) }
}

@Composable
private fun Incoming(p: Prompt, k: Kind.Files, answer: (Boolean) -> Unit) {
    Box(contentAlignment = Alignment.BottomEnd) {
        DeviceArt(p, 210.dp, 130.dp)
        FileIcon(k.title, k.files, 64.dp, Modifier.offset(20.dp, 12.dp))
    }
    Title("${p.deviceName} quiere enviarte ${if (k.files > 1) "${k.files} archivos" else "un archivo"}", Modifier.padding(top = 22.dp))
    Note("${k.title}, ${bytes(k.size)}")
    if (!p.trusted) Row(horizontalArrangement = Arrangement.spacedBy(6.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(R.drawable.ic_warning_circle, 17.dp, C.bad)
        Line("No está emparejado contigo. Acepta solo si lo esperabas.", Type.small, C.bad, lines = 2)
    }
    Answers("Rechazar", "Aceptar", true, answer)
}

@Composable
private fun Mark(text: String, size: androidx.compose.ui.unit.TextUnit) = Box(Modifier.fillMaxSize().background(Color(0x5C0A0A0E)), Alignment.Center) {
    Text(text, color = Color.White, textAlign = TextAlign.Center, style = TextStyle(fontSize = size, lineHeight = size * 1.15f, fontWeight = FontWeight.Bold, fontFeatureSettings = "tnum"))
}

@Composable
fun Title(text: String, modifier: Modifier = Modifier) = Text(text, modifier, C.ink, style = Type.title, textAlign = TextAlign.Center)

@Composable
fun Note(text: String, modifier: Modifier = Modifier) = Text(text, modifier, C.soft, style = Type.body, textAlign = TextAlign.Center)

@Composable
private fun Answers(no: String, yes: String, ready: Boolean, answer: (Boolean) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(top = 12.dp), Arrangement.spacedBy(10.dp)) {
        Pill(no, Modifier.weight(1f), big = true) { answer(false) }
        Pill(yes, Modifier.weight(1f), tone = Tone.main, big = true, enabled = ready) { answer(true) }
    }
}
