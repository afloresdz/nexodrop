package app.nexo.system

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.pm.PackageInstaller.SessionParams
import android.net.ConnectivityManager
import android.os.Build
import android.os.SystemClock
import androidx.core.content.IntentCompat
import app.nexo.App
import app.nexo.engine.Release
import app.nexo.engine.Stage
import java.io.File
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

/**
 * La app se actualiza sola. Qué versión hay y si es auténtica lo decide el motor; Android, por su parte, solo admite una firmada con
 * la misma clave que esta. Desde Android 12 no pregunta si la persona ha dejado a NexoDrop instalar apps, que se pide una vez.
 */
class Updates(private val context: Context) {
    private val nexo get() = App.nexo
    private val dir = File(context.cacheDir, "actualizacion")
    private val turn = Mutex()
    private var ready: Release? = null
    /** La que ya se ha intentado, y de la que ya se ha avisado: con una vez basta. Después queda en Ajustes. */
    private var tried: String? = null
    private var told: String? = null

    /** Lo que falta para que Android no pregunte cada vez. */
    val allowed get() = context.packageManager.canRequestPackageInstalls()
    private val silent get() = allowed && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S

    /** Mientras el servicio esté en marcha. */
    suspend fun watch() {
        if (nexo.listUrl() == null) return
        nexo.setUpdate(Stage.idle)
        Notices(context).updateGone()
        delay(20_000)
        var next = 0L
        while (true) {
            // Con datos móviles o sin red se espera al wifi: en cuanto llega, se mira.
            if (auto && SystemClock.elapsedRealtime() >= next && !metered()) {
                val done = look()
                next = SystemClock.elapsedRealtime() + if (done) EVERY else RETRY
            }
            // Sin nadie delante: al instalar, Android cierra la app y la vuelve a arrancar.
            val new = ready?.version
            if (auto && silent && new != null && new != tried && !App.inUse && nexo.state.value?.busy == false) {
                tried = new
                runCatching { install() }
            }
            delay(TICK)
        }
    }

    private val auto get() = nexo.state.value?.me?.update?.auto == true

    private fun metered() = context.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered

    /** Mira si hay otra y la baja. Devuelve `false` si no se ha podido. */
    suspend fun look(): Boolean = turn.withLock {
        val before = ready
        if (before == null) nexo.setUpdate(Stage.busy)
        try {
            val new = withContext(Dispatchers.IO) { fetch() }
            ready = new
            if (new == null) nexo.setUpdate(Stage.latest)
            else {
                nexo.setUpdate(if (silent) Stage.ready else Stage.manual, new.version)
                if (!silent && auto && !App.visible && new.version != told) {
                    told = new.version
                    Notices(context).update(new.version, null)
                }
            }
            true
        } catch (e: CancellationException) {
            throw e
        } catch (_: Exception) {
            nexo.setUpdate(if (before == null) Stage.idle else if (silent) Stage.ready else Stage.manual, before?.version)
            false
        }
    }

    private suspend fun fetch(): Release? {
        // Una versión recién creada tarda unos minutos en tener sus archivos.
        val list = open(nexo.listUrl() ?: return null)?.use(::text) ?: return null
        val new = nexo.newer(list)
        val apk = new?.let(::file)
        dir.listFiles().orEmpty().filter { it != apk }.forEach { it.delete() }
        if (new == null || apk == null || (apk.isFile && new.matches(apk.inputStream()))) return new
        val part = File(dir.apply { mkdirs() }, "parte")
        val same = (open(new.url) ?: throw IOException("aún no está")).use { from -> part.outputStream().use { new.matches(from, it) } }
        if (!same) { part.delete(); throw IOException("la descarga no es la anunciada") }
        if (!part.renameTo(apk)) throw IOException("no se ha podido guardar")
        return new
    }

