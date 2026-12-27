package app.hopdrop

import android.content.ClipData
import android.content.ClipboardManager
import android.icu.text.MeasureFormat
import android.icu.util.Measure
import android.icu.util.MeasureUnit
import android.text.format.Formatter
import androidx.annotation.DrawableRes
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.offset
import androidx.compose.ui.layout.layout
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

/** How far everything stays from the edges. */
val edge = 20.dp

@Composable
fun Page(content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.widthIn(max = 1000.dp).fillMaxSize().verticalScroll(rememberScrollState()).padding(edge, 4.dp, edge, 32.dp),
    Arrangement.spacedBy(28.dp), content = content,
)

/** Reaches over the edges of the page, so that a tap lights up the whole width. */
fun Modifier.bleed() = layout { content, limits ->
    val more = edge.roundToPx()
    val placed = content.measure(limits.offset(horizontal = 2 * more))
    layout(placed.width - 2 * more, placed.height) { placed.place(-more, 0) }
}

/** A thin line at the top or the bottom, from edge to edge of the page. */
@Composable
private fun Modifier.line(top: Boolean): Modifier {
    val color = MaterialTheme.colorScheme.outlineVariant
    return drawBehind {
        val y = if (top) 0f else size.height
        drawLine(color, Offset(edge.toPx(), y), Offset(size.width - edge.toPx(), y), 1.dp.toPx())
    }
}

/** An area with a thin frame. */
@Composable
fun Panel(modifier: Modifier = Modifier, edge: Color? = null, tap: (() -> Unit)? = null, content: @Composable () -> Unit) {
    val shape = MaterialTheme.shapes.medium
    val border = if (edge == null) BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant) else BorderStroke(2.dp, edge)
    if (tap == null) Surface(modifier, shape, MaterialTheme.colorScheme.background, border = border, content = content)
    else Surface(tap, modifier, shape = shape, color = MaterialTheme.colorScheme.background, border = border, content = content)
}

@Composable
fun Title(text: String, action: (@Composable () -> Unit)? = null) = Row(
    Modifier.heightIn(min = 48.dp), verticalAlignment = Alignment.CenterVertically,
) {
    Text(text, Modifier.weight(1f).semantics { heading() }, style = MaterialTheme.typography.headlineSmall)
    // Buttons are wider than what they show.
    if (action != null) Box(Modifier.offset(x = 12.dp)) { action() }
}

@Composable
fun Section(title: String, action: (@Composable () -> Unit)? = null, content: @Composable () -> Unit) = Column(
    verticalArrangement = Arrangement.spacedBy(6.dp),
) {
    Title(title, action)
    content()
}

/** Rows between thin lines. */
@Composable
fun Group(content: @Composable ColumnScope.() -> Unit) = Column(Modifier.bleed().line(top = false), content = content)

