package app.nexo.system

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.BitmapFactory
import android.os.Build
import android.view.View
import android.widget.RemoteViews
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.net.toUri
import app.nexo.App
import app.nexo.R
import app.nexo.engine.Happened
import app.nexo.engine.Kind
import app.nexo.engine.Prompt
import app.nexo.engine.Snapshot
import app.nexo.engine.Transfer
import app.nexo.engine.TransferState
import app.nexo.ui.ArtBitmap
import app.nexo.ui.MainActivity
import app.nexo.ui.PickActivity
import app.nexo.ui.bytes
import app.nexo.ui.isImage
import app.nexo.ui.remaining
import app.nexo.ui.speed
import java.io.File

/** Los avisos del sistema: el estado fijo, el envío en curso, las preguntas y lo recibido. */
class Notices(private val context: Context) {
    private val manager = NotificationManagerCompat.from(context)
    private var lastStatus = ""
    private val asked = mutableSetOf<Int>()
    private var sending = emptySet<Long>()

    fun status(s: Snapshot?): Notification {
        val near = s?.devices.orEmpty().filter { it.trusted && it.online }
        val title = when {
            s == null -> "NexoDrop"
            s.devices.none { it.trusted } -> "Añade tu primer equipo"
            near.isEmpty() -> "Sin equipos cerca"
            near.size == 1 -> "Conectado con ${near[0].name}"
            else -> "Conectado con ${near.size} equipos"
        }
        val b = base(STATUS_CHANNEL).setContentTitle(title).setOngoing(true).setShowWhen(false).setGroup("estado")
            .setPriority(NotificationCompat.PRIORITY_LOW).setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setContentIntent(open()).setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_DEFERRED)
        if (near.size > 1) b.setContentText(near.joinToString { it.name })
        else if (near.isEmpty() && s != null) b.setContentText("Abre NexoDrop en el otro equipo.")
        if (near.isNotEmpty() && s?.me?.clipboard == true) {
            // Android solo enseña lo copiado a la app que está delante: los dos abren una ventana un instante.
            val all = activity(ClipActivity::class.java, 1)
            val one = activity(PickActivity::class.java, 2)
            if (near.size == 1) b.addAction(R.drawable.ic_copy, "Copiar en ${near[0].name}", all)
            else b.addAction(R.drawable.ic_copy, "Copiar para todos", all).addAction(R.drawable.ic_copy, "Copiar para uno", one)
            // Android solo enseña esos botones al desplegar el aviso. Plegado, van en el sitio del texto.
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) b.setCustomContentView(RemoteViews(context.packageName, R.layout.aviso_copiar).apply {
                button(R.id.todos, if (near.size == 1) "Copiar en ${near[0].name}" else "A todos", "Copiar para todos".takeIf { near.size > 1 }, all)
                if (near.size == 1) setViewVisibility(R.id.uno, View.GONE) else button(R.id.uno, "A uno", "Copiar para uno", one)
            })
        }
        return b.build()
    }

    private fun RemoteViews.button(id: Int, text: String, spoken: String?, tap: PendingIntent) {
        setTextViewText(id, text)
        setTextViewCompoundDrawablesRelative(id, R.drawable.ic_aviso_copiar, 0, 0, 0)
        spoken?.let { setContentDescription(id, it) }
        setOnClickPendingIntent(id, tap)
    }

    fun update(s: Snapshot) {
        val near = s.devices.filter { it.trusted && it.online }
        val now = "${near.map { it.name }}${s.me.clipboard}${s.devices.any { it.trusted }}"
        if (now != lastStatus) { lastStatus = now; post(STATUS, status(s)) }

        val live = s.transfers.filter { it.live && !(it.state == TransferState.waiting && !it.outgoing) }
        // Lo enviado desde otra app: al acabar, la persona ya no está mirando esta.
        s.transfers.filter { it.id in sending && !it.live }.forEach { if (!App.visible) ended(it) }
        sending = live.filter { it.outgoing }.map { it.id }.toSet()
        if (live.isEmpty()) manager.cancel(TRANSFER) else post(TRANSFER, progress(live))

        val wanted = if (App.visible) emptyList() else s.prompts
        for (p in wanted) if (asked.add(p.notice)) post(p.notice, question(p))
        val gone = asked - wanted.map { it.notice }.toSet()
        gone.forEach(manager::cancel)
        asked -= gone
    }

    fun tell(event: Happened) {
        when (event) {
            is Happened.Files -> if (event.paths.isNotEmpty()) post(event.hashCode(), received(event))
            is Happened.Url -> url(event)
            is Happened.HeadsetLeft -> post(HEADSET, base(HEADSET_CHANNEL).setContentTitle("${event.name} suenan ahora en ${event.to}").setTimeoutAfter(8000).build())
            is Happened.HeadsetArrived -> manager.cancel(HEADSET)
            is Happened.Joined -> post(event.hashCode(), base(QUESTION_CHANNEL).setContentTitle("${event.name}, entre tus equipos").setContentText("Lo has emparejado desde ${event.by}").setAutoCancel(true).setContentIntent(open()).build())
            is Happened.Removed -> post(event.hashCode(), base(QUESTION_CHANNEL).setContentTitle("Este móvil ya no está entre tus equipos").setContentText("Lo han quitado desde ${event.by}").setAutoCancel(true).setContentIntent(open()).build())
            is Happened.Asked, is Happened.Copied -> Unit // Una la pinta `update`; la otra ya la enseña Android.
        }
    }

    /** Una versión nueva que Android no deja instalar sin preguntar. Al tocarlo pregunta, o explica cómo evitarlo. */
    fun update(version: String, question: Intent?) {
        val tap = if (question == null) PendingIntent.getActivity(context, 4, Intent(context, MainActivity::class.java).putExtra("device", MainActivity.SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), FLAGS)
            else PendingIntent.getActivity(context, 5, question, FLAGS)
        post(UPDATE, base(UPDATE_CHANNEL).setContentTitle("NexoDrop $version está lista").setContentText("Toca para actualizar").setAutoCancel(true).setOnlyAlertOnce(true).setContentIntent(tap).build())
    }

    /** La app acaba de arrancar: si había un aviso, puede que ya sea la nueva. */
    fun updateGone() = manager.cancel(UPDATE)

    private fun progress(live: List<Transfer>): Notification {
        val t = live.first()
        val size = live.sumOf { it.size }
        val percent = if (size > 0) (live.sumOf { it.done } * 100 / size).toInt() else 0
        val rate = live.sumOf { it.rate }
        val waiting = live.all { it.state == TransferState.waiting }
        val what = if (live.size > 1) "${live.size} envíos" else t.title
        val b = base(TRANSFER_CHANNEL).setOnlyAlertOnce(true).setOngoing(true).setContentIntent(open())
            .setContentTitle(if (t.outgoing) "$what a ${t.deviceName}" else "$what de ${t.deviceName}")
            .setContentText(if (waiting) "Esperando respuesta" else listOfNotNull(
                "$percent %", speed(rate).ifEmpty { null }, remaining(size - live.sumOf { it.done }, rate).let { if (it.isEmpty()) null else "quedan $it" },
            ).joinToString(", "))
            .setShortCriticalText("$percent %").setRequestPromotedOngoing(true)
            .setStyle(NotificationCompat.ProgressStyle().addProgressSegment(NotificationCompat.ProgressStyle.Segment(100).setColor(PROGRESS)).setProgress(percent).setProgressIndeterminate(waiting))
        if (live.size == 1) b.addAction(R.drawable.ic_x, "Cancelar", answer(AnswerReceiver.CANCEL, t.id))
        return b.build()
    }

    private fun ended(t: Transfer) {
        val what = if (t.files > 1) "${t.files} archivos" else t.title
        val (title, text) = when (t.state) {
            TransferState.done -> "Envío completado" to if (t.files > 1) "$what llegaron a ${t.deviceName}." else "$what llegó a ${t.deviceName}."
            TransferState.declined -> "${t.deviceName} no lo ha aceptado" to what
            TransferState.failed -> "No se completó el envío" to "$what a ${t.deviceName}: ${t.error ?: "vuelve a intentarlo"}."
            else -> return
        }
        val b = base(TRANSFER_CHANNEL).setContentTitle(title).setText(text).setAutoCancel(true).setContentIntent(open())
        if (t.state == TransferState.done) b.setTimeoutAfter(10 * 60_000)
        post(2_000_000 + (t.id % 1_000_000).toInt(), b.build())
    }

    /** Una línea plegado y entero al abrirlo. */
    private fun NotificationCompat.Builder.setText(text: String) = setContentText(text).setStyle(NotificationCompat.BigTextStyle().bigText(text))

    private fun question(p: Prompt): Notification {
        val b = base(QUESTION_CHANNEL).setCategory(NotificationCompat.CATEGORY_CALL).setPriority(NotificationCompat.PRIORITY_HIGH)
            .setContentIntent(open()).setLargeIcon(ArtBitmap.of(context, p, 192)).setTimeoutAfter(90_000)
        when (val k = p.kind) {
            // Se acepta dentro de la app: allí se compara el código y se dice de quién es el equipo.
            is Kind.Pair -> b.setContentTitle(p.deviceName).setText("Quiere emparejarse con este móvil")
                .addAction(R.drawable.ic_x, "Rechazar", answer(AnswerReceiver.REJECT, p.id))
                .addAction(R.drawable.ic_check, "Ver el código", open())
            is Kind.Files -> b.setContentTitle(p.deviceName)
                .setText("Quiere enviarte ${if (k.files > 1) "${k.files} archivos" else k.title}, ${bytes(k.size)}")
                .addAction(R.drawable.ic_x, "Rechazar", answer(AnswerReceiver.REJECT, p.id))
                .addAction(R.drawable.ic_check, "Aceptar", answer(AnswerReceiver.ACCEPT, p.id))
        }
        return b.build()
    }

    private fun received(e: Happened.Files): Notification {
        val first = File(e.paths[0])
        val title = if (e.paths.size > 1) "${e.paths.size} archivos de ${e.from}" else first.name
        val b = base(RECEIVED_CHANNEL).setContentTitle(title).setAutoCancel(true)
            .setContentText(if (e.paths.size > 1) e.paths.joinToString { File(it).name } else "De ${e.from}, en Descargas")
            .setContentIntent(PendingIntent.getActivity(context, e.hashCode(), Opening.intent(context, e.paths), FLAGS))
        if (isImage(first.name)) {
            val shape = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(first.path, shape)
            val small = BitmapFactory.Options().apply { inSampleSize = Integer.highestOneBit(maxOf(1, maxOf(shape.outWidth, shape.outHeight) / 900)) }
            BitmapFactory.decodeFile(first.path, small)?.let {
                b.setLargeIcon(it).setStyle(NotificationCompat.BigPictureStyle().bigPicture(it).bigLargeIcon(null as android.graphics.Bitmap?))
            }
        }
        return b.build()
    }

    /** Android no deja abrir otra app desde segundo plano: si Nexo no está delante, hace falta tocar el aviso. */
    private fun url(e: Happened.Url) {
        val view = Intent(Intent.ACTION_VIEW, e.url.toUri()).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (App.visible && runCatching { context.startActivity(view) }.isSuccess) return
        post(e.hashCode(), base(QUESTION_CHANNEL).setPriority(NotificationCompat.PRIORITY_HIGH).setAutoCancel(true)
            .setContentTitle("Abrir ${e.url.toUri().host?.removePrefix("www.") ?: "enlace"}").setContentText("Enviado desde ${e.from}")
            .setContentIntent(PendingIntent.getActivity(context, e.hashCode(), view, FLAGS)).build())
    }

    private fun base(channel: String) = NotificationCompat.Builder(context, channel)
        .setSmallIcon(R.drawable.ic_nexo).setColor(ACTION)

    private fun open() = activity(MainActivity::class.java, 0)
    private fun activity(target: Class<*>, code: Int) =
        PendingIntent.getActivity(context, code, Intent(context, target).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK), FLAGS)
    private fun answer(action: String, id: Long) = PendingIntent.getBroadcast(
        context, (id xor action.hashCode().toLong()).toInt(), Intent(context, AnswerReceiver::class.java).setAction(action).putExtra("id", id), FLAGS)

    private fun post(id: Int, n: Notification) {
        if (NexoService.canNotify(context)) try { manager.notify(id, n) } catch (_: SecurityException) { }
    }

    private val Prompt.notice get() = 1000 + (id % 1_000_000).toInt()

    companion object {
        const val STATUS = 1
        private const val TRANSFER = 2
        private const val HEADSET = 3
        private const val UPDATE = 4
        /** Los de la marca: azul para tocar, naranja para lo que está en camino. */
        private const val ACTION = 0xFF2459F5.toInt()
        private const val PROGRESS = 0xFFFF6024.toInt()
        private const val FLAGS = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        /** En «estado» Android dejaba el aviso plegado al final, sin los botones a mano. */
        private const val OLD_STATUS_CHANNEL = "estado"
        private const val STATUS_CHANNEL = "conexion"
        private const val TRANSFER_CHANNEL = "envios"
        private const val QUESTION_CHANNEL = "preguntas"
        private const val RECEIVED_CHANNEL = "recibido"
        private const val HEADSET_CHANNEL = "cascos"
        private const val UPDATE_CHANNEL = "versiones"

        fun channels(context: Context) {
            fun channel(id: String, name: String, level: Int, note: String) =
                NotificationChannel(id, name, level).apply { description = note; setShowBadge(level >= NotificationManager.IMPORTANCE_DEFAULT) }
            val manager = context.getSystemService(NotificationManager::class.java)
            manager.deleteNotificationChannel(OLD_STATUS_CHANNEL)
            manager.createNotificationChannels(listOf(
                channel(STATUS_CHANNEL, "Conexión", NotificationManager.IMPORTANCE_LOW, "El aviso fijo que mantiene NexoDrop disponible con la app cerrada, con los botones para copiar en los demás"),
                channel(TRANSFER_CHANNEL, "Envíos", NotificationManager.IMPORTANCE_LOW, "Cuánto falta y si han llegado"),
                channel(QUESTION_CHANNEL, "Peticiones", NotificationManager.IMPORTANCE_HIGH, "Alguien quiere emparejarse, enviarte algo o abrir un enlace aquí"),
                channel(RECEIVED_CHANNEL, "Archivos recibidos", NotificationManager.IMPORTANCE_DEFAULT, "Para abrirlos con un toque"),
                channel(HEADSET_CHANNEL, "Cascos", NotificationManager.IMPORTANCE_LOW, "Cuando se van a otro equipo"),
                channel(UPDATE_CHANNEL, "Versiones nuevas", NotificationManager.IMPORTANCE_LOW, "Solo si Android no deja instalarlas sin preguntar"),
            ))
        }
    }
}
