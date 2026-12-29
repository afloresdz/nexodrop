package app.nexo.engine

import android.content.Context
import android.content.res.Configuration
import android.os.Build
import android.os.Environment
import android.provider.Settings
import app.nexo.system.Contents
import app.nexo.ui.Skins
import app.nexo.system.Headsets
import java.io.File
import java.io.IOException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.decodeFromJsonElement
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put

/** El motor, visto desde Kotlin: un estado que se observa y unas órdenes que se piden. */
class Nexo(private val context: Context) {
    /** De uno en uno: si se vuelve a la app justo cuando el motor se para, arranca después y no a la vez. */
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO.limitedParallelism(1))
    @Volatile private var running = false

    private val _state = MutableStateFlow<Snapshot?>(null)
    val state = _state.asStateFlow()
    private val _failure = MutableStateFlow<String?>(null)
    /** Por qué no arranca el motor, si no arranca. */
    val failure = _failure.asStateFlow()
    private val _events = MutableSharedFlow<Happened>(extraBufferCapacity = 32, onBufferOverflow = BufferOverflow.DROP_OLDEST)
    val events = _events.asSharedFlow()

    val headsets = Headsets(context)
    val received: File = File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOWNLOADS), "NexoDrop")

    fun start() { scope.launch { startNow() } }

    @Synchronized private fun startNow() {
        if (running) return
        val config = buildJsonObject {
            put("dataDir", File(context.filesDir, "motor").apply { mkdirs() }.path)
            put("downloads", received.apply { mkdirs() }.path)
            put("name", deviceName())
            put("model", "${Build.MANUFACTURER} ${Build.MODEL}")
            put("tablet", context.resources.configuration.screenLayout and Configuration.SCREENLAYOUT_SIZE_MASK >= Configuration.SCREENLAYOUT_SIZE_LARGE)
        }
        try {
            Native.start(config.toString(), Phone(context, headsets, ::refresh) { _events.tryEmit(it) })
            running = true
            _failure.value = null
        } catch (e: IOException) {
            _failure.value = e.message ?: "El motor no arranca"
        }
        refresh()
    }

    fun stop() {
        scope.launch {
            synchronized(this@Nexo) {
                running = false
                Native.stop()
            }
            // Lo que se ve sigue ahí, sin conexión, hasta que el motor vuelva.
            _state.update { s -> s?.copy(devices = s.devices.map { it.copy(online = false) }, prompts = emptyList()) }
        }
    }

    private fun refresh() {
        Native.snapshot()?.let { json.decodeFromString<Snapshot>(it) }?.also(Skins::arrive)?.let { _state.value = it }
    }

    /** El nombre que la persona le ha puesto al teléfono, o su modelo. */
    private fun deviceName(): String =
        Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME)?.takeIf { it.isNotBlank() } ?: Build.MODEL

    // ---- Órdenes ---------------------------------------------------------------

    /** Las respuestas que tardan no bloquean a las demás: cada orden va en su hilo. */
    private suspend fun order(name: String, vararg args: kotlin.Pair<String, Any?>): JsonElement = withContext(Dispatchers.IO) {
        startNow()
        val body = buildJsonObject {
            put("do", name)
            for ((key, value) in args) put(key, value.toJson())
        }
        json.parseToJsonElement(Native.call(body.toString()))
    }

    /** Ha cambiado la red o el móvil se ha despertado: el motor mira otra vez por dónde llegar a cada equipo. */
    fun networkChanged() { scope.launch { if (running) runCatching { Native.call("""{"do":"networkChanged"}""") } } }

    suspend fun setName(name: String) = order("setName", "name" to name)
    suspend fun setVisibility(v: Visibility) = order("setVisibility", "visibility" to v.name)
    suspend fun setClipboard(on: Boolean) = order("setClipboard", "on" to on)
    suspend fun setFollowAudio(on: Boolean) = order("setFollowAudio", "on" to on)
    suspend fun setPrefs(device: String, prefs: Prefs) = order("setPrefs", "device" to device, "prefs" to json.encodeToJsonElement(prefs))
    suspend fun setLook(device: String, look: String?) = order("setLook", "device" to device, "look" to look)
    suspend fun setHeadsetLook(address: String, look: String?) = order("setHeadsetLook", "address" to address, "look" to look)
    suspend fun shareHeadset(address: String, shared: Boolean) = order("shareHeadset", "address" to address, "shared" to shared)
    suspend fun moveHeadset(address: String, to: String) = order("moveHeadset", "address" to address, "to" to to)
    suspend fun pair(device: String) = order("pair", "device" to device)
    suspend fun pairAddress(address: String) = order("pairAddress", "address" to address)
    /** De la familia, lo quita en todos; el propio, se va de ella. */
    suspend fun forget(device: String) = order("forget", "device" to device)
    /** [mine] solo cuenta al emparejar: el otro equipo es de la misma persona. */
    suspend fun answer(prompt: Long, accept: Boolean, mine: Boolean = false) = order("answer", "prompt" to prompt, "accept" to accept, "mine" to mine)
    suspend fun cancel(transfer: Long) = order("cancel", "transfer" to transfer)
    suspend fun openUrl(device: String, url: String) = order("openUrl", "device" to device, "url" to url)
    suspend fun copyAgain(clip: Long) = order("copyAgain", "clip" to clip)
    suspend fun setAutoUpdate(on: Boolean) = order("setAutoUpdate", "on" to on)
    suspend fun setUpdate(stage: Stage, version: String? = null) = order("setUpdate", "stage" to stage.name, "version" to version)
    suspend fun listUrl(): String? = order("listUrl").jsonPrimitive.contentOrNull
    suspend fun newer(list: String): Release? = json.decodeFromJsonElement(order("newer", "list" to list))
    suspend fun clearHistory() { order("clearTransfers"); order("clearClips") }

    /** Devuelve a cuántos equipos ha llegado. */
    suspend fun shareText(text: String, to: String? = null): Int =
        order("shareText", "text" to text, "to" to to).jsonPrimitive.longOrNull?.toInt() ?: 0

    suspend fun shareImage(png: ByteArray, to: String? = null): Int = withContext(Dispatchers.IO) {
        startNow()
        Native.shareImage(png, to)
    }

    suspend fun clipImage(clip: Long): ByteArray? = withContext(Dispatchers.IO) {
        runCatching { Native.clipImage(clip) }.getOrNull()
    }

    /** Empieza el envío y devuelve su número; el avance va en [state]. */
    suspend fun send(device: String, files: List<Contents.Item>): Long {
        // Al volver de elegir fotos, el motor puede acabar de arrancar: se le da un momento para reencontrar el equipo.
        withContext(Dispatchers.IO) { startNow() }
        withTimeoutOrNull(8_000) { state.first { s -> s?.devices.orEmpty().any { it.id == device && it.online } } }
        val list = buildJsonArray {
            for (f in files) add(buildJsonObject { put("uri", f.uri.toString()); put("name", f.name); put("size", f.size); put("modified", f.modified) })
        }
        return order("send", "device" to device, "files" to list).jsonPrimitive.longOrNull ?: 0
    }
}

private fun Any?.toJson(): JsonElement = when (this) {
    null -> JsonNull
    is JsonElement -> this
    is Boolean -> JsonPrimitive(this)
    is Number -> JsonPrimitive(this)
    else -> JsonPrimitive(toString())
}
