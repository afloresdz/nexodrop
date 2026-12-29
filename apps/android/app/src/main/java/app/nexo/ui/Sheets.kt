package app.nexo.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import app.nexo.App
import app.nexo.BuildConfig
import app.nexo.R
import app.nexo.engine.Device
import app.nexo.engine.Drawn
import app.nexo.engine.Headset
import app.nexo.engine.Me
import app.nexo.engine.Prefs
import app.nexo.engine.Snapshot
import app.nexo.engine.Stage
import app.nexo.engine.Update
import app.nexo.system.NexoService
import app.nexo.system.Opening
import app.nexo.system.Settings
import kotlinx.coroutines.delay

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sheet(close: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    ModalBottomSheet(
        close, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true), shape = RoundedCornerShape(topStart = 34.dp, topEnd = 34.dp),
        containerColor = C.card, contentColor = C.ink, scrimColor = C.veil, sheetMaxWidth = 560.dp,
        contentWindowInsets = { WindowInsets.safeDrawing.only(WindowInsetsSides.Top) },
    ) {
        Column(
            Modifier.fillMaxWidth().imePadding().verticalScroll(rememberScrollState()).navigationBarsPadding().padding(start = 18.dp, end = 18.dp, bottom = 20.dp),
            Arrangement.spacedBy(14.dp), Alignment.CenterHorizontally, content,
        )
    }
}

/** Cabecera con el aparato; al tocarlo se elige otro aspecto. */
@Composable
private fun Portrait(name: String, sub: String, skin: Int?, title: String, button: Boolean = true, change: (() -> Unit)?) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.fillMaxWidth().height(160.dp).then(if (change != null) Modifier.press(RoundedCornerShape(24.dp), label = "Cambiar el aspecto", onClick = change) else Modifier), Alignment.Center) {
            Shot(name, art(name).fit(240.dp, 132.dp), skin = skin)
        }
        Spacer(Modifier.height(10.dp))
        Title(title)
        if (sub.isNotEmpty()) Note(sub, Modifier.padding(top = 2.dp))
        if (change != null && button) Pill("Cambiar aspecto", Modifier.padding(top = 10.dp), R.drawable.ic_palette, onClick = change)
    }
}

