package app.nexo.engine

import androidx.compose.runtime.Immutable
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

/** El estado que publica el motor. Es el `Snapshot` de `nexo-core`, igual que en el escritorio. */
@Immutable @Serializable
data class Snapshot(
    val me: Me,
    val devices: List<Device> = emptyList(),
    val headsets: List<Headset> = emptyList(),
    val transfers: List<Transfer> = emptyList(),
    val clips: List<Clip> = emptyList(),
    val prompts: List<Prompt> = emptyList(),
) {
    /** Hay algo a medias que se perdería al cerrar. */
    val busy get() = prompts.isNotEmpty() || headsets.any { it.moving } || transfers.any { it.live }

    fun nameOf(id: String?) = if (id == me.id) me.name else devices.find { it.id == id }?.name.orEmpty()
}

enum class Platform(val label: String) {
    macos("macOS"), windows("Windows"), linux("Linux"), ios("iOS"), android("Android"), unknown("Otro"),
}
enum class Form { phone, tablet, laptop, desktop }
enum class Visibility { hidden, trusted, everyone }

/** Lo que hace falta para dibujar un equipo. */
interface Drawn { val key: String; val look: String; val form: Form; val platform: Platform }

@Immutable @Serializable
data class Me(
    val id: String, val name: String, override val platform: Platform = Platform.unknown, override val form: Form = Form.desktop,
    override val look: String = "", val customLook: Boolean = false, val battery: Int? = null, val charging: Boolean = false,
    val visibility: Visibility = Visibility.trusted, val clipboard: Boolean = true, val followAudio: Boolean = true,
    val port: Int = 0, val headsets: List<MyHeadset> = emptyList(),
    /** Tiene otros equipos de la misma persona. */
    val family: Boolean = false,
    /** Una VPN de este móvil no deja pasar la red local. */
    val lanHidden: Boolean = false,
    /** Cómo va lo de actualizarse, si esta copia puede. */
    val update: Update? = null,
) : Drawn { override val key get() = id }

/** Unos cascos emparejados con este móvil, o que no se comparten en ninguno. */
@Immutable @Serializable
data class MyHeadset(val address: String, val name: String, val shared: Boolean = true)

/** [idle]: aún no se sabe. [ready]: bajada, y se instala sin preguntar. [manual]: la persona tiene que confirmarla. */
enum class Stage { idle, latest, busy, ready, manual }

@Immutable @Serializable
data class Update(val auto: Boolean = true, val stage: Stage = Stage.idle, val version: String? = null) {
    /** Hay una versión nueva que no se va a instalar sola. */
    val waits get() = stage == Stage.manual || (stage == Stage.ready && !auto)
}

/** Una versión publicada: auténtica y más nueva que esta. */
@Serializable
data class Release(val version: String, val url: String, val size: Long, val sha256: String)

/** Por dónde va una conexión que no es la red local. */
enum class Via(val label: String) { tailscale("Por Tailscale"), vpn("Por VPN"), internet("Por internet") }

@Immutable @Serializable
data class Prefs(val clipboard: Boolean = true, val autoAccept: Boolean = true, val headsets: Boolean = true)

@Immutable @Serializable
data class Device(
    val id: String, val name: String, override val platform: Platform = Platform.unknown, override val form: Form = Form.desktop,
    override val look: String = "", val customLook: Boolean = false, val battery: Int? = null, val charging: Boolean = false,
    val trusted: Boolean = false, val online: Boolean = false, val prefs: Prefs = Prefs(),
    /** De la misma persona: se empareja y se quita en todos a la vez. */
    val family: Boolean = false,
    /** Por dónde va la conexión, si no es por la red local. */
    val via: Via? = null,
) : Drawn { override val key get() = id }

@Immutable @Serializable
data class Headset(
    val address: String, val name: String, val look: String, val customLook: Boolean = false, val battery: Int? = null,
    val on: String? = null, val known: List<String> = emptyList(), val moving: Boolean = false,
)

enum class TransferState { waiting, active, done, declined, cancelled, failed }

@Immutable @Serializable
data class Transfer(
    val id: Long, val at: Long, val device: String, val deviceName: String, val outgoing: Boolean, val title: String,
    val files: Int, val size: Long, val done: Long = 0,
    /** Bytes por segundo: los de ahora o, al terminar, la media. */
    val rate: Long = 0,
    /** La velocidad en cada sesentavo que ya ha pasado, si está en marcha. */
    val speeds: List<Long> = emptyList(),
    val state: TransferState, val error: String? = null, val paths: List<String> = emptyList(),
) {
    val live get() = state == TransferState.waiting || state == TransferState.active
    val percent get() = if (size > 0) (done * 100 / size).toInt() else 0
}

@Immutable @Serializable
data class Clip(val id: Long, val origin: String, val at: Long, val image: List<Int>? = null, val text: String = "")

@Immutable @Serializable
data class Prompt(
    val id: Long, val device: String, val deviceName: String, override val platform: Platform = Platform.unknown, override val form: Form = Form.desktop,
    override val look: String = "", val trusted: Boolean = false, val kind: Kind,
) : Drawn { override val key get() = device }

@Immutable @Serializable
sealed interface Kind {
    @Serializable @SerialName("pair") data class Pair(val code: String, val answered: Boolean = false, val joinable: Boolean = false) : Kind
    @Serializable @SerialName("files") data class Files(val title: String, val files: Int, val size: Long) : Kind
}

/** Sucesos puntuales, para los avisos del sistema. */
@Serializable
sealed interface Happened {
    @Serializable @SerialName("prompt") data class Asked(val id: Long, val device: String, val from: String, val kind: String) : Happened
    @Serializable @SerialName("files") data class Files(val from: String, val paths: List<String>) : Happened
    @Serializable @SerialName("clip") data class Copied(val from: String) : Happened
    @Serializable @SerialName("headsetArrived") data class HeadsetArrived(val name: String) : Happened
    @Serializable @SerialName("headsetLeft") data class HeadsetLeft(val name: String, val to: String) : Happened
    @Serializable @SerialName("url") data class Url(val from: String, val url: String) : Happened
    @Serializable @SerialName("joined") data class Joined(val name: String, val by: String) : Happened
    @Serializable @SerialName("removed") data class Removed(val by: String) : Happened
}

/** Una app más nueva en el otro equipo puede mandar campos o valores que aquí no existen. */
internal val json = Json { ignoreUnknownKeys = true; coerceInputValues = true }