    /** La lista ocupa unos 5 KB. Leer más sería leer otra cosa. */
    private fun text(from: InputStream): String {
        val all = ByteArray(16 * 1024)
        var n = 0
        while (n < all.size) { val more = from.read(all, n, all.size - n); if (more < 0) break; n += more }
        return all.decodeToString(0, n)
    }

    private fun file(r: Release) = File(dir, "${r.version}.apk")

    private fun open(url: String): InputStream? {
        val c = URL(url).openConnection() as HttpURLConnection
        c.connectTimeout = 15_000
        c.readTimeout = 30_000
        return when (c.responseCode) {
            HttpURLConnection.HTTP_OK -> c.inputStream
            HttpURLConnection.HTTP_NOT_FOUND -> null
            else -> throw IOException("GitHub responde ${c.responseCode}")
        }
    }

    /** Copia lo que llega y dice si es, byte a byte, lo anunciado. */
    private fun Release.matches(from: InputStream, to: OutputStream? = null): Boolean {
        val hash = MessageDigest.getInstance("SHA-256")
        val buffer = ByteArray(256 * 1024)
        var total = 0L
        while (total <= size) {
            val n = from.read(buffer)
            if (n < 0) break
            total += n
            hash.update(buffer, 0, n)
            to?.write(buffer, 0, n)
        }
        return total == size && hash.digest().joinToString("") { "%02x".format(it) }.equals(sha256, ignoreCase = true)
    }

    /** Se la da a Android. Si tiene que preguntar, [UpdateReceiver] enseña la pregunta. */
    suspend fun install() = turn.withLock {
        val new = ready ?: throw IOException("Vuelve a buscarla: ya no está aquí")
        withContext(Dispatchers.IO) {
            val installer = context.packageManager.packageInstaller
            val params = SessionParams(SessionParams.MODE_FULL_INSTALL).apply {
                setAppPackageName(context.packageName)
                setSize(new.size)
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) setRequireUserAction(SessionParams.USER_ACTION_NOT_REQUIRED)
            }
            // Las que se quedaran a medias.
            installer.mySessions.forEach { runCatching { installer.abandonSession(it.sessionId) } }
            installer.openSession(installer.createSession(params)).use { session ->
                session.openWrite("NexoDrop", 0, new.size).use { to ->
                    if (!file(new).inputStream().use { new.matches(it, to) }) { ready = null; throw IOException("La descarga se ha estropeado. Vuelve a buscarla") }
                    session.fsync(to)
                }
                val answer = Intent(context, UpdateReceiver::class.java).putExtra("version", new.version)
                // Android rellena la respuesta, así que tiene que poder cambiarse; va a una clase concreta de esta app.
                val mutable = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(context, 0, answer, PendingIntent.FLAG_UPDATE_CURRENT or mutable).intentSender)
            }
        }
    }

    /** La persona acaba de volver de dar el permiso, o de no darlo. */
    suspend fun permissionChanged() { ready?.let { nexo.setUpdate(if (silent) Stage.ready else Stage.manual, it.version) } }

    /** Android no la ha instalado. Queda en Ajustes para cuando la persona quiera. */
    suspend fun refused(version: String) { nexo.setUpdate(Stage.manual, version) }

    private companion object {
        const val EVERY = 6 * 3600_000L
        const val RETRY = 600_000L
        const val TICK = 120_000L
    }
}

/** Lo que contesta Android al instalar. Si sale bien no llega nada: la app ya es la nueva. */
class UpdateReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val version = intent.getStringExtra("version") ?: return
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_SUCCESS -> Unit
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                val question = IntentCompat.getParcelableExtra(intent, Intent.EXTRA_INTENT, Intent::class.java)?.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) ?: return
                if (!App.visible || runCatching { context.startActivity(question) }.isFailure) Notices(context).update(version, question)
            }
            // La persona ha dicho que no, o no cabe. Sigue en Ajustes.
            else -> {
                val pending = goAsync()
                CoroutineScope(Dispatchers.IO).launch { runCatching { App.updates.refused(version) }; pending.finish() }
            }
        }
    }
}
