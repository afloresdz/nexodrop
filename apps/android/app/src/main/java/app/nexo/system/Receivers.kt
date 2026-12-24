package app.nexo.system

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import app.nexo.App
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch

/** Vuelve a estar disponible al encender el móvil o al actualizar la app. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED || intent.action == Intent.ACTION_MY_PACKAGE_REPLACED) {
            if (Settings(context).background) NexoService.start(context)
        }
    }
}

/** Botones de los avisos: aceptar, rechazar o cancelar sin abrir la app. */
class AnswerReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val id = intent.getLongExtra("id", 0)
        val pending = goAsync()
        CoroutineScope(Dispatchers.IO).launch {
            runCatching {
                when (intent.action) {
                    ACCEPT -> App.nexo.answer(id, true)
                    REJECT -> App.nexo.answer(id, false)
                    CANCEL -> App.nexo.cancel(id)
                }
            }
            pending.finish()
        }
    }

    companion object {
        const val ACCEPT = "app.nexo.ACEPTAR"
        const val REJECT = "app.nexo.RECHAZAR"
        const val CANCEL = "app.nexo.CANCELAR"
    }
}
