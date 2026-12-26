package app.hopdrop

import android.app.Activity
import android.os.Build
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin

// The logo's colors, always flat.
private val amber = Color(0xFFFFC53D)
private val ink = Color(0xFF10163A)
private val night = Color(0xFF0A0C16)

/** The colors to pick from. Those with a "#" work like any other the user may choose. */
val presetColors = listOf(
    "blue" to "Blue", "black" to "Black", "#1B7F4B" to "Green", "#C62839" to "Red", "#7A3FC4" to "Purple", "#C2410C" to "Orange",
)

fun mainColor(id: String) = when {
    id == "black" -> Color(0xFF1C1C1E)
    id.startsWith("#") -> Color(0xFF000000 or (id.drop(1).toLongOrNull(16) ?: 0x2746E8))
    else -> Color(0xFF2746E8)
}

/** What the screens need besides Material's colors. */
class Tones(
    val dark: Boolean,
    /** Behind the most important button, and on the drawn screens. */
    val brand: Color, val onBrand: Color,
    /** Tinted text and symbols. */
    val accent: Color,
    /** A pale version of the main color. */
    val soft: Color,
    val animated: Boolean = true,
) {
    val amber = app.hopdrop.amber
    /** For every second symbol. */
    val warm = if (dark) Color(0xFF3A2F16) else Color(0xFFFFF1D0)
    val onWarm = if (dark) amber else Color(0xFF8A5A00)
    val quiet = if (dark) Color(0xFF2A2D37) else Color(0xFFE9EBF0)
    val good = if (dark) Color(0xFF4CC97B) else Color(0xFF23A455)
    /** The case of a drawn device. */
    val case = if (dark) Color(0xFF565C70) else Color(0xFF20232F)
    val off = if (dark) Color(0xFF343846) else Color(0xFFB9BDCA)
}

private val LocalTones = staticCompositionLocalOf { tones("blue", false) }
val tones: Tones @Composable @ReadOnlyComposable get() = LocalTones.current

/** From 1 to 21. Text needs 4.5. */
private fun Color.contrast(other: Color): Float {
    val (a, b) = luminance() + 0.05f to other.luminance() + 0.05f
    return max(a, b) / min(a, b)
}

private fun Color.until(wanted: Float, back: Color, end: Color) =
    (0..20).map { lerp(this, end, it / 20f) }.firstOrNull { it.contrast(back) >= wanted } ?: end

/** Text stays readable on whatever color the user picks. The same rules as in Palette.swift. */
private fun tones(id: String, dark: Boolean): Tones {
    val color = mainColor(id)
    val brand = when {
        !dark -> color
        id == "black" -> Color(0xFF48484A)
        // A very dark color would not stand out from a dark screen.
        id.startsWith("#") -> if (color.contrast(Color(0xFF1C1C1E)) < 1.35f) lerp(color, Color.White, 0.2f) else color
        else -> Color(0xFF3D5AFE)
    }
    val accent = when {
        id == "black" -> if (dark) Color(0xFFD1D1D6) else color
        id.startsWith("#") -> if (dark) color.until(5f, Color(0xFF1C1C1E), Color.White) else color.until(5.5f, Color(0xFFF2F2F7), Color.Black)
        else -> if (dark) Color(0xFF8093FF) else color
    }
    val white = color.contrast(Color.White).let { it >= 4.5f || it > color.contrast(ink) }
    val soft = if (dark) lerp(brand, night, 0.7f) else lerp(brand, Color.White, 0.9f)
    return Tones(dark, brand, if (white) Color.White else ink, accent, soft)
}

