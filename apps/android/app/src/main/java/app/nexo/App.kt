package app.nexo

import android.app.Activity
import android.app.Application
import android.os.Bundle
import android.os.SystemClock
import app.nexo.engine.Nexo
import app.nexo.system.NexoService
import app.nexo.system.Notices
import app.nexo.system.Updates

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        Notices.channels(this)
        nexo = Nexo(this)
        updates = Updates(this)
        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityStarted(a: Activity) {
                // Cada vez que se vuelve, no solo al abrir: el motor puede haberse parado mientras tanto.
                if (shown == 0) NexoService.start(a)
                shown += 1
            }
            override fun onActivityStopped(a: Activity) { shown -= 1; leftAt = SystemClock.elapsedRealtime() }
            override fun onActivityCreated(a: Activity, state: Bundle?) = Unit
            override fun onActivityResumed(a: Activity) = Unit
            override fun onActivityPaused(a: Activity) = Unit
            override fun onActivitySaveInstanceState(a: Activity, state: Bundle) = Unit
            override fun onActivityDestroyed(a: Activity) = Unit
        })
    }

    companion object {
        @Volatile private var shown = 0
        /** Con la app delante, las preguntas salen en ella y no como avisos. */
        val visible get() = shown > 0

        @Volatile private var leftAt = 0L
        /** A la vista o recién dejada: ir a elegir unas fotos no es marcharse. */
        val inUse get() = visible || SystemClock.elapsedRealtime() - leftAt < 3 * 60_000

        /** El motor es uno por proceso: lo comparten la pantalla, el servicio y Compartir. */
        lateinit var nexo: Nexo
            private set
        lateinit var updates: Updates
            private set
    }
}
