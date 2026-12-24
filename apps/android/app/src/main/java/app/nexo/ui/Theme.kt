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

/** Un estudio de fotografía: fondo sin costuras, luz suave y el color lo ponen las pantallas. Los mismos tonos que en el escritorio. */
@Immutable
class Palette(
    val dark: Boolean, val bg: Color, val lit: Color, val floor: Color, val ink: Color, val soft: Color, val card: Color,
    val line: Color, val fill: Color, val fill2: Color, val accent: Color, val bad: Color, val good: Color, val glow: Float, val veil: Color,
) {
    val onAccent = Color.White
}

private val Light = Palette(
    dark = false, bg = Color(0xFFEDEDEF), lit = Color.White, floor = Color(0xFFDCDCE0), ink = Color(0xFF131316), soft = Color(0xFF5F5F68),
    card = Color.White, line = Color(0x17000000), fill = Color(0x0E000000), fill2 = Color(0x1A000000), accent = Color(0xFF1F5BFF),
    bad = Color(0xFFC81E2C), good = Color(0xFF14875A), glow = .3f, veil = Color(0x5C1E1E24),
)
private val Dark = Palette(
    dark = true, bg = Color(0xFF0C0C0E), lit = Color(0xFF2A2A2F), floor = Color(0xFF17171A), ink = Color(0xFFF5F5F7), soft = Color(0xFFA9A9B3),
    card = Color(0xFF1E1E22), line = Color(0x1AFFFFFF), fill = Color(0x16FFFFFF), fill2 = Color(0x26FFFFFF), accent = Color(0xFF3F74FF),
    bad = Color(0xFFFF7A83), good = Color(0xFF4FD39A), glow = .62f, veil = Color(0x99000000),
)

private val LocalPalette = staticCompositionLocalOf { Light }
val C: Palette @Composable get() = LocalPalette.current

object Type {
    val hero = TextStyle(fontSize = 29.sp, lineHeight = 33.sp, fontWeight = FontWeight.Bold, letterSpacing = (-.7).sp)
    val title = TextStyle(fontSize = 22.sp, lineHeight = 27.sp, fontWeight = FontWeight.Bold, letterSpacing = (-.4).sp)
    val name = TextStyle(fontSize = 20.sp, lineHeight = 25.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-.3).sp)
    val body = TextStyle(fontSize = 15.sp, lineHeight = 21.sp)
    val strong = TextStyle(fontSize = 15.sp, lineHeight = 20.sp, fontWeight = FontWeight.SemiBold, letterSpacing = (-.1).sp)
    val small = TextStyle(fontSize = 13.sp, lineHeight = 17.sp, fontFeatureSettings = "tnum")
    val label = TextStyle(fontSize = 13.sp, lineHeight = 16.sp, fontWeight = FontWeight.Medium)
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
