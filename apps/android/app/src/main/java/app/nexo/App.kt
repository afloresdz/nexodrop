package app.nexo

import android.app.Activity
import android.app.Application
import android.os.Bundle
import app.nexo.engine.Nexo
import app.nexo.system.Notices

class App : Application() {
    override fun onCreate() {
        super.onCreate()
        Notices.channels(this)
        nexo = Nexo(this)
        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityStarted(a: Activity) { shown += 1 }
            override fun onActivityStopped(a: Activity) { shown -= 1 }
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

        /** El motor es uno por proceso: lo comparten la pantalla, el servicio y Compartir. */
        lateinit var nexo: Nexo
            private set
    }
}
