package app.nexo.ui

import android.Manifest.permission.BLUETOOTH_CONNECT
import android.Manifest.permission.POST_NOTIFICATIONS
import android.annotation.SuppressLint
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings as SystemSettings
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts.OpenDocumentTree
import androidx.activity.result.contract.ActivityResultContracts.OpenMultipleDocuments
import androidx.activity.result.contract.ActivityResultContracts.PickMultipleVisualMedia
import androidx.activity.result.contract.ActivityResultContracts.PickVisualMedia
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.VisibilityThreshold
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import androidx.core.net.toUri
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import app.nexo.App
import app.nexo.R
import app.nexo.engine.Clip
import app.nexo.engine.Device
import app.nexo.engine.Snapshot
import app.nexo.engine.Transfer
import app.nexo.engine.Visibility
import app.nexo.system.Contents
import app.nexo.system.Copied
import app.nexo.system.NexoService
import app.nexo.system.Opening
import app.nexo.system.Settings
import kotlinx.coroutines.delay

/** Lo que ocupan la barra de arriba, los botones, el título y una tarjeta en marcha. */
private val AROUND = 473.dp

class MainActivity : ComponentActivity() {
    /** Equipo pedido desde un acceso directo. */
    private var wanted by mutableStateOf<String?>(null)