/** Neutral, so that the main color is left for what can be tapped. */
private fun Tones.scheme() = (if (dark) darkColorScheme() else lightColorScheme()).run {
    val card = if (dark) Color(0xFF191B22) else Color.White
    val canvas = if (dark) Color(0xFF0C0D11) else Color(0xFFF4F5F8)
    val text = if (dark) Color(0xFFECEEF4) else Color(0xFF14161F)
    val second = if (dark) Color(0xFFA9ADBB) else Color(0xFF5E6373)
    copy(
        primary = accent, onPrimary = if (accent.contrast(Color.White) >= 4.5f) Color.White else ink,
        primaryContainer = soft, onPrimaryContainer = accent,
        secondary = accent, secondaryContainer = soft, onSecondaryContainer = accent,
        tertiary = onWarm, tertiaryContainer = warm, onTertiaryContainer = onWarm,
        background = canvas, onBackground = text, surface = canvas, onSurface = text,
        surfaceVariant = quiet, onSurfaceVariant = second, surfaceTint = Color.Transparent,
        outline = if (dark) Color(0xFF7D8292) else Color(0xFF7B8090), outlineVariant = if (dark) Color(0xFF30333E) else Color(0xFFDFE1E8),
        surfaceContainerLowest = card, surfaceContainerLow = card, surfaceContainer = card,
        surfaceContainerHigh = if (dark) Color(0xFF20232B) else Color.White, surfaceContainerHighest = quiet,
    )
}

/** How the user wants the app to look. */
data class Look(
    /** "light", "dark", or anything else for the system's. */
    val theme: String = "system",
    /** "blue", "black", "wallpaper", or a color such as "#1B7F4B". */
    val color: String = "blue",
    val animations: Boolean = true,
)

/** Only Android 12 and later know the wallpaper's colors. */
val hasWallpaperColors get() = Build.VERSION.SDK_INT >= 31

/** The logo's colors unless the user prefers others, so that Hopdrop looks like itself. */
@Composable
fun HopdropTheme(look: Look, content: @Composable () -> Unit) {
    val dark = when (look.theme) { "light" -> false; "dark" -> true; else -> isSystemInDarkTheme() }
    val context = LocalContext.current
    val wallpaper = if (look.color == "wallpaper" && Build.VERSION.SDK_INT >= 31) {
        if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else null
    val base = wallpaper?.run { Tones(dark, primary, onPrimary, primary, primaryContainer) } ?: tones(look.color, dark)
    val own = base.run { Tones(dark, brand, onBrand, accent, soft, look.animations) }
    CompositionLocalProvider(LocalTones provides own) {
        MaterialTheme(wallpaper ?: own.scheme(), content = content)
    }
}

/** The clock and battery follow the app's theme, which may differ from the system's. */
@Composable
fun SystemBarIcons() {
    val view = LocalView.current
    val dark = tones.dark
    val window = (view.context as? Activity)?.window ?: return
    SideEffect {
        WindowCompat.getInsetsController(window, view).run {
            isAppearanceLightStatusBars = !dark
            isAppearanceLightNavigationBars = !dark
        }
    }
}

/** The logo's dot, hopping along the logo's arch, while something is awaited. */
@Composable
fun HopLoader(modifier: Modifier = Modifier, arch: Color = tones.accent, weight: Float = 0.1f) {
    if (!tones.animated) return HopArch(modifier, arch, -PI.toFloat() / 4, weight)
    val turn by rememberInfiniteTransition().animateFloat(
        0f, 1f, infiniteRepeatable(tween(2400, easing = LinearEasing)),
    )
    // There and back, slowing down at both ends.
    HopArch(modifier, arch, -PI.toFloat() * (1 + cos(turn * 2 * PI.toFloat())) / 2, weight)
}

@Composable
private fun HopArch(modifier: Modifier, arch: Color, angle: Float, weight: Float) {
    val dot = tones.amber
    Canvas(modifier.aspectRatio(5f / 3)) {
        val line = size.width * weight
        val ball = max(line, size.width * 0.055f)
        val radius = (size.width - ball * 2) / 2
        val center = Offset(size.width / 2, size.height - ball)
        arch(arch, center, radius, line)
        drawCircle(dot, ball, Offset(center.x + cos(angle) * radius, center.y + sin(angle) * radius))
    }
}

/** The logo's arch, or the first part of it. */
fun DrawScope.arch(color: Color, center: Offset, radius: Float, line: Float, part: Float = 1f) = drawArc(
    color, 180f, 180f * part, false, Offset(center.x - radius, center.y - radius), Size(radius * 2, radius * 2),
    style = Stroke(line, cap = StrokeCap.Round),
)
