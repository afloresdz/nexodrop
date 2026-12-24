package app.nexo.system

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.graphics.BitmapFactory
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
import app.nexo.ui.bytes
import app.nexo.ui.isImage
import app.nexo.ui.remaining
import java.io.File

/** Los avisos del sistema: el estado fijo, el envío en curso, las preguntas y lo recibido. */
class Notices(private val context: Context) {
    private val manager = NotificationManagerCompat.from(context)
    private var lastStatus = ""
    private val asked = mutableSetOf<Int>()

    fun status(s: Snapshot?): Notification {
        val near = s?.devices.orEmpty().filter { it.trusted && it.online }
        val title = when {
            s == null -> "Nexo"
            s.devices.none { it.trusted } -> "Añade tu primer equipo"
            near.isEmpty() -> "Ningún equipo cerca"
            near.size == 1 -> "Conectado con ${near[0].name}"
            else -> "Conectado con ${near.size} equipos"
        }
        val b = base(STATUS_CHANNEL).setContentTitle(title).setOngoing(true).setShowWhen(false).setGroup("estado")
            .setPriority(NotificationCompat.PRIORITY_MIN).setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setContentIntent(open()).setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_DEFERRED)
        if (near.size > 1) b.setContentText(near.joinToString { it.name })
        if (near.isNotEmpty() && s?.me?.clipboard == true) {
            b.addAction(R.drawable.ic_copy, "Enviar lo copiado", activity(ClipActivity::class.java, 1))
        }
        return b.build()
    }

    fun update(s: Snapshot) {
        val near = s.devices.filter { it.trusted && it.online }
        val now = "${near.map { it.name }}${s.me.clipboard}${s.devices.any { it.trusted }}"
        if (now != lastStatus) { lastStatus = now; post(STATUS, status(s)) }

        val live = s.transfers.filter { it.live && !(it.state == TransferState.waiting && !it.outgoing) }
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
            is Happened.Asked, is Happened.Copied -> Unit // Una la pinta `update`; la otra ya la enseña Android.
        }
    }

    private fun progress(live: List<Transfer>): Notification {
        val t = live.first()
        val size = live.sumOf { it.size }
        val percent = if (size > 0) (live.sumOf { it.done } * 100 / size).toInt() else 0
        val waiting = live.all { it.state == TransferState.waiting }
        val what = if (live.size > 1) "${live.size} envíos" else t.title
        val b = base(TRANSFER_CHANNEL).setOnlyAlertOnce(true).setOngoing(true).setContentIntent(open())
            .setContentTitle(if (t.outgoing) "$what a ${t.deviceName}" else "$what de ${t.deviceName}")
            .setContentText(if (waiting) "Esperando respuesta" else listOf("$percent %", remaining(t)).filter(String::isNotEmpty).joinToString(", quedan "))
            .setShortCriticalText("$percent %").setRequestPromotedOngoing(true)
            .setStyle(NotificationCompat.ProgressStyle().setProgress(percent).setProgressIndeterminate(waiting))
        if (live.size == 1) b.addAction(R.drawable.ic_x, "Cancelar", answer(AnswerReceiver.CANCEL, t.id))
        return b.build()
    }

    /** Una línea plegado y entero al abrirlo. */
    private fun NotificationCompat.Builder.setText(text: String) = setContentText(text).setStyle(NotificationCompat.BigTextStyle().bigText(text))

    private fun question(p: Prompt): Notification {
        val b = base(QUESTION_CHANNEL).setCategory(NotificationCompat.CATEGORY_CALL).setPriority(NotificationCompat.PRIORITY_HIGH)
            .setContentIntent(open()).setLargeIcon(ArtBitmap.of(context, p, 192)).setTimeoutAfter(90_000)
        when (val k = p.kind) {
            is Kind.Pair -> b.setContentTitle(p.deviceName).setText("¿Muestra el código ${k.code.take(3)} ${k.code.drop(3)}? Si es distinto, no lo aceptes.")
                .addAction(R.drawable.ic_x, "Es distinto", answer(AnswerReceiver.REJECT, p.id))
                .addAction(R.drawable.ic_check, "Es el mismo", answer(AnswerReceiver.ACCEPT, p.id))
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
        .setSmallIcon(R.drawable.ic_nexo).setColor(0xFF1F5BFF.toInt())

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
        private const val FLAGS = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        private const val STATUS_CHANNEL = "estado"
        private const val TRANSFER_CHANNEL = "envios"
        private const val QUESTION_CHANNEL = "preguntas"
        private const val RECEIVED_CHANNEL = "recibido"
        private const val HEADSET_CHANNEL = "cascos"

        fun channels(context: Context) {
            fun channel(id: String, name: String, level: Int, note: String) =
                NotificationChannel(id, name, level).apply { description = note; setShowBadge(level >= NotificationManager.IMPORTANCE_DEFAULT) }
            context.getSystemService(NotificationManager::class.java).createNotificationChannels(listOf(
                channel(STATUS_CHANNEL, "Conexión", NotificationManager.IMPORTANCE_MIN, "El aviso fijo que mantiene Nexo disponible con la app cerrada"),
                channel(TRANSFER_CHANNEL, "Envíos en curso", NotificationManager.IMPORTANCE_LOW, "Cuánto falta"),
                channel(QUESTION_CHANNEL, "Peticiones", NotificationManager.IMPORTANCE_HIGH, "Alguien quiere emparejarse, enviarte algo o abrir un enlace aquí"),
                channel(RECEIVED_CHANNEL, "Archivos recibidos", NotificationManager.IMPORTANCE_DEFAULT, "Para abrirlos con un toque"),
                channel(HEADSET_CHANNEL, "Cascos", NotificationManager.IMPORTANCE_LOW, "Cuando se van a otro equipo"),
            ))
        }
    }
}