    override fun onCreate(state: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(state)
        window.isNavigationBarContrastEnforced = false
        if (state == null) wanted = intent.getStringExtra("device")
        setContent {
            NexoTheme {
                val s by App.nexo.state.collectAsStateWithLifecycle()
                val failure by App.nexo.failure.collectAsStateWithLifecycle()
                Box(Modifier.fillMaxSize().background(C.bg).background(studio())) {
                    val now = s
                    if (now != null && failure == null) Home(now, wanted) { wanted = null }
                    else if (failure != null) Column(Modifier.align(Alignment.Center).padding(32.dp), Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally) {
                        Title("NexoDrop no ha podido arrancar")
                        Note(failure!!)
                        Pill("Reintentar", tone = Tone.main, big = true) { App.nexo.start() }
                    }
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        wanted = intent.getStringExtra("device") ?: wanted
    }

    companion object {
        /** En lugar de un equipo: los ajustes de este móvil. */
        const val SETTINGS = "ajustes"
    }
}

@SuppressLint("BatteryLife") // Se pide solo si la persona pulsa el botón que lo explica.
@Composable
fun Home(s: Snapshot, wanted: String?, seen: () -> Unit) {
    val context = LocalContext.current
    val act = rememberAct()
    val settings = remember { Settings(context) }
    val items = s.items()
    var view by remember { mutableStateOf(View.entries.find { it.name == settings.view } ?: View.row) }
    val trip = rememberTrip(items.map { it.key }, view)
    val pager = rememberPagerState { items.size }
    val haptic = LocalHapticFeedback.current
    LaunchedEffect(pager.settledPage) { if (pager.settledPage > 0 && view == View.row) haptic.performHapticFeedback(HapticFeedbackType.SegmentTick) }

    var adding by rememberSaveable { mutableStateOf(false) }
    var sheet by rememberSaveable { mutableStateOf<String?>(null) }
    var linking by remember { mutableStateOf(false) }
    var target by rememberSaveable { mutableStateOf("") }
    var thrown by remember { mutableStateOf<Thrown?>(null) }
    var resumed by remember { mutableIntStateOf(0) }
    LifecycleResumeEffect(Unit) { resumed++; onPauseOrDispose { } }

    LaunchedEffect(wanted, items.size) {
        if (wanted == MainActivity.SETTINGS) { sheet = s.me.id; seen(); return@LaunchedEffect }
        val i = items.indexOfFirst { it.key == wanted }
        if (i < 0) return@LaunchedEffect
        pager.requestScrollToPage(i)
        if (view != View.row) sheet = wanted
        seen()
    }
    // El recién emparejado pasa al centro.
    val trusted = s.devices.filter { it.trusted }.map { it.id }
    var known by remember { mutableStateOf(trusted) }
    LaunchedEffect(trusted) {
        val new = trusted.firstOrNull { it !in known }
        known = trusted
        val i = items.indexOfFirst { it.key == new }
        if (i < 0) return@LaunchedEffect
        delay(500)
        if (view == View.row) pager.animateScrollToPage(i) else pager.requestScrollToPage(i)
    }

    fun send(uris: List<Uri>, tree: Boolean = false) {
        if (uris.isEmpty()) return
        val to = target
        act.run {
            val files = if (tree) Contents.folder(context, uris[0]) else Contents.describe(context, uris)
            thrown = Thrown(to, files[0].name.substringBefore('/'), files.size) { thrown = null }
            Contents.send(context, to, files)
        }
    }
    val photos = rememberLauncherForActivityResult(PickMultipleVisualMedia(100)) { send(it) }
    val files = rememberLauncherForActivityResult(OpenMultipleDocuments()) { send(it) }
    val folder = rememberLauncherForActivityResult(OpenDocumentTree()) { send(listOfNotNull(it), tree = true) }
    val notify = rememberLauncherForActivityResult(RequestPermission()) { adding = true }
    val bluetooth = rememberLauncherForActivityResult(RequestPermission()) { ok -> if (!ok) act.say("Sin ese permiso no se pueden mover los cascos", true); resumed++ }
    val battery = rememberLauncherForActivityResult(StartActivityForResult()) { resumed++ }
    val install = rememberLauncherForActivityResult(StartActivityForResult()) { resumed++; act.run { App.updates.permissionChanged() } }

    fun add() {
        // Se pide ahora porque es cuando se entiende: hará falta para avisar de lo que llegue.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU && !NexoService.canNotify(context) && !settings.askedToNotify) {
            settings.askedToNotify = true
            notify.launch(POST_NOTIFICATIONS)
        } else adding = true
    }

    BoxWithConstraints(Modifier.fillMaxSize()) {
        val insets = WindowInsets.safeDrawing.asPaddingValues()
        // Con algo de camino, los equipos dejan sitio para que su tarjeta se vea entera sin desplazar.
        val spare = maxHeight - insets.calculateTopPadding() - insets.calculateBottomPadding() - AROUND
        val tall = (maxHeight * .46f).coerceIn(270.dp, 460.dp)
        val stage by animateDpAsState(if (s.transfers.any { it.live }) minOf(tall, spare).coerceAtLeast(270.dp) else tall, spring(stiffness = 300f), label = "mesa")
        val light = C.lit
        Box(Modifier.fillMaxWidth().height(stage).background(Brush.radialGradient(listOf(light, Color.Transparent), Offset.Unspecified)))
        val side = ((maxWidth - 620.dp) / 2).coerceAtLeast(16.dp)
        var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
        LaunchedEffect(resumed, s.transfers.size, s.clips.size) { while (true) { now = System.currentTimeMillis(); delay(30_000) } }

        LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(top = insets.calculateTopPadding(), bottom = insets.calculateBottomPadding() + 24.dp)) {
            item("arriba") { TopBar(s.me.visibility, act, s.me.update?.waits == true, if (s.devices.isEmpty()) null else ::add) { sheet = s.me.id } }
            if (s.me.lanHidden) item("vpn") {
                Row(
                    Modifier.padding(horizontal = side, vertical = 6.dp).fillMaxWidth().background(C.fill, RoundedCornerShape(20.dp)).padding(horizontal = 16.dp, vertical = 12.dp),
                    Arrangement.spacedBy(12.dp), Alignment.CenterVertically,
                ) {
                    Icon(R.drawable.ic_warning_circle, 22.dp)
                    Column { Line("La VPN tapa tu red local", Type.strong); Line("Permite en ella el acceso a la red local para ver a los demás.", Type.small, C.soft, lines = 3) }
                }
            }
            if (s.devices.isEmpty() && s.headsets.isEmpty()) item("hola") { Hello(s, ::add) }
            else {
                item("vistas") {
                    // Siempre a lo ancho de las fichas: que los botones no se muevan al tocarlos.
                    val edge = ((maxWidth - SHELF) / 2).coerceAtLeast(16.dp)
                    Row(Modifier.fillMaxWidth().padding(start = edge + 6.dp, end = edge, top = 2.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                        Line("Equipos", Type.name)
                        Views(view) {
                            if (it == view) return@Views
                            haptic.performHapticFeedback(HapticFeedbackType.SegmentTick)
                            trip.start(); view = it; settings.view = it.name
                        }
                    }
                }
                item("mesa") {
                    val open = { it: Item -> if (it is Item.Other && !it.d.trusted) act.run { App.nexo.pair(it.d.id) } else { pager.requestScrollToPage(items.indexOf(it)); sheet = it.key } }
                    // Mientras algo viaja o cae, pasa por delante de lo que hay más abajo.
                    Box(Modifier.zIndex(if (trip.running || thrown != null) 1f else 0f)) {
                        if (view == View.row) Stage(s, items, pager, trip, thrown, stage, open)
                        else Table(s, items, view, trip, thrown, this@BoxWithConstraints.maxWidth, { target = it; files.launch(arrayOf("*/*")) }, open)
                    }
                }
                if (view == View.row) item("acciones") {
                    val here = items.getOrNull(pager.currentPage) ?: items.first()
                    AnimatedContent(here, Modifier.appear(trip).padding(horizontal = side, vertical = 6.dp), { fadeIn() togetherWith fadeOut() }, contentKey = { it.key }, label = "acciones") { item ->
                        val to = { target = item.key }
                        Actions(item, s, act, resumed,
                            photos = { to(); photos.launch(PickVisualMediaRequest(PickVisualMedia.ImageAndVideo)) },
                            files = { to(); files.launch(arrayOf("*/*")) },
                            link = { linking = true; sheet = item.key }, more = { sheet = item.key })
                    }
                }
            }
            val recent = recent(s)
            if (recent.isNotEmpty()) item("reciente") {
                Row(Modifier.appear(trip).fillMaxWidth().padding(start = side + 6.dp, end = side, top = 22.dp, bottom = 8.dp), Arrangement.SpaceBetween, Alignment.CenterVertically) {
                    Line("Reciente", Type.name)
                    Pill("Borrar") { act.run { App.nexo.clearHistory() } }
                }
            }
            items(recent, { it.first }) { (_, it) ->
                // Al cambiar de vista no se deslizan: cruzarían por detrás de los equipos.
                val place = Modifier.padding(horizontal = side, vertical = 5.dp).animateItem(placementSpec = if (trip.running) null else spring(stiffness = 400f, visibilityThreshold = IntOffset.VisibilityThreshold)).appear(trip)
                when (it) {
                    is Transfer -> FileCard(it, now, place, open = { act.run { open(context, it) } }) { act.run { App.nexo.cancel(it.id) } }
                    is Clip -> ClipCard(it, s, now, place) { act.run { App.nexo.copyAgain(it.id) } }
                }
            }
        }

        val device = s.devices.find { it.id == sheet }
        val headset = s.headsets.find { it.address == sheet }
        val close = { sheet = null; linking = false }
        when {
            device != null -> DeviceSheet(device, act, close, { target = device.id; close(); folder.launch(null) }, linking, if (view == View.row) null else ({
                val to = { target = device.id; close() }
                Quick(device, s, act, resumed, C.fill, { to(); photos.launch(PickVisualMediaRequest(PickVisualMedia.ImageAndVideo)) }, { to(); files.launch(arrayOf("*/*")) }) { linking = true }
            }))
            headset != null -> HeadsetSheet(headset, s, act, close)
            sheet == s.me.id -> {
                val unlimited = remember(resumed) { context.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(context.packageName) }
                SettingsSheet(s.me, act, { if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) bluetooth.launch(BLUETOOTH_CONNECT) },
                    { battery.launch(Intent(SystemSettings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, "package:${context.packageName}".toUri())) }, unlimited,
                    { install.launch(Intent(SystemSettings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, "package:${context.packageName}".toUri())) }, remember(resumed) { App.updates.allowed }, close)
            }
        }
        AnimatedVisibility(adding, Modifier.fillMaxSize(), slideInVertically { it / 3 } + fadeIn(), slideOutVertically { it / 3 } + fadeOut()) { AddScreen(s, act) { adding = false } }
        var claimed by remember { mutableStateOf<String?>(null) }
        Ask(s.prompts.firstOrNull(), s) { p, yes, mine ->
            if (yes && mine) claimed = p.device
            act.run { App.nexo.answer(p.id, yes, mine) }
        }
        // Hacen falta los dos: si allí han dicho que no, conviene saberlo.
        LaunchedEffect(claimed, s.prompts, s.devices) {
            val id = claimed ?: return@LaunchedEffect
            if (s.prompts.any { it.device == id }) return@LaunchedEffect
            s.devices.find { it.id == id }?.let { if (it.trusted && !it.family) act.say("${it.name} queda emparejado solo con este móvil, porque allí no lo han marcado como suyo.") }
            claimed = null
        }
        Toast(act, Modifier.align(Alignment.BottomCenter).navigationBarsPadding().zIndex(9f))
    }
}

private fun open(context: android.content.Context, t: Transfer) =
    try { Opening.open(context, t.paths) } catch (_: android.content.ActivityNotFoundException) { throw IllegalStateException("No hay ninguna app que abra ${t.title}") }

/** Envíos y copias, lo último arriba. Lo que está en marcha va siempre delante. */
private fun recent(s: Snapshot): List<Pair<String, Any>> =
    (s.transfers.map { Triple(if (it.live) Long.MAX_VALUE else it.at, "t${it.id}", it as Any) } + s.clips.map { Triple(it.at, "c${it.id}", it as Any) })
        .sortedByDescending { it.first }.take(40).map { it.second to it.third }

private enum class Seen(val v: Visibility, val icon: Int, val title: String, val note: String) {
    No(Visibility.hidden, R.drawable.ic_eye_slash, "Oculto", "Nadie puede encontrar este móvil"),
    Mine(Visibility.trusted, R.drawable.ic_eye, "Mis equipos", "Solo los que ya has emparejado"),
    All(Visibility.everyone, R.drawable.ic_globe_hemisphere_west, "Todos", "Cualquiera cerca, durante diez minutos"),
}

@Composable
private fun TopBar(v: Visibility, act: Act, news: Boolean, add: (() -> Unit)?, settings: () -> Unit) {
    var menu by remember { mutableStateOf(false) }
    val seen = Seen.entries.first { it.v == v }
    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 8.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
        // Con letra grande encoge este, que tiene texto de sobra, y no los botones.
        Box(Modifier.weight(1f)) {
            Pill(seen.title, icon = seen.icon, after = R.drawable.ic_caret_down) { menu = true }
            DropdownMenu(menu, { menu = false }, Modifier.width(300.dp), offset = androidx.compose.ui.unit.DpOffset(0.dp, 8.dp), shape = RoundedCornerShape(24.dp), containerColor = C.card, shadowElevation = 16.dp) {
                for (it in Seen.entries) Entry(it.title, it.note, tint = if (it == seen) C.tint else C.ink, before = { Icon(it.icon, 21.dp, if (it == seen) C.tint else C.ink) }) {
                    menu = false
                    act.run { App.nexo.setVisibility(it.v) }
                }
            }
        }
        if (add != null) Pill("Añadir", icon = R.drawable.ic_plus, tone = Tone.main, onClick = add)
        Box {
            RoundButton(R.drawable.ic_gear_six, if (news) "Ajustes de este móvil. Hay una versión nueva" else "Ajustes de este móvil", onClick = settings)
            if (news) Box(Modifier.align(Alignment.TopEnd).padding(5.dp).size(10.dp).background(C.accent, CircleShape))
        }
    }
}

