package app.hopdrop

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin

// The drawings are flat, and the same as in Art.swift.

/** A small drawing of a device, with the logo on its screen. Lit while it can be reached. */
@Composable
fun DeviceArt(shape: String, size: Dp, on: Boolean = true) {
    val tones = tones
    Canvas(Modifier.size(size * 1.08f, size * 0.82f)) {
        val unit = size.toPx()
        val floor = this.size.height
        val middle = this.size.width / 2
        /** A screen that stands this far above the floor. */
        fun panel(width: Float, height: Float, corner: Float, mark: Float, above: Float = 0f) {
            val outer = Size(unit * width, unit * height)
            val at = Offset(middle - outer.width / 2, floor - unit * above - outer.height)
            val edge = unit * 0.03f
            drawRoundRect(tones.case, at, outer, CornerRadius(unit * corner))
            drawRoundRect(
                if (on) tones.brand else tones.off, at + Offset(edge, edge), Size(outer.width - 2 * edge, outer.height - 2 * edge),
                CornerRadius(unit * (corner - 0.025f)),
            )
            val pale = Color.White.copy(alpha = 0.7f)
            mark(at + Offset(outer.width / 2, outer.height / 2), unit * mark, if (on) tones.onBrand else pale, if (on) tones.amber else pale)
        }
        when (shape) {
            "phone" -> panel(0.42f, 0.82f, 0.105f, 0.25f)
            "tablet" -> panel(0.62f, 0.80f, 0.07f, 0.3f)
            "desktop" -> {
                panel(0.98f, 0.62f, 0.05f, 0.32f, above = 0.165f)
                drawRect(tones.case.copy(alpha = 0.75f), Offset(middle - unit * 0.08f, floor - unit * 0.165f), Size(unit * 0.16f, unit * 0.12f))
                drawRoundRect(tones.case, Offset(middle - unit * 0.2f, floor - unit * 0.045f), Size(unit * 0.4f, unit * 0.045f), CornerRadius(unit))
            }
            else -> {
                panel(0.86f, 0.58f, 0.05f, 0.29f, above = 0.06f)
                drawRoundRect(
                    tones.case.copy(alpha = 0.75f), Offset(middle - unit * 0.53f, floor - unit * 0.06f), Size(unit * 1.06f, unit * 0.06f),
                    CornerRadius(unit * 0.03f),
                )
            }
        }
    }
}

/** The logo: an h, whose arch lets a drop fall. The same shape as in brand/. */
private fun DrawScope.mark(middle: Offset, width: Float, letter: Color, drop: Color) {
    val unit = width / 624
    val at = { x: Float, y: Float -> middle + Offset(x - 513, y - 512) * unit }
    val path = Path().apply {
        at(342f, 240f).let { moveTo(it.x, it.y) }
        at(342f, 784f).let { lineTo(it.x, it.y) }
        arcTo(Rect(at(342f, 400f), at(662f, 720f)), 180f, 180f, true)
    }
    drawPath(path, letter, style = Stroke(112 * unit, cap = StrokeCap.Round))
    drawCircle(drop, 78 * unit, at(662f, 762f))
}

/** The app's icon, gray while it is off. */
@Composable
private fun LogoTile(size: Dp, on: Boolean) {
    val tones = tones
    Canvas(Modifier.size(size)) {
        val pale = Color.White.copy(alpha = 0.8f)
        drawRoundRect(if (on) tones.brand else tones.off, cornerRadius = CornerRadius(this.size.width * 0.2266f))
        mark(center, this.size.width * 0.6f, if (on) tones.onBrand else pale, if (on) tones.amber else pale)
    }
}

/**
 * The logo in front of its own arch, which goes out in even bands, while the drop
 * hops along the outer one. The bands light up outwards while searching, and
 * inwards otherwise. All of them fit into the panel.
 */
@Composable
fun Beacon(modifier: Modifier = Modifier, on: Boolean = true, searching: Boolean = false) {
    val tones = tones
    val moving = on && tones.animated
    // Whole turns of both movements, so that neither jumps when it starts again.
    val time = if (moving) rememberInfiniteTransition().animateFloat(
        0f, 25.2f, infiniteRepeatable(tween(25_200, easing = LinearEasing)),
    ) else null
    val turn = 2 * PI.toFloat()
    Box(
        modifier.fillMaxWidth().height(172.dp).clip(RoundedCornerShape(16.dp))
            .background(if (on) tones.soft.copy(alpha = 0.55f) else tones.quiet.copy(alpha = 0.6f)),
        Alignment.BottomCenter,
    ) {
        Canvas(Modifier.matchParentSize()) {
            val now = time?.value ?: 0f
            val middle = Offset(size.width / 2, size.height)
            val outer = min(size.height - 20.dp.toPx(), size.width / 2 - 16.dp.toPx())
            for (band in 0..2) {
                // One after the other. Band 0 is the outer one.
                val late = (if (searching) band else -band) * 0.16f
                val wave = if (moving) 0.5f + 0.5f * cos((now / 2.8f + late) * turn) else 0f
                drawCircle((if (on) tones.accent else Color.Gray).copy(alpha = 0.07f + 0.08f * wave), outer * (1 - 0.24f * band), middle)
            }
            if (!on) return@Canvas
            // There and back, slowing down at both ends.
            val part = if (moving) (1 - cos(now / 3.6f * turn)) / 2 else 0.72f
            val angle = -PI.toFloat() * (0.94f - 0.88f * part)
            drawCircle(tones.amber, 8.dp.toPx(), middle + Offset(cos(angle) * outer, sin(angle) * outer))
        }
        // Small enough for the innermost band.
        Box(Modifier.padding(bottom = 16.dp)) { LogoTile(52.dp, on) }
    }
}

/**
 * From one device to the other, over the arch. Without a fraction, the dot hops
 * to and fro while something is awaited.
 */
@Composable
fun Journey(from: String, to: String, fraction: Float? = null, size: Dp = 92.dp) = CompositionLocalProvider(
    LocalLayoutDirection provides LayoutDirection.Ltr,
) {
    Column(verticalArrangement = Arrangement.spacedBy(14.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        val wide = Modifier.width(size * 2.1f)
        if (fraction == null) HopLoader(wide, tones.soft, 0.045f) else Box(contentAlignment = Alignment.BottomCenter) {
            Gauge(fraction, wide)
            Text(
                "${(fraction * 100).toInt()}%", Modifier.padding(bottom = 4.dp),
                style = MaterialTheme.typography.displaySmall.copy(fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum"),
            )
        }
        Row(horizontalArrangement = Arrangement.spacedBy(size * 0.95f)) {
            DeviceArt(from, size)
            DeviceArt(to, size)
        }
    }
}

/** The arch as a gauge, with the dot where the transfer is. */
@Composable
private fun Gauge(fraction: Float, modifier: Modifier) {
    val tones = tones
    val shown by animateFloatAsState(fraction.coerceIn(0f, 1f), if (tones.animated) tween(400) else snap())
    Canvas(modifier.aspectRatio(1.86f)) {
        val line = 9.dp.toPx()
        val radius = (size.width - line * 2.4f) / 2
        val center = Offset(size.width / 2, size.height - line * 1.2f)
        arch(tones.soft, center, radius, line)
        if (shown > 0) arch(tones.brand, center, radius, line, shown)
        val angle = PI.toFloat() * (1 + shown)
        drawCircle(tones.amber, line * 1.2f, center + Offset(cos(angle) * radius, sin(angle) * radius))
    }
}
