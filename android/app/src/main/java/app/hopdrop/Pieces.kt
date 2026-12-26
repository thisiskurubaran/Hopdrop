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
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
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
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun Page(content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.widthIn(max = 1000.dp).fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp, 4.dp, 16.dp, 24.dp),
    Arrangement.spacedBy(24.dp), content = content,
)

/** A card that lies on the page. */
@Composable
fun Panel(modifier: Modifier = Modifier, edge: Color? = null, tap: (() -> Unit)? = null, content: @Composable () -> Unit) {
    val color = MaterialTheme.colorScheme.surfaceContainerLow
    val shape = RoundedCornerShape(24.dp)
    val border = edge?.let { BorderStroke(2.dp, it) }
    if (tap == null) Surface(modifier, shape, color, border = border, content = content)
    else Surface(tap, modifier, shape = shape, color = color, border = border, content = content)
}

/** A panel with what belongs to it below, or beside it where there is room. */
@Composable
fun Hero(picture: @Composable (Modifier) -> Unit, words: @Composable () -> Unit) = Panel(Modifier.fillMaxWidth()) {
    BoxWithConstraints(Modifier.padding(8.dp)) {
        if (maxWidth >= 560.dp) Row(verticalAlignment = Alignment.CenterVertically) {
            picture(Modifier.width(320.dp))
            Box(Modifier.weight(1f).padding(start = 24.dp, end = 16.dp)) { words() }
        } else Column {
            picture(Modifier)
            Box(Modifier.fillMaxWidth().padding(start = 10.dp, end = 10.dp, top = 14.dp, bottom = 8.dp)) { words() }
        }
    }
}

@Composable
fun Title(text: String, action: (@Composable () -> Unit)? = null) = Row(
    Modifier.heightIn(min = 48.dp).padding(start = 4.dp), verticalAlignment = Alignment.CenterVertically,
) {
    Text(
        text, Modifier.weight(1f).semantics { heading() },
        style = MaterialTheme.typography.titleLarge.copy(fontSize = 20.sp, fontWeight = FontWeight.SemiBold),
    )
    action?.invoke()
}

@Composable
fun Section(title: String, action: (@Composable () -> Unit)? = null, content: @Composable () -> Unit) = Column {
    Title(title, action)
    content()
}

/** Rows that share a card. */
@Composable
fun Group(content: @Composable ColumnScope.() -> Unit) = Column(
    Modifier.clip(RoundedCornerShape(24.dp)), Arrangement.spacedBy(2.dp), content = content,
)

@Composable
fun Item(
    title: String, @DrawableRes icon: Int?, detail: String? = null,
    onClick: (() -> Unit)? = null, warm: Boolean = false, trailing: (@Composable () -> Unit)? = null,
) {
    val color = MaterialTheme.colorScheme.surfaceContainerLow
    val row = @Composable {
        ListItem(
            headlineContent = { Text(title, maxLines = 2, overflow = TextOverflow.Ellipsis) },
            supportingContent = detail?.let { { Text(it) } },
            leadingContent = icon?.let { { Chip(it, warm) } },
            trailingContent = trailing ?: onClick?.let { { Icon(painterResource(R.drawable.ic_next), null) } },
            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        )
    }
    if (onClick == null) Surface(color = color) { row() } else Surface(onClick, color = color) { row() }
}

/** A symbol on a soft square. Every second one is warm. */
@Composable
fun Chip(@DrawableRes icon: Int, warm: Boolean = false, side: Dp = 42.dp) = Box(
    Modifier.size(side).background(if (warm) tones.warm else tones.soft, RoundedCornerShape(side * 0.3f)), Alignment.Center,
) { Icon(painterResource(icon), null, Modifier.size(side * 0.5f), if (warm) tones.onWarm else tones.accent) }

enum class Tone { Brand, Soft, Quiet }

/** A round-ended button. The large ones end a screen. */
@Composable
fun Pill(
    text: String, tone: Tone = Tone.Brand, modifier: Modifier = Modifier, enabled: Boolean = true, large: Boolean = false, tap: () -> Unit,
) = Button(
    tap, modifier.heightIn(min = if (large) 56.dp else 44.dp), enabled,
    colors = when (tone) {
        Tone.Brand -> ButtonDefaults.buttonColors(tones.brand, tones.onBrand)
        Tone.Soft -> ButtonDefaults.buttonColors(tones.soft, tones.accent)
        Tone.Quiet -> ButtonDefaults.buttonColors(MaterialTheme.colorScheme.surfaceContainerHighest, MaterialTheme.colorScheme.onSurface)
    },
) { Text(text, textAlign = TextAlign.Center, style = if (large) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge) }

@Composable
fun Toggle(on: Boolean, modifier: Modifier = Modifier, change: ((Boolean) -> Unit)?) = Switch(
    on, change, modifier, colors = SwitchDefaults.colors(checkedTrackColor = tones.brand, checkedThumbColor = tones.onBrand),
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
            style = MaterialTheme.typography.titleLarge.copy(fontSize = 20.sp, fontWeight = FontWeight.SemiBold),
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

@Composable
fun SwitchRow(
    title: String, detail: String?, on: Boolean, @DrawableRes icon: Int? = null, change: (Boolean) -> Unit,
) = Surface(
    checked = on, onCheckedChange = change,
    color = if (icon == null) Color.Transparent else MaterialTheme.colorScheme.surfaceContainerLow, modifier = Modifier.semantics { role = Role.Switch },
) {
    ListItem(
        headlineContent = { Text(title) },
        supportingContent = detail?.let { { Text(it) } },
        leadingContent = icon?.let { { Chip(it) } },
        trailingContent = { Toggle(on, change = null) },
        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
    )
}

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
    ) { if (!failed && p.text != null) CopyButton(t("Copy text"), p.text) }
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
            extra()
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
    FilledTonalButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) }) { Text(label) }
}

@Composable
fun human(bytes: Long) = Formatter.formatFileSize(LocalContext.current, bytes)

fun count(files: Long) = if (files == 1L) t("1 file") else t("{0} files", files)

@Composable
fun seconds(count: Double): String =
    MeasureFormat.getInstance(LocalConfiguration.current.locales[0], MeasureFormat.FormatWidth.WIDE).format(Measure(count, MeasureUnit.SECOND))