@Composable
private fun Hello(s: Snapshot, add: () -> Unit) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 28.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Row(Modifier.padding(top = 56.dp, bottom = 58.dp), verticalAlignment = Alignment.Bottom) {
            Shot("macbook-air", art("macbook-air").fit(250.dp, 170.dp), Modifier.glow(Color(0xFFEE2F7B)), 3)
            DeviceArt(s.me, 130.dp, 118.dp, Modifier.offset((-18).dp, 14.dp).glow(Skins.color(s.me.id)))
        }
        Logo(Modifier.padding(bottom = 20.dp))
        androidx.compose.material3.Text("Trae aquí tus otros equipos", color = C.ink, style = Type.hero, textAlign = androidx.compose.ui.text.style.TextAlign.Center)
        Note("Instala NexoDrop en tu Mac o tu PC y conéctalo a la misma wifi. Podrás pasarle archivos, copiar en uno y pegar en otro, y turnarte los cascos.", Modifier.padding(top = 12.dp, bottom = 24.dp).widthIn(max = 420.dp))
        Pill("Añadir equipo", icon = R.drawable.ic_plus, tone = Tone.main, big = true, onClick = add)
    }
}

/** Lo que se puede hacer con lo que está en el centro. */
@Composable
private fun Actions(item: Item, s: Snapshot, act: Act, resumed: Int, photos: () -> Unit, files: () -> Unit, link: () -> Unit, more: () -> Unit) {
    when (item) {
        is Item.Other -> if (!item.d.trusted) Wide("Emparejar", R.drawable.ic_plus) { act.run { App.nexo.pair(item.d.id) } } else {
            Quick(item.d, s, act, resumed, C.card, photos, files, link)
        }
        is Item.Mine -> Wide("Nombre, aspecto y permisos", R.drawable.ic_gear_six, Tone.plain, onClick = more)
        is Item.Cans -> if (item.h.on == s.me.id) Wide("Pasar a otro equipo", R.drawable.ic_headphones, Tone.plain, onClick = more)
            else Wide("Escuchar en este móvil", R.drawable.ic_headphones, enabled = !item.h.moving && s.me.id in item.h.known) { act.move(item.h, s.me.id, s) }
    }
}

