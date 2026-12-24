package app.nexo.system

import android.content.Context
import android.content.Intent
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat
import androidx.core.graphics.drawable.IconCompat
import app.nexo.engine.Device
import app.nexo.ui.ArtBitmap
import app.nexo.ui.MainActivity
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Los equipos emparejados salen, con su dibujo, en el menú Compartir de Android y al mantener pulsado el icono. */
object Shortcuts {
    private const val PREFIX = "equipo-"

    suspend fun publish(context: Context, devices: List<Device>) = withContext(Dispatchers.Default) {
        val list = devices.take(ShortcutManagerCompat.getMaxShortcutCountPerActivity(context) - 1).mapIndexed { i, d ->
            ShortcutInfoCompat.Builder(context, PREFIX + d.id)
                .setShortLabel(d.name).setRank(i).setLongLived(true)
                .setIcon(IconCompat.createWithAdaptiveBitmap(ArtBitmap.icon(context, d)))
                .setCategories(setOf("app.nexo.EQUIPO"))
                .setIntent(Intent(context, MainActivity::class.java).setAction(Intent.ACTION_VIEW).putExtra("device", d.id))
                .build()
        }
        runCatching { ShortcutManagerCompat.setDynamicShortcuts(context, list) }
    }

    /** El equipo elegido directamente en el menú Compartir. */
    fun chosen(intent: Intent): String? = intent.getStringExtra(ShortcutManagerCompat.EXTRA_SHORTCUT_ID)?.takeIf { it.startsWith(PREFIX) }?.removePrefix(PREFIX)
}
