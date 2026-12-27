package app.hopdrop

import android.graphics.Bitmap
import android.graphics.Paint
import android.provider.Settings
import android.util.LongSparseArray
import androidx.annotation.DrawableRes
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sin

// Everything is drawn with points of light, as on the website. Flat, and nothing is blurred.

/** Points that wait to be drawn, together with others of the same color and size. */
class Dots {
    private class Pile(var spots: FloatArray = FloatArray(256), var used: Int = 0)

    private val piles = LongSparseArray<Pile>()
    private val pen = Paint(Paint.ANTI_ALIAS_FLAG).apply { strokeCap = Paint.Cap.ROUND }

    fun put(x: Float, y: Float, radius: Float, color: Int) {
        // Half pixels are fine enough.
        val width = max(2, (radius * 4).roundToInt())
        val key = (color.toLong() shl 32) or width.toLong()
        val pile = piles[key] ?: Pile().also { piles.put(key, it) }
        if (pile.used + 2 > pile.spots.size) pile.spots = pile.spots.copyOf(pile.spots.size * 2)
        pile.spots[pile.used++] = x
        pile.spots[pile.used++] = y
    }

    fun draw(scope: DrawScope) {
        val canvas = scope.drawContext.canvas.nativeCanvas
        for (i in 0 until piles.size()) {
            val (key, pile) = piles.keyAt(i) to piles.valueAt(i)
            if (pile.used == 0) continue
            pen.color = (key shr 32).toInt()
            pen.strokeWidth = (key and 0xFFFF) / 2f
            canvas.drawPoints(pile.spots, 0, pile.used, pen)
            pile.used = 0
        }
    }
}

/** People can turn off all animations in the settings of their phone. */
@Composable
fun phoneAnimates(): Boolean {
    val context = LocalContext.current
    return remember { Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) > 0 }
}

/** Seconds that go round, or null while nothing should move, in the app or on the whole phone. */
@Composable
fun rememberTime(seconds: Float, run: Boolean = true): State<Float>? {
    if (!run || !tones.animated || !phoneAnimates()) return null
    return rememberInfiniteTransition().animateFloat(0f, seconds, infiniteRepeatable(tween((seconds * 1000).toInt(), easing = LinearEasing)))
}

private fun ease(t: Float) = t.coerceIn(0f, 1f).let { it * it * (3 - 2 * it) }

/** The logo's letter as points: x and y, with the ground at 0. */
private val letter: List<Offset> = buildList {
    val step = 25
    for (y in 184..840 step step) for (x in 286..718 step step) {
        val (px, py) = x + 6f to y + 3f
        val stem = hypot(px - 342, py - py.coerceIn(240f, 784f))
        val arch = if (py <= 560) kotlin.math.abs(hypot(px - 502, py - 560) - 160) else hypot(px - 662, py - 560)
        if (min(stem, arch) <= 54) add(Offset((px - 502) * SCALE, (840 - py) * SCALE))
    }
}
private val drop: List<Offset> = buildList {
    for (ring in 0..3) {
        val count = if (ring == 0) 1 else ring * 7
        repeat(count) { val a = it * 2 * PI.toFloat() / count; add(Offset(cos(a), sin(a)) * (ring * 24f * SCALE)) }
    }
}
private const val SCALE = 0.0042f
private const val DROP_X = (662 - 502) * SCALE
private const val FAR = 11f

/**
 * The logo standing on a wide floor of points. A drop falls from its arch and
 * sends a wave across the floor, more often while searching.
 */