/** Lo que se le puede mandar a un equipo, a un toque. */
@Composable
private fun Quick(d: Device, s: Snapshot, act: Act, resumed: Int, fill: Color, photos: () -> Unit, files: () -> Unit, link: () -> Unit) {
    val context = LocalContext.current
    // Android no deja mirar el portapapeles hasta que la ventana tiene el foco.
    val focused = LocalWindowInfo.current.isWindowFocused
    val copied = remember(focused, resumed, s.clips.size) { Copied.kind(context) }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Key("Fotos", R.drawable.ic_images, d.online, fill, photos)
        Key("Archivos", R.drawable.ic_file, d.online, fill, files)
        Key("Lo copiado", R.drawable.ic_copy, d.online && s.me.clipboard && copied != null, fill) { act.run { act.say(Copied.send(context, d.id)) } }
        Key("Enlace", R.drawable.ic_link_simple, d.online, fill, link)
    }
}

@Composable
private fun Wide(text: String, icon: Int, tone: Tone = Tone.main, enabled: Boolean = true, onClick: () -> Unit) =
    Box(Modifier.fillMaxWidth().height(84.dp), Alignment.Center) { Pill(text, icon = icon, tone = tone, big = true, enabled = enabled, onClick = onClick) }

@Composable
private fun androidx.compose.foundation.layout.RowScope.Key(text: String, icon: Int, enabled: Boolean, fill: Color, onClick: () -> Unit) {
    val shape = RoundedCornerShape(20.dp)
    Column(
        Modifier.weight(1f).height(84.dp).press(shape, enabled, onClick = onClick).background(fill),
        Arrangement.spacedBy(8.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
    ) {
        val ink = if (enabled) C.ink else C.ink.copy(alpha = .35f)
        Icon(icon, 25.dp, if (enabled) C.tint else ink)
        Line(text, Type.label.copy(textAlign = TextAlign.Center), ink, lines = 2)
    }
}
