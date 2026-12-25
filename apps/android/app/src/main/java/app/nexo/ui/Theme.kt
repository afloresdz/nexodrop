package app.nexo.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp

/** Un estudio de fotografía: fondo sin costuras, luz suave y el color lo ponen las pantallas. Los tonos son los de `art/marca/colores.json`. */
@Immutable
class Palette(
    val dark: Boolean, val bg: Color, val lit: Color, val floor: Color, val ink: Color, val soft: Color, val card: Color,
    val line: Color, val fill: Color, val fill2: Color, val track: Color, val bad: Color, val good: Color, val glow: Float, val veil: Color,
    /** El azul dice dónde tocar: relleno de los botones y, algo más claro de noche, texto e iconos. */
    val accent: Color, val tint: Color,
) {
    val onAccent = Color.White
    /** El naranja es solo para lo que está en camino, siempre con su cifra. */
    val go = Color(0xFFFF6024)
}

private val Light = Palette(
    dark = false, bg = Color(0xFFEEEEF1), lit = Color.White, floor = Color(0xFFDDDDE2), ink = Color(0xFF16171C), soft = Color(0xFF5D606B),
    card = Color.White, line = Color(0x17000000), fill = Color(0x0E000000), fill2 = Color(0x1A000000), track = Color(0xFFE4E5EA),
    bad = Color(0xFFC81E2C), good = Color(0xFF14875A), glow = .3f, veil = Color(0x5C1E1E24), accent = Color(0xFF2459F5), tint = Color(0xFF2459F5),
)
private val Dark = Palette(
    dark = true, bg = Color(0xFF101013), lit = Color(0xFF2D2D33), floor = Color(0xFF1B1B1F), ink = Color(0xFFF6F6FA), soft = Color(0xFFB0B1BC),
    card = Color(0xFF202024), line = Color(0x1AFFFFFF), fill = Color(0x16FFFFFF), fill2 = Color(0x26FFFFFF), track = Color(0xFF424249),
    bad = Color(0xFFFF7A83), good = Color(0xFF4FD39A), glow = .62f, veil = Color(0x99000000), accent = Color(0xFF315FE5), tint = Color(0xFF86AAFF),
)

private val LocalPalette = staticCompositionLocalOf { Light }
val C: Palette @Composable get() = LocalPalette.current

object Type {
    val hero = TextStyle(fontSize = 29.sp, lineHeight = 33.sp, fontWeight = FontWeight.Bold, letterSpacing = (-.7).sp)
    val title = TextStyle(fontSize = 22.sp, lineHeight = 27.sp, fontWeight = FontWeight.Bold, letterSpacing = (-.4).sp)
    val figure = TextStyle(fontSize = 32.sp, lineHeight = 36.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-1.2).sp, fontFeatureSettings = "tnum")
    val name = TextStyle(fontSize = 20.sp, lineHeight = 25.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-.3).sp)
    val body = TextStyle(fontSize = 16.sp, lineHeight = 22.sp)
    val strong = TextStyle(fontSize = 16.sp, lineHeight = 21.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-.1).sp)
    val small = TextStyle(fontSize = 14.sp, lineHeight = 18.sp, fontFeatureSettings = "tnum")
    val label = TextStyle(fontSize = 13.sp, lineHeight = 17.sp, fontWeight = FontWeight.Medium)
}

@Composable
fun NexoTheme(content: @Composable () -> Unit) {
    val p = if (isSystemInDarkTheme()) Dark else Light
    val scheme = (if (p.dark) darkColorScheme() else lightColorScheme()).copy(
        primary = p.accent, onPrimary = p.onAccent, background = p.bg, surface = p.card, onSurface = p.ink, onBackground = p.ink,
        surfaceContainerLow = p.card, surfaceContainer = p.card, onSurfaceVariant = p.soft,
    )
    MaterialTheme(colorScheme = scheme) { CompositionLocalProvider(LocalPalette provides p, content = content) }
}

/** La mesa del estudio: luz arriba y un horizonte que apenas se nota. */
@Composable
fun studio(): Brush = C.let { Brush.verticalGradient(0f to it.lit, .2f to it.bg, .34f to it.bg, .47f to it.floor, .72f to it.bg, 1f to it.bg) }