@Composable
fun Scene(height: Dp, modifier: Modifier = Modifier, on: Boolean = true, searching: Boolean = false) {
    val tones = tones
    // Both rhythms and the slow turn fit into this a whole number of times.
    val time = rememberTime(14.4f, on)
    val dots = remember { Dots() }
    val bright = (if (on) MaterialTheme.colorScheme.onSurface else tones.off).toArgb()
    val depth = (if (on) tones.brand else tones.off).toArgb()
    val amber = (if (on) tones.amber else tones.off).toArgb()
    val (near, far) = tones.near.toArgb() to tones.far.toArgb()
    val round = if (searching) 2.4f else 3.6f
    Canvas(modifier.fillMaxWidth().height(height).clipToBounds()) {
        val now = time?.value ?: 1.35f
        val part = now % round
        val yaw = sin(now / 14.4f * 2 * PI.toFloat()) * 0.42f
        val (sy, cy) = sin(yaw) to cos(yaw)
        val (sp, cp) = sin(0.26f) to cos(0.26f)
        val unit = min(size.width / 5.2f, size.height / 3.75f)
        val middle = Offset(size.width / 2, size.height * 0.82f)
        val least = 0.55f * density

        fun put(x: Float, y: Float, z: Float, color: Int, radius: Float) {
            val z1 = z * cy - x * sy
            val away = FAR - (z1 * cp + y * sp)
            if (away < 1) return
            val scale = unit * FAR / away
            val at = Offset(middle.x + (x * cy + z * sy) * scale, middle.y - (y * cp - z1 * sp) * scale)
            if (at.x < 0 || at.x > size.width || at.y > size.height) return
            dots.put(at.x, at.y, max(least, radius * scale), color)
        }

        // The drop grows at the arch, falls, lies there as in the logo, and sinks in.
        val grown = if (time == null) 1f else ease(part / 0.45f) * (1 - ease((part - round + 0.3f) / 0.3f))
        val fallen = if (time == null) 1f else ((part - 0.5f) / 0.32f).coerceIn(0f, 1f).let { it * it }
        val age = part - 0.82f
        val life = min(2.4f, round - 0.82f)

        val wide = floor(size.width / unit * 0.75f / 0.4f).toInt() + 3
        for (row in -20..7) for (column in -wide..wide) {
            val (x, z) = column * 0.4f to row * 0.4f
            var lift = 0f
            if (on && age > 0 && age < life) {
                val off = hypot(x - DROP_X, z) - age * 3.6f
                lift = exp(-off * off * 2.6f) * 0.36f * (1 - age / life)
            }
            put(x, lift, z, if (lift > 0.17f) amber else if (lift > 0.04f) depth else if (row < -8) far else near, 0.012f + lift * 0.06f)
        }
        for (spot in letter) {
            put(spot.x, spot.y, -0.13f, depth, 0.019f)
            put(spot.x, spot.y, 0.13f, bright, 0.024f)
        }
        val center = (840 - (560 + 202 * fallen)) * SCALE
        for (spot in drop) put(DROP_X + spot.x * grown, center + spot.y * grown, 0.13f, amber, 0.026f)
        dots.draw(this)
    }
}

/** A symbol made of points. */
@Composable
fun DotIcon(@DrawableRes icon: Int, side: Dp, color: Color) {
    val context = LocalContext.current
    val dots = remember { Dots() }
    val spots = remember(icon) {
        val cells = 24
        val picture = Bitmap.createBitmap(cells, cells, Bitmap.Config.ARGB_8888)
        context.getDrawable(icon)?.mutate()?.run {
            setBounds(0, 0, cells, cells)
            draw(android.graphics.Canvas(picture))
        }
        buildList {
            for (y in 0 until cells) for (x in 0 until cells) {
                if (picture.getPixel(x, y) ushr 24 > 110) add(Offset((x + 0.5f) / cells, (y + 0.5f) / cells))
            }
        }
    }
    val tint = color.toArgb()
    Canvas(Modifier.size(side)) {
        for (spot in spots) dots.put(spot.x * size.width, spot.y * size.height, size.width / 24 * 0.36f, tint)
        dots.draw(this)
    }
}

/** An even row of points along a rounded rectangle. */
private fun Dots.frame(left: Float, top: Float, width: Float, height: Float, corner: Float, step: Float, radius: Float, color: Int) {
    val bend = corner * PI.toFloat() / 2
    val (across, down) = width - 2 * corner to height - 2 * corner
    val all = 2 * (across + down) + 4 * bend
    val count = (all / step).roundToInt()
    repeat(count) {
        var at = it * all / count
        val sides = floatArrayOf(across, bend, down, bend, across, bend, down, bend)
        var side = 0
        while (side < 7 && at > sides[side]) at -= sides[side++]
        val (right, bottom) = left + width to top + height
        fun curve(x: Float, y: Float, from: Float) = (from + at / corner).let { a -> put(x + cos(a) * corner, y + sin(a) * corner, radius, color) }
        val half = PI.toFloat() / 2
        when (side) {
            0 -> put(left + corner + at, top, radius, color)
            1 -> curve(right - corner, top + corner, -half)
            2 -> put(right, top + corner + at, radius, color)
            3 -> curve(right - corner, bottom - corner, 0f)
            4 -> put(right - corner - at, bottom, radius, color)
            5 -> curve(left + corner, bottom - corner, half)
            6 -> put(left, bottom - corner - at, radius, color)
            else -> curve(left + corner, top + corner, 2 * half)
        }
    }
}