@Composable
private fun Line(
    title: String, detail: String?, @DrawableRes icon: Int?, warm: Boolean, modifier: Modifier = Modifier, lined: Boolean = true,
    trailing: (@Composable () -> Unit)?,
) = Row(
    (if (lined) modifier.line(top = true).padding(horizontal = edge) else modifier).fillMaxWidth().heightIn(min = 64.dp).padding(vertical = 12.dp),
    Arrangement.spacedBy(16.dp), Alignment.CenterVertically,
) {
    if (icon != null) Chip(icon, warm)
    Column(Modifier.weight(1f), Arrangement.spacedBy(2.dp)) {
        Text(title, maxLines = 2, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleMedium.copy(fontSize = 17.sp))
        if (detail != null) Text(detail, color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
    }
    trailing?.invoke()
}

@Composable
fun Item(
    title: String, @DrawableRes icon: Int?, detail: String? = null,
    onClick: (() -> Unit)? = null, warm: Boolean = false, trailing: (@Composable () -> Unit)? = null,
) = Line(
    title, detail, icon, warm, if (onClick == null) Modifier else Modifier.clickable(role = Role.Button, onClick = onClick),
    trailing = trailing ?: onClick?.let { { Icon(painterResource(R.drawable.ic_next), null, Modifier.size(20.dp), MaterialTheme.colorScheme.onSurfaceVariant) } },
)

/** A symbol at the start of a row. Every second one is warm. */
@Composable
fun Chip(@DrawableRes icon: Int, warm: Boolean = false) =
    Icon(painterResource(icon), null, Modifier.size(24.dp), if (warm) tones.onWarm else tones.accent)

enum class Tone { Brand, Soft, Quiet }

/** A button. The large ones end a screen, and the amber one is what most people want next. */
@Composable
fun Pill(
    text: String, tone: Tone = Tone.Brand, modifier: Modifier = Modifier, enabled: Boolean = true, large: Boolean = false, tap: () -> Unit,
) = Button(
    tap, modifier.heightIn(min = if (large) 58.dp else 46.dp), enabled, MaterialTheme.shapes.small,
    when (tone) {
        Tone.Brand -> ButtonDefaults.buttonColors(tones.amber, Color(0xFF08090F))
        else -> ButtonDefaults.buttonColors(Color.Transparent, if (tone == Tone.Soft) tones.accent else MaterialTheme.colorScheme.onSurface)
    },
    border = if (tone == Tone.Brand) null else BorderStroke(1.dp, MaterialTheme.colorScheme.outline),
    contentPadding = PaddingValues(18.dp, 8.dp),
) {
    val style = if (large) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge
    Text(text, textAlign = TextAlign.Center, style = if (tone == Tone.Brand) style.copy(fontWeight = FontWeight.SemiBold) else style)
}

@Composable
fun Toggle(on: Boolean, modifier: Modifier = Modifier, change: ((Boolean) -> Unit)?) = Switch(
    on, change, modifier, colors = SwitchDefaults.colors(
        checkedTrackColor = tones.brand, checkedThumbColor = tones.onBrand,
        uncheckedTrackColor = Color.Transparent, uncheckedThumbColor = MaterialTheme.colorScheme.outline, uncheckedBorderColor = MaterialTheme.colorScheme.outline,
    ),
)

/** The name others see. A tap changes it. */
@Composable
fun OwnName(app: Actions, status: Status) {
    var editing by rememberSaveable { mutableStateOf(false) }
    Row(
        Modifier.clip(RoundedCornerShape(8.dp)).clickable(onClickLabel = t("Rename"), role = Role.Button) { editing = true }.padding(vertical = 4.dp),
        Arrangement.spacedBy(8.dp), Alignment.CenterVertically,
    ) {
        Text(
            status.device, Modifier.weight(1f, fill = false),
            style = MaterialTheme.typography.headlineMedium,
        )
        Icon(painterResource(R.drawable.ic_edit), null, Modifier.size(18.dp), tones.accent)
    }
    if (editing) InputDialog(
        t("Name"), t("Name"), t("Save"), { editing = false }, status.device, hint = t("Leave it empty for the usual name."), empty = true,
    ) { app.set("name", it) }
}

/** What the device says it is. Otherwise its name often tells. */
val Device.shape get() = kind.ifEmpty {
    if (listOf("mac", "desktop", "laptop", "windows", "pc").any { name.contains(it, ignoreCase = true) }) "laptop" else "phone"
}

/** The symbol for a device in a list. */
@get:DrawableRes
val Device.icon get() = if (shape == "phone" || shape == "tablet") R.drawable.ic_device else R.drawable.ic_computer

/** Without a symbol, it stands in a dialog. */
@Composable
fun SwitchRow(
    title: String, detail: String?, on: Boolean, @DrawableRes icon: Int? = null, change: (Boolean) -> Unit,
) = Line(title, detail, icon, false, Modifier.toggleable(on, role = Role.Switch, onValueChange = change), lined = icon != null) { Toggle(on, change = null) }

@Composable
fun IconAction(@DrawableRes icon: Int, label: String, click: () -> Unit) =
    IconButton(click) { Icon(painterResource(icon), label) }

@Composable
fun ResultCard(app: Actions, p: Progress) {
    val failed = p.state == "failed"
    MessageCard(
        if (failed) R.drawable.ic_warning else R.drawable.ic_check,
        if (failed) t("Not finished") else if (p.sending) t("Sent") else t("Received"),
        when {
            failed -> p.message
            p.message.isNotEmpty() -> p.title + "\n" + t("Not everyone got it. {0}", p.message)
            else -> p.text ?: p.title
        },
        app::closeResult,
    ) {
        if (failed) return@MessageCard
        if (p.text != null) CopyButton(t("Copy text"), p.text)
        else if (!p.sending) {
            // The newest in the list is this one, if a list is kept.
            val file = app.history.firstOrNull()?.takeIf { it.title == p.title && it.peer == p.peer }?.file
            Pill(if (file != null) t("Open") else t("Open folder")) { if (file != null) app.open(file) else app.openFolder() }
        }
    }
}

@Composable
fun MessageCard(
    @DrawableRes icon: Int, title: String, detail: String?, close: () -> Unit, extra: @Composable () -> Unit = {},
) = Panel {
    Row(Modifier.fillMaxWidth().padding(start = 16.dp, top = 4.dp, bottom = 12.dp)) {
        Box(Modifier.padding(top = 12.dp)) { Chip(icon, icon == R.drawable.ic_warning) }
        Column(Modifier.weight(1f).padding(start = 16.dp, top = 12.dp), Arrangement.spacedBy(4.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium)
            if (!detail.isNullOrEmpty()) SelectionContainer { Text(detail, style = MaterialTheme.typography.bodyMedium) }
            Box(Modifier.padding(top = 8.dp)) { extra() }
        }
        IconAction(R.drawable.ic_close, t("Dismiss"), close)
    }
}

@Composable
fun Heading(title: String, detail: String) = Column(
    horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp),
) {
    Text(title, Modifier.semantics { heading() }, textAlign = TextAlign.Center, style = MaterialTheme.typography.headlineSmall)
    if (detail.isNotEmpty()) Text(detail, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
}

@Composable
fun CopyButton(label: String, text: String) {
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    Pill(label, Tone.Soft) { clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) }
}

@Composable
fun human(bytes: Long) = Formatter.formatFileSize(LocalContext.current, bytes)

fun count(files: Long) = if (files == 1L) t("1 file") else t("{0} files", files)

@Composable
fun seconds(count: Double): String =
    MeasureFormat.getInstance(LocalConfiguration.current.locales[0], MeasureFormat.FormatWidth.WIDE).format(Measure(count, MeasureUnit.SECOND))
