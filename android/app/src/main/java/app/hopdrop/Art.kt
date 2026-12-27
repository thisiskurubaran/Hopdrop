package app.hopdrop

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** The logo: an h, whose arch lets a drop fall. The same shape as in brand/. */
fun DrawScope.mark(middle: Offset, width: Float, letter: Color, drop: Color) {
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

/** From one device to the other, over an arch of points. */
@Composable
fun Journey(from: String, to: String, fraction: Float? = null, size: Dp = 84.dp, arch: Dp = size * 2.75f) = CompositionLocalProvider(
    LocalLayoutDirection provides LayoutDirection.Ltr,
) {
    Column(verticalArrangement = Arrangement.spacedBy(14.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(contentAlignment = Alignment.BottomCenter) {
            val shown = if (fraction == null) null else {
                val value by animateFloatAsState(fraction.coerceIn(0f, 1f), if (tones.animated) tween(400) else snap())
                value
            }
            DotArch(shown, Modifier.width(arch).aspectRatio(1.92f), arch / 48)
            if (fraction != null) Text(
                "${(fraction * 100).toInt()}%", Modifier.padding(bottom = 2.dp),
                style = MaterialTheme.typography.displayLarge.copy(fontSize = 58.sp, lineHeight = 60.sp),
            )
        }
        // Each stands under its end of the arch.
        Row(horizontalArrangement = Arrangement.spacedBy(arch - size * 1.2f)) {
            for (shape in listOf(from, to)) Box(Modifier.width(size * 1.08f), Alignment.Center) { DeviceArt(shape, size) }
        }
    }
}
