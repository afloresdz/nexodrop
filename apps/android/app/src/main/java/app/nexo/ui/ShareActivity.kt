package app.nexo.ui

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.dp
import androidx.core.content.IntentCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.nexo.App
import app.nexo.R
import app.nexo.engine.Device
import app.nexo.engine.TransferState
import app.nexo.system.Contents
import app.nexo.system.Copied
import app.nexo.system.Shortcuts
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull

/** «Copiar para uno»: lo copiado, y a quién. */
class PickActivity : ComponentActivity() {
    override fun onCreate(state: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(state)
        setContent { NexoTheme { Share(emptyList(), "", null, ::finish, copied = true) } }
    }
}

/** Lo que sale al elegir Nexo en el menú Compartir de cualquier app. */
class ShareActivity : ComponentActivity() {
    override fun onCreate(state: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(state)
        val uris = when (intent.action) {
            Intent.ACTION_SEND -> listOfNotNull(IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java))
            Intent.ACTION_SEND_MULTIPLE -> IntentCompat.getParcelableArrayListExtra(intent, Intent.EXTRA_STREAM, Uri::class.java).orEmpty().filterNotNull()
            else -> emptyList()
        }
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString()?.trim().orEmpty()
        val direct = Shortcuts.chosen(intent)
        setContent { NexoTheme { Share(uris, text, direct, ::finish) } }
    }
}

@Composable
private fun Share(uris: List<Uri>, shared: String, direct: String?, finish: () -> Unit, copied: Boolean = false) {
    val context = androidx.compose.ui.platform.LocalContext.current
    val act = rememberAct()
    val s by App.nexo.state.collectAsStateWithLifecycle()
    val shown = remember { MutableTransitionState(false).apply { targetState = true } }
    val close = { shown.targetState = false }
    if (shown.isIdle && !shown.currentState) LaunchedEffect(Unit) { finish() }

    // Android no deja leer lo copiado hasta que la ventana tiene el foco.
    var clip by remember { mutableStateOf<Copied.Content?>(null) }
    val focused = LocalWindowInfo.current.isWindowFocused
    LaunchedEffect(focused) {
        if (!copied || !focused || clip != null) return@LaunchedEffect
        try { clip = Copied.read(context) } catch (e: Exception) { act.say(e.message ?: "No se puede leer lo copiado", true); delay(2600); close() }
    }
    val text = if (copied) (clip as? Copied.Text)?.text?.trim().orEmpty() else shared

    var files by remember { mutableStateOf<List<Contents.Item>?>(null) }
    var opening by remember { mutableStateOf(isLink(shared)) }
    var busy by remember { mutableStateOf<String?>(null) }
    var transfer by remember { mutableStateOf<Long?>(null) }
    var done by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) {
        if (uris.isEmpty()) return@LaunchedEffect
        try { files = Contents.describe(context, uris) } catch (e: Exception) { act.say(e.message ?: "No se puede leer lo compartido", true); delay(2600); close() }
    }

    fun pick(d: Device) {
        if (busy != null) return
        busy = d.id
        act.run({ if (transfer == null) busy = null }) {
            when {
                uris.isNotEmpty() -> transfer = Contents.send(context, d.id, files ?: return@run)
                opening -> { App.nexo.openUrl(d.id, text); done = d.id }
                copied -> { Copied.send(context, clip ?: return@run, d.id); done = d.id }
                else -> { Copied.send(text, d.id); done = d.id }
            }
        }
    }
    val sending = s?.transfers?.find { it.id == transfer }
    LaunchedEffect(sending?.state) {
        when (sending?.state) {
            TransferState.done -> done = sending.device
            TransferState.declined -> { act.say("${sending.deviceName} no lo ha aceptado", true); busy = null; transfer = null }
            TransferState.failed -> { act.say(detail(sending), true); busy = null; transfer = null }
            TransferState.cancelled -> { busy = null; transfer = null }
            else -> Unit
        }
    }
    LaunchedEffect(done) { if (done != null) { delay(1300); close() } }
    // Elegido directamente en el menú de Android: no hay nada más que preguntar.
    LaunchedEffect(direct, files) {
        if (direct == null || (uris.isNotEmpty() && files == null) || transfer != null || done != null) return@LaunchedEffect
        val find = { list: List<Device>? -> list?.find { it.id == direct && it.online } }
        withTimeoutOrNull(5000) { App.nexo.state.filterNotNull().first { find(it.devices) != null } }?.let { pick(find(it.devices)!!) }
    }

    Box(Modifier.fillMaxSize(), Alignment.BottomCenter) {
        AnimatedVisibility(shown, enter = fadeIn(tween(220)), exit = fadeOut(tween(200))) { Box(Modifier.fillMaxSize().background(C.veil).pointerInput(Unit) { detectTapGestures { close() } }) }
        AnimatedVisibility(shown, enter = slideInVertically(tween(360)) { it }, exit = slideOutVertically(tween(240)) { it }) {
            Column(
                Modifier.navigationBarsPadding().padding(10.dp).widthIn(max = 520.dp).fillMaxWidth().clip(RoundedCornerShape(34.dp)).background(C.card)
                    .pointerInput(Unit) { detectTapGestures { } }.padding(vertical = 20.dp),
                Arrangement.spacedBy(18.dp),
            ) {
                Row(Modifier.padding(horizontal = 20.dp), Arrangement.spacedBy(14.dp), Alignment.CenterVertically) { Preview(uris, files, text, clip) { RoundButton(R.drawable.ic_x, "Cerrar", size = 38.dp, ink = C.soft, onClick = close) } }
                if (isLink(text) && uris.isEmpty()) Row(Modifier.padding(horizontal = 20.dp), Arrangement.spacedBy(8.dp)) {
                    Pill("Abrir allí", tone = if (opening) Tone.main else Tone.plain, icon = R.drawable.ic_arrow_square_out) { opening = true }
                    Pill("Copiar allí", tone = if (opening) Tone.plain else Tone.main, icon = R.drawable.ic_copy) { opening = false }
                }
                val devices = s?.devices.orEmpty().filter { it.trusted && (!copied || it.family || it.prefs.clipboard) }
                if (s != null && devices.isEmpty()) Column(Modifier.fillMaxWidth().padding(20.dp), Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
                    Note("Aún no has añadido ningún equipo.")
                    Pill("Abrir NexoDrop", tone = Tone.main, big = true) { context.startActivity(Intent(context, MainActivity::class.java)); finish() }
                } else LazyRow(Modifier.fillMaxWidth().height(172.dp), contentPadding = PaddingValues(horizontal = 14.dp), horizontalArrangement = Arrangement.spacedBy(4.dp, Alignment.CenterHorizontally)) {
                    items(devices, { it.id }) { d ->
                        val ready = d.online && (busy == null || busy == d.id) && (uris.isEmpty() || files != null) && (!copied || clip != null)
                        Column(
                            Modifier.width(150.dp).alpha(if (ready) 1f else .35f).press(RoundedCornerShape(24.dp), ready && busy == null, if (copied) "Copiar" else "Enviar", onClick = { pick(d) }).padding(vertical = 12.dp),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Box(Modifier.height(106.dp).padding(bottom = 14.dp), Alignment.BottomCenter) {
                                DeviceArt(d, 134.dp, 92.dp, online = d.online) {
                                    if (done == d.id) Over { Box(Modifier.size(38.dp).background(Color.White, CircleShape), Alignment.Center) { Icon(R.drawable.ic_check, 18.dp, Skins.color(d.id)) } }
                                    else if (busy == d.id) Over { Ring(sending?.takeIf { it.state == TransferState.active }?.percent, 42.dp) }
                                }
                            }
                            Line(d.name, Type.strong)
                            Line(when { done == d.id -> if (copied) "Copiado" else "Hecho"; busy == d.id -> "Enviando"; !d.online -> "Desconectado"; else -> d.via?.label ?: d.platform.label }, Type.small, if (done == d.id) C.good else C.soft)
                        }
                    }
                }
                if (sending != null && done == null) Note("Puedes cerrar esto: el envío sigue solo.", Modifier.fillMaxWidth())
            }
        }
        Toast(act, Modifier.navigationBarsPadding().padding(bottom = 8.dp))
    }
}

