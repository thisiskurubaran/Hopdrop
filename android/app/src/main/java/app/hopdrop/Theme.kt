package app.hopdrop

import android.app.Activity
import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.core.view.WindowCompat
import kotlin.math.max
import kotlin.math.min

// The logo's colors, always flat.
private val amber = Color(0xFFFFC53D)
private val ink = Color(0xFF10163A)
private val night = Color(0xFF08090F)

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
    val warm = if (dark) Color(0xFF2A2415) else Color(0xFFFFF1D0)
    val onWarm = if (dark) amber else Color(0xFF8A5A00)
    /** Points may be brighter than text. */
    val warmDots = if (dark) amber else Color(0xFFD08A00)
    val quiet = if (dark) Color(0xFF161B36) else Color(0xFFE3E7F5)
    /** What is switched off, or cannot be reached. */
    val off = if (dark) Color(0xFF4A5480) else Color(0xFFA9B1CE)
    /** Points on the floor. */
    val near = if (dark) Color(0xFF38458A) else Color(0xFFA3AEDB)
    val far = if (dark) Color(0xFF222B57) else Color(0xFFCDD4EC)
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
        else -> Color(0xFF3F5CFF)
    }
    val accent = when {
        id == "black" -> if (dark) Color(0xFFD1D1D6) else color
        id.startsWith("#") -> if (dark) color.until(5f, Color(0xFF1C1C1E), Color.White) else color.until(5.5f, Color(0xFFF2F2F7), Color.Black)
        else -> if (dark) Color(0xFF8C9CFF) else color
    }
    val white = color.contrast(Color.White).let { it >= 4.5f || it > color.contrast(ink) }
    val soft = if (dark) lerp(brand, night, 0.7f) else lerp(brand, Color.White, 0.9f)
    return Tones(dark, brand, if (white) Color.White else ink, accent, soft)
}

/** Neutral, so that the main color is left for what can be tapped. */
private fun Tones.scheme() = (if (dark) darkColorScheme() else lightColorScheme()).run {
    val card = if (dark) Color(0xFF0D1020) else Color.White
    val canvas = if (dark) night else Color(0xFFF4F6FD)
    val text = if (dark) Color(0xFFF2F4FF) else ink
    val second = if (dark) Color(0xFF97A2CF) else Color(0xFF56608A)
    copy(
        primary = accent, onPrimary = if (accent.contrast(Color.White) >= 4.5f) Color.White else ink,
        primaryContainer = soft, onPrimaryContainer = accent,
        secondary = accent, secondaryContainer = soft, onSecondaryContainer = accent,
        tertiary = onWarm, tertiaryContainer = warm, onTertiaryContainer = onWarm,
        background = canvas, onBackground = text, surface = canvas, onSurface = text,
        surfaceVariant = quiet, onSurfaceVariant = second, surfaceTint = Color.Transparent,
        outline = if (dark) Color(0xFF6D78A8) else Color(0xFF7480AB), outlineVariant = if (dark) Color(0xFF262E55) else Color(0xFFCBD2EA),
        surfaceContainerLowest = card, surfaceContainerLow = card, surfaceContainer = card,
        surfaceContainerHigh = if (dark) Color(0xFF10142A) else Color.White, surfaceContainerHighest = quiet,
    )
}

/** How the user wants the app to look. */
data class Look(
    /** "light", "dark", or anything else for the system's. */
    val theme: String = "dark",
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
        MaterialTheme(wallpaper ?: own.scheme(), shapes = corners, typography = type(), content = content)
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

private val hanken = FontFamily(
    listOf(
        R.font.hanken_light to FontWeight.Light, R.font.hanken_regular to FontWeight.Normal,
        R.font.hanken_medium to FontWeight.Medium, R.font.hanken_semibold to FontWeight.SemiBold,
    ).map { (file, weight) -> Font(file, weight) },
)

/** Large and light. Letters that the font lacks come from the system's. */
@Composable
private fun type(): Typography {
    // Joined or stacked scripts must not be squeezed.
    val latin = t("Settings").all { it.code < 0x530 }
    fun TextStyle.own(weight: FontWeight? = null, tight: Float = 0f) =
        copy(fontFamily = hanken, fontWeight = weight ?: fontWeight, letterSpacing = if (latin) tight.em else 0.em)
    return Typography().run {
        copy(
            displayLarge = displayLarge.own(FontWeight.Light, -0.05f), displayMedium = displayMedium.own(FontWeight.Light, -0.05f),
            displaySmall = displaySmall.own(FontWeight.Light, -0.045f),
            headlineLarge = headlineLarge.own(FontWeight.Light, -0.04f), headlineMedium = headlineMedium.own(FontWeight.Light, -0.035f),
            headlineSmall = headlineSmall.own(FontWeight.Light, -0.03f),
            titleLarge = titleLarge.own(FontWeight.Normal, -0.025f), titleMedium = titleMedium.own(FontWeight.Medium, -0.01f),
            titleSmall = titleSmall.own(FontWeight.Medium),
            bodyLarge = bodyLarge.own(tight = -0.005f), bodyMedium = bodyMedium.own(), bodySmall = bodySmall.own(),
            labelLarge = labelLarge.own(FontWeight.Medium), labelMedium = labelMedium.own(FontWeight.Medium), labelSmall = labelSmall.own(FontWeight.Medium),
        )
    }
}

private val corners = Shapes(
    RoundedCornerShape(4.dp), RoundedCornerShape(6.dp), RoundedCornerShape(8.dp), RoundedCornerShape(10.dp), RoundedCornerShape(12.dp),
)
