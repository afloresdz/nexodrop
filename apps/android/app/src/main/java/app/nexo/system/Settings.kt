package app.nexo.system

import android.content.Context
import androidx.core.content.edit

/** Lo poco que decide la app y no el motor. */
class Settings(context: Context) {
    private val store = context.getSharedPreferences("app", Context.MODE_PRIVATE)

    /** Seguir disponible con la app cerrada. */
    var background: Boolean
        get() = store.getBoolean("background", true)
        set(on) = store.edit { putBoolean("background", on) }

    /** Cómo se colocan los equipos. */
    var view: String?
        get() = store.getString("view", null)
        set(name) = store.edit { putString("view", name) }

    var askedToNotify: Boolean
        get() = store.getBoolean("askedToNotify", false)
        set(on) = store.edit { putBoolean("askedToNotify", on) }
}