@Composable
private fun Over(content: @Composable () -> Unit) = Box(Modifier.fillMaxSize().background(Color(0x73000000)), Alignment.Center) { content() }

@Composable
private fun androidx.compose.foundation.layout.RowScope.Preview(uris: List<Uri>, files: List<Contents.Item>?, text: String, clip: Copied.Content?, after: @Composable () -> Unit) {
    val first = files?.firstOrNull()
    val image = (clip as? Copied.Image)?.uri
    val thumb = uriThumbnail(image ?: uris.firstOrNull()?.takeIf { first?.type?.startsWith("image/") == true || first?.type?.startsWith("video/") == true }, 160)
    when {
        thumb != null -> Image(thumb, null, Modifier.size(56.dp).clip(RoundedCornerShape(15.dp)), contentScale = ContentScale.Crop)
        uris.isNotEmpty() -> FileIcon(first?.name ?: "a.  ", uris.size, 56.dp)
        else -> Box(Modifier.size(56.dp).clip(RoundedCornerShape(15.dp)).background(C.accent), Alignment.Center) { Icon(if (isLink(text)) R.drawable.ic_link_simple else R.drawable.ic_clipboard_text, 26.dp, Color.White) }
    }
    Column(Modifier.weight(1f)) {
        if (image != null) Line("Imagen copiada", Type.strong)
        else if (uris.isEmpty()) Line(text, Type.strong, lines = 2)
        else {
            Line(if (uris.size > 1) "${uris.size} archivos" else first?.name ?: "Preparando", Type.strong)
            Line(files?.sumOf { it.size }?.let(::bytes) ?: "Leyendo el contenido", Type.small, C.soft)
        }
    }
    after()
}