/** A device drawn with points, with the logo on its screen. Lit while it can be reached. */
@Composable
fun DeviceArt(shape: String, size: Dp, on: Boolean = true) {
    val tones = tones
    val dots = remember { Dots() }
    val edge = (if (on) MaterialTheme.colorScheme.onSurface else tones.off).toArgb()
    val stand = (if (on) tones.accent else tones.off).toArgb()
    val sign = if (on) MaterialTheme.colorScheme.onSurface else tones.off
    val wide = when (shape) { "phone" -> 0.46f; "tablet" -> 0.66f; "desktop" -> 1.02f; else -> 1.06f }
    Canvas(Modifier.size(size * wide, size * 0.82f)) {
        val unit = size.toPx()
        val radius = 0.85.dp.toPx()
        val step = 3.1.dp.toPx()
        val floor = this.size.height - radius
        val middle = this.size.width / 2
        fun panel(width: Float, height: Float, corner: Float, mark: Float, above: Float = 0f) {
            val top = floor - unit * (above + height)
            dots.frame(middle - unit * width / 2, top, unit * width, unit * height, unit * corner, step, radius, edge)
            mark(Offset(middle, top + unit * height / 2), unit * mark, sign, if (on) tones.amber else tones.off)
        }
        fun line(width: Float, y: Float) {
            val count = (unit * width / step).roundToInt()
            for (i in 0..count) dots.put(middle + unit * width * (i.toFloat() / count - 0.5f), y, radius, stand)
        }
        when (shape) {
            "phone" -> panel(0.42f, 0.79f, 0.1f, 0.2f)
            "tablet" -> panel(0.62f, 0.78f, 0.07f, 0.25f)
            "desktop" -> {
                panel(0.98f, 0.6f, 0.05f, 0.26f, above = 0.18f)
                line(0.12f, floor - step * 1.4f)
                line(0.42f, floor)
            }
            else -> {
                panel(0.82f, 0.55f, 0.05f, 0.24f, above = 0.13f)
                line(0.92f, floor - step)
                line(1.02f, floor)
            }
        }
        dots.draw(this)
    }
}

/**
 * An arch of points that light up as far as a transfer is. Without a fraction,
 * the drop goes to and fro while something is awaited.
 */
@Composable
fun DotArch(fraction: Float?, modifier: Modifier = Modifier, pitch: Dp = 5.dp) {
    val tones = tones
    val dots = remember { Dots() }
    val time = rememberTime(4.8f)
    val lit = tones.brand.toArgb()
    val dim = tones.near.toArgb()
    val bright = MaterialTheme.colorScheme.onSurface.toArgb()
    Canvas(modifier) {
        val gap = pitch.toPx()
        val now = time?.value
        val ball = gap * 1.5f
        val outer = min(size.width / 2, size.height) - ball
        val center = Offset(size.width / 2, size.height - ball)
        val swing = if (now == null) 0.5f else (1 - cos(now / 4.8f * 2 * PI.toFloat())) / 2
        val head = fraction ?: swing
        for (row in 0..3) {
            val radius = outer - row * gap
            val count = (radius * PI.toFloat() / gap).roundToInt()
            for (i in 0..count) {
                val part = i.toFloat() / count
                val angle = PI.toFloat() * (1 + part)
                // A light that runs along what has arrived, or a short tail behind the drop.
                val glow = if (fraction == null) part.minus(head).let { exp(-it * it * 90) }
                else if (now == null || part > head) 0f
                else (part - (now / 2.4f % 1f) * max(head, 0.05f)).let { exp(-it * it * 260) }
                val on = if (fraction == null) glow > 0.25f else part <= head
                dots.put(
                    center.x + cos(angle) * radius, center.y + sin(angle) * radius, gap * (0.2f + 0.16f * glow + if (on) 0.06f else 0f),
                    if (glow > 0.6f && fraction != null) bright else if (on) lit else dim,
                )
            }
        }
        dots.draw(this)
        val angle = PI.toFloat() * (1 + head)
        drawCircle(tones.amber, ball, center + Offset(cos(angle), sin(angle)) * (outer - 1.5f * gap))
    }
}