@Composable
fun DeviceSheet(d: Device, act: Act, close: () -> Unit, folder: () -> Unit, linking: Boolean, quick: (@Composable () -> Unit)? = null) {
    var looks by remember { mutableStateOf(false) }
    Sheet(close) {
        AnimatedContent(looks, label = "aspecto") { choosing ->
            if (choosing) return@AnimatedContent Looks(DEVICES, drawing(d), Skins.of(d.id), d.customLook, "Solo cambia cómo lo ves en este móvil.", { looks = false }) { act.run { App.nexo.setLook(d.id, it) } }
            Column(verticalArrangement = Arrangement.spacedBy(14.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                val sub = listOfNotNull(d.platform.label, if (!d.online) "desconectado" else d.via?.label?.replaceFirstChar(Char::lowercase), d.battery?.takeIf { d.online }?.let { "$it % de batería" }).joinToString(", ")
                Portrait(drawing(d), sub, if (d.online) Skins.of(d.id) else null, d.name, quick == null, if (d.trusted && !linking) ({ looks = true }) else null)
                if (linking) Link(d, act, close)
                else if (d.trusted) {
                    quick?.invoke()
                    Group {
                        Entry("Enviar una carpeta", before = { Icon(R.drawable.ic_folder_simple, 22.dp) }, enabled = d.online, onClick = folder)
                        if (quick != null) Entry("Cambiar aspecto", before = { Icon(R.drawable.ic_palette, 22.dp) }) { looks = true }
                    }
                    fun set(p: Prefs) = act.run { App.nexo.setPrefs(d.id, p) }
                    Group {
                        Toggle("Compartir lo que copio", on = d.prefs.clipboard) { set(d.prefs.copy(clipboard = it)) }
                        Toggle("Aceptar sus archivos", "Sin preguntar cada vez", d.prefs.autoAccept) { set(d.prefs.copy(autoAccept = it)) }
                        Toggle("Compartir los cascos", "Para usarlos en uno o en otro. Nunca se mueven durante una llamada", d.prefs.headsets) { set(d.prefs.copy(headsets = it)) }
                    }
                    if (d.online && d.via != null) Note("No está en tu red local. Mientras tanto no se turnan los cascos, y las imágenes de más de 1 MB no se copian solas.")
                    if (!d.family) Group {
                        Entry("Es uno de mis equipos", "Quedará emparejado con todos. Se confirma en los dos.", enabled = d.online, after = { Icon(R.drawable.ic_caret_right, 13.dp, C.soft) }) {
                            act.run { App.nexo.pair(d.id) }; close()
                        }
                    }
                    Sure(if (d.family) "Quitar de mis equipos" else "Olvidar este equipo", if (d.family) "Sí, quitar ${d.name} de todos" else "Sí, olvidar ${d.name}") {
                        act.run { App.nexo.forget(d.id) }; close()
                    }
                }
            }
        }
    }
}

/** Lo que no tiene vuelta atrás pide un segundo toque en el mismo sitio. */
@Composable
private fun Sure(label: String, yes: String, act: () -> Unit) {
    var sure by remember { mutableStateOf(false) }
    Pill(if (sure) yes else label, Modifier.fillMaxWidth(), tone = Tone.bad, big = true) { if (sure) act() else sure = true }
}

/** Un enlace que se abre en el otro equipo. */
@Composable
private fun Link(d: Device, act: Act, close: () -> Unit) {
    var url by rememberSaveable { mutableStateOf("") }
    val go = {
        val target = url.trim().let { if (isLink(it)) it else "https://$it" }
        if (url.isNotBlank()) act.run { App.nexo.openUrl(d.id, target); act.say("Abierto en ${d.name}"); close() }
    }
    val keys = remember { FocusRequester() }
    LaunchedEffect(Unit) { delay(350); runCatching { keys.requestFocus() } }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
        Field(url, { url = it }, "Pega un enlace", Modifier.weight(1f).focusRequester(keys), KeyboardOptions(autoCorrectEnabled = false, keyboardType = KeyboardType.Uri), go)
        Pill("Abrir allí", tone = Tone.main, big = true, enabled = url.isNotBlank(), onClick = go)
    }
}

@Composable
fun HeadsetSheet(h: Headset, s: Snapshot, act: Act, close: () -> Unit) {
    var looks by remember { mutableStateOf(false) }
    Sheet(close) {
        AnimatedContent(looks, label = "aspecto") { choosing ->
            if (choosing) return@AnimatedContent Looks(HEADSETS, cans(h), null, h.customLook, "Solo cambia cómo los ves en este móvil.", { looks = false }) { act.run { App.nexo.setHeadsetLook(h.address, it) } }
            Column(verticalArrangement = Arrangement.spacedBy(14.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Portrait(cans(h), h.battery?.let { "$it % de batería" }.orEmpty(), null, h.name) { looks = true }
                Group {
                    Place(s.me, s.me.name, h, "Este móvil", true) { act.move(h, s.me.id, s) }
                    for (d in s.devices.filter { it.trusted && it.prefs.headsets }) Place(d, d.name, h, if (d.online && d.via != null) "En otra red" else "Escuchar aquí", d.online, d.via == null) { act.move(h, d.id, s) }
                }
                Group {
                    Toggle("Compartir estos cascos", "Si lo apagas, dejan de verse en todos tus equipos y NexoDrop no los mueve", true) {
                        act.run { App.nexo.shareHeadset(h.address, false); act.say("${h.name} ya no se comparten. Puedes cambiarlo en los ajustes."); close() }
                    }
                }
            }
        }
    }
}

fun Act.move(h: Headset, to: String, s: Snapshot) = run {
    if (to !in h.known) throw IllegalStateException("Empareja antes ${h.name} con ${s.nameOf(to)} por Bluetooth.")
    App.nexo.moveHeadset(h.address, to)
    say("${h.name} en ${s.nameOf(to)}")
}

@Composable
private fun Place(d: Drawn, name: String, h: Headset, idle: String, online: Boolean, near: Boolean = true, move: () -> Unit) {
    val here = h.on == d.key
    val note = when { here -> "Suenan aquí"; d.key !in h.known -> "Sin emparejar por Bluetooth"; !online -> "Desconectado"; else -> idle }
    Entry(
        name, note, tint = if (here) C.tint else C.ink, enabled = here || (!h.moving && online && near && d.key in h.known),
        before = { Box(Modifier.width(46.dp), Alignment.Center) { DeviceArt(d, 46.dp, 32.dp) } },
        after = { if (here) Icon(R.drawable.ic_check, 17.dp, C.tint) },
    ) { if (!here) move() }
}

@Composable
fun SettingsSheet(me: Me, act: Act, askBluetooth: () -> Unit, askBattery: () -> Unit, unlimited: Boolean, askInstall: () -> Unit, installs: Boolean, close: () -> Unit) {
    val context = LocalContext.current
    val settings = remember { Settings(context) }
    var looks by remember { mutableStateOf(false) }
    var name by rememberSaveable { mutableStateOf(me.name) }
    var background by remember { mutableStateOf(settings.background) }
    val save = { if (name.isNotBlank() && name.trim() != me.name) act.run { App.nexo.setName(name.trim()) } }
    DisposableEffect(Unit) { onDispose { save() } }
    Sheet(close) {
        AnimatedContent(looks, label = "aspecto") { choosing ->
            if (choosing) return@AnimatedContent Looks(DEVICES, drawing(me), Skins.of(me.id), me.customLook, "Así lo verán también tus otros equipos.", { looks = false }) { act.run { App.nexo.setLook(me.id, it) } }
            Column(verticalArrangement = Arrangement.spacedBy(14.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Portrait(drawing(me), "", Skins.of(me.id), "Este móvil") { looks = true }
                Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(7.dp)) {
                    Line("Nombre con el que lo ven los demás", Type.small, C.soft, Modifier.padding(start = 4.dp))
                    Field(name, { name = it.take(48) }, "Nombre", done = save)
                }
                Group {
                    Toggle("Portapapeles compartido", "Lo que copies en los demás llega solo. Lo de aquí se manda con un toque.", me.clipboard) { act.run { App.nexo.setClipboard(it) } }
                    if (App.nexo.headsets.present) {
                        if (App.nexo.headsets.allowed) Toggle("Los cascos siguen al sonido", "Vienen solos cuando algo suena aquí y el otro equipo está en silencio", me.followAudio) { act.run { App.nexo.setFollowAudio(it) } }
                        else Entry("Compartir los cascos", "Permite el Bluetooth para traerlos y soltarlos desde aquí", after = { Pill("Permitir", tone = Tone.main, onClick = askBluetooth) })
                    }
                }
                if (me.headsets.isNotEmpty()) Column(Modifier.fillMaxWidth(), Arrangement.spacedBy(7.dp)) {
                    Line("Cascos que compartes", Type.small, C.soft, Modifier.padding(start = 4.dp))
                    Group { for (h in me.headsets) Toggle(h.name, if (h.shared) null else "No se ven en tus equipos", h.shared) { act.run { App.nexo.shareHeadset(h.address, it) } } }
                }
                Group {
                    Toggle("Disponible con la app cerrada", "Para recibir en cualquier momento. Android muestra un aviso fijo.", background) {
                        background = it; settings.background = it
                        if (it) NexoService.start(context)
                    }
                    if (background && !unlimited) Entry("Sin límite de batería", "Algunos móviles cierran NexoDrop para ahorrar. Con esto sigue disponible.", after = { Pill("Permitir", onClick = askBattery) })
                }
                Group {
                    Entry("Lo recibido se guarda en", "Descargas/NexoDrop", before = { Icon(R.drawable.ic_download_simple, 22.dp) }, after = { Icon(R.drawable.ic_caret_right, 13.dp, C.soft) }) {
                        act.run { Opening.open(context, emptyList()) }
                    }
                }
                me.update?.let { u ->
                    Group {
                        Toggle("Actualizarse sola", "Mira en GitHub si hay una versión nueva y la instala cuando no la estés usando", u.auto) { act.run { App.nexo.setAutoUpdate(it) } }
                        if (u.auto && !installs) Entry("Sin preguntar cada vez", "Android pide que dejes a NexoDrop instalar apps. Solo se instala a sí misma.", after = { Pill("Permitir", onClick = askInstall) })
                        Newer(u, act)
                    }
                }
                if (me.family) Sure("Desvincular este móvil", "Sí, desvincularlo de todos") { act.run { App.nexo.forget(me.id) }; close() }
                Column(Modifier.padding(vertical = 12.dp), Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally) {
                    Logo()
                    if (me.update == null) Line("Versión ${BuildConfig.VERSION_NAME}", Type.small, C.soft)
                }
            }
        }
    }
}

/** Qué versión es esta y si hay otra. */
@Composable
private fun Newer(u: Update, act: Act) {
    val waiting = u.stage == Stage.ready || u.stage == Stage.manual
    val note = when (u.stage) {
        Stage.idle -> null
        Stage.latest -> "Es la última"
        Stage.busy -> "Buscando otra más nueva"
        Stage.ready -> "La ${u.version} está lista${if (u.auto) " y se instalará al salir" else ""}"
        Stage.manual -> "La ${u.version} está lista"
    }
    Entry("Versión ${BuildConfig.VERSION_NAME}", note, after = {
        if (waiting) Pill("Actualizar", tone = Tone.main) {
            act.run {
                if (App.nexo.state.value?.busy == true) throw IllegalStateException("Hay un envío en marcha. Inténtalo al terminar.")
                App.updates.install()
            }
        } else Pill("Buscar", enabled = u.stage != Stage.busy) { act.run { if (!App.updates.look()) act.say("No se ha podido comprobar", true) } }
    })
}

/** Escaparate para elegir cómo se ve un equipo o unos cascos. */
@Composable
private fun Looks(shelves: List<Shelf>, value: String, skin: Int?, custom: Boolean, note: String, back: () -> Unit, pick: (String?) -> Unit) {
    var shelf by remember { mutableIntStateOf(shelves.indexOfFirst { s -> s.items.any { it.first == value } }.coerceAtLeast(0)) }
    val known = Gallery.all(LocalContext.current)
    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            RoundButton(R.drawable.ic_caret_left, "Volver", onClick = back)
            Title("Aspecto", Modifier.weight(1f).padding(end = 44.dp))
        }
        Group {
            Entry("Automático", "El que corresponde a su modelo", tint = if (custom) C.ink else C.tint, after = { if (!custom) Icon(R.drawable.ic_check, 17.dp, C.tint) }) { pick(null) }
        }
        LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            itemsIndexed(shelves) { i, s -> Pill(s.name, tone = if (i == shelf) Tone.main else Tone.plain) { shelf = i } }
        }
        val list = shelves[shelf].items.filter { it.first in known }
        // Altura fija: la hoja no da saltos al cambiar de estante.
        LazyVerticalGrid(GridCells.Adaptive(140.dp), Modifier.height(380.dp), verticalArrangement = Arrangement.spacedBy(10.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            items(list, { it.first }) { (look, label) ->
                val on = custom && look == value
                val shape = RoundedCornerShape(20.dp)
                Column(
                    Modifier.press(shape, label = label) { pick(look) }.background(C.fill).then(if (on) Modifier.border(2.dp, C.tint, shape) else Modifier).padding(vertical = 14.dp, horizontal = 8.dp),
                    Arrangement.spacedBy(12.dp), Alignment.CenterHorizontally,
                ) {
                    Box(Modifier.height(84.dp), Alignment.BottomCenter) { Shot(look, art(look).fit(122.dp, 80.dp), skin = skin) }
                    Line(label, Type.label, if (on) C.tint else C.ink)
                }
            }
        }
        Note(note, Modifier.fillMaxWidth())
    }
}

class Shelf(val name: String, vararg val items: Pair<String, String>)
