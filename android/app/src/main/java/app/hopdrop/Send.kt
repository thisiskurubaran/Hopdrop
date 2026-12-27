package app.hopdrop

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

@Composable
fun SendScreen(app: Actions, status: Status, open: (String) -> Unit) = Page {
    val picker = rememberPicker(app)
    var opened by remember { mutableStateOf<Device?>(null) }
    app.result?.takeIf { it.sending }?.let { ResultCard(app, it) }
    if (app.notice.isNotEmpty()) MessageCard(R.drawable.ic_info, app.notice, null, app::closeNotice)
    val alone = status.favorites.isEmpty() && status.others.isEmpty()
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Scene(if (alone) 180.dp else 116.dp, Modifier.bleed(), searching = alone)
        Kinds { picker(it, null) }
    }
    Devices(app, status, null, open) { opened = it }
    opened?.let { device ->
        DeviceSheet(app, device, status.favorites.any { it.id == device.id }, { opened = null }) { picker(it, device) }
    }
}

/** What to send, in one frame with thin lines between. */
@Composable
fun Kinds(pick: (Kind) -> Unit) = Panel(Modifier.fillMaxWidth()) {
    BoxWithConstraints(Modifier.background(MaterialTheme.colorScheme.outlineVariant)) {
        val columns = if (maxWidth >= 520.dp) 6 else 3
        Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Kind.entries.chunked(columns).forEach { row ->
                Row(Modifier.height(IntrinsicSize.Max), Arrangement.spacedBy(1.dp)) {
                    row.forEach { kind ->
                        Column(
                            Modifier.weight(1f).fillMaxHeight().background(MaterialTheme.colorScheme.background)
                                .clickable(role = Role.Button) { pick(kind) }.padding(vertical = 12.dp, horizontal = 4.dp),
                            Arrangement.spacedBy(6.dp), Alignment.CenterHorizontally,
                        ) {
                            DotIcon(kind.icon, 44.dp, if (kind.ordinal % 2 == 1) tones.warmDots else MaterialTheme.colorScheme.onSurface)
                            Text(kind.label, style = MaterialTheme.typography.titleSmall, textAlign = TextAlign.Center)
                        }
                    }
                }
            }
        }
    }
}

/** Opens whatever choosing a kind takes, including our own dialogs. */
@Composable
private fun rememberPicker(app: Actions): (Kind, Device?) -> Unit {
    var open by remember { mutableStateOf<Pair<Kind, Device?>?>(null) }
    open?.let { (kind, device) ->
        if (kind == Kind.Text) InputDialog(t("Send text"), t("Text or link"), t("Next"), { open = null }, lines = 3) {
            app.choose(listOf(text(it)), device)
        } else AppSheet({ open = null }) { app.choose(listOf(it), device) }
    }
    return { kind, device -> if (kind == Kind.Text || kind == Kind.Apps) open = kind to device else app.pick(kind, device) }
}

/** The devices to send to. While choosing several, a tap marks one. */
@Composable
private fun Devices(app: Actions, status: Status, chosen: Set<String>?, help: ((String) -> Unit)? = null, pick: (Device) -> Unit) {
    var asking by rememberSaveable { mutableStateOf(false) }
    val near = status.favorites.map { it to true } + status.others.map { it to false }
    val card: @Composable (Device, Boolean) -> Unit = { device, favorite ->
        DeviceCard(device, favorite, chosen?.contains(device.id)) { pick(device) }
    }
    val offline = status.address.isEmpty()
    Section(if (near.isNotEmpty()) t("Nearby") else if (offline) t("Not connected") else t("Looking for devices"), {
        if (status.scanning) CircularProgressIndicator(Modifier.padding(14.dp).size(20.dp), strokeWidth = 2.5.dp)
        else IconAction(R.drawable.ic_refresh, t("Search again"), app::rescan)
    }) {
        if (near.isEmpty()) Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
            if (app.outbox != null) Scene(200.dp, Modifier.bleed(), searching = true)
            Column {
                OwnName(app, status)
                Text(if (offline) t("Connect to Wi-Fi to find devices nearby.") else t("Open Hopdrop on the other device."), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Pill(t("Enter an address"), Tone.Soft) { asking = true }
                if (help != null) Pill(t("Help"), Tone.Soft) { help("Troubleshooting") }
            }
        } else {
            val cells = near.map<_, @Composable () -> Unit> { (device, favorite) -> { card(device, favorite) } }
            Grid(cells + @Composable { AddressCard { asking = true } })
        }
    }
    if (status.elsewhere.isNotEmpty()) Section(t("Paired")) { Grid(status.elsewhere.map<_, @Composable () -> Unit> { { card(it, false) } }) }
    if (asking) InputDialog(t("Enter an address"), t("Such as 192.168.1.20, or just 20"), t("Find"), { asking = false }, done = app::find)
}

/** As many side by side as fit, all of the same height. */
@Composable
private fun Grid(cells: List<@Composable () -> Unit>) = BoxWithConstraints {
    val least = 150.dp * LocalDensity.current.fontScale.coerceIn(1f, 1.6f)
    val columns = ((maxWidth + 12.dp) / (least + 12.dp)).toInt().coerceIn(1, 5)
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        cells.chunked(columns).forEach { row ->
            Row(Modifier.height(IntrinsicSize.Max), Arrangement.spacedBy(12.dp)) {
                row.forEach { Box(Modifier.weight(1f).fillMaxHeight(), propagateMinConstraints = true) { it() } }
                repeat(columns - row.size) { Spacer(Modifier.weight(1f)) }
            }
        }
    }
}

/** A device, what it looks like, and what a tap does. */
@Composable
private fun DeviceCard(device: Device, favorite: Boolean, chosen: Boolean?, tap: () -> Unit) = Panel(
    Modifier.fillMaxWidth().semantics {
        if (chosen != null) selected = chosen
        if (favorite) stateDescription = t("Favorite")
    },
    if (chosen == true) tones.accent else null, tap,
) {
    Column(Modifier.fillMaxHeight().padding(14.dp)) {
        Box(Modifier.fillMaxWidth().padding(bottom = 12.dp)) {
            DeviceArt(device.shape, 70.dp)
            if (favorite) Icon(painterResource(R.drawable.ic_star), null, Modifier.align(Alignment.TopEnd).size(18.dp), tones.onWarm)
        }
        Text(device.name, maxLines = 2, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.titleLarge.copy(fontSize = 19.sp, lineHeight = 23.sp))
        if (device.model.isNotEmpty() && !device.name.contains(device.model, ignoreCase = true)) Text(
            device.model, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis,
            style = MaterialTheme.typography.bodyMedium,
        )
        Spacer(Modifier.weight(1f).heightIn(min = 10.dp))
        if (chosen != null) Checkbox(chosen, null, Modifier.height(24.dp))
        else Row(Modifier.heightIn(min = 24.dp), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Text(t("Send"), color = tones.accent, style = MaterialTheme.typography.titleMedium)
            Icon(painterResource(R.drawable.ic_send), null, Modifier.size(18.dp), tones.accent)
        }
    }
}

/** Where the next device would be. */
@Composable
private fun AddressCard(tap: () -> Unit) {
    val line = MaterialTheme.colorScheme.outlineVariant
    val color = MaterialTheme.colorScheme.onSurfaceVariant
    Column(
        Modifier.fillMaxSize().heightIn(min = 140.dp).clip(MaterialTheme.shapes.medium).clickable(role = Role.Button, onClick = tap)
            .drawBehind {
                val width = 1.dp.toPx()
                drawRoundRect(
                    line, Offset(width / 2, width / 2), Size(size.width - width, size.height - width), CornerRadius(8.dp.toPx()),
                    Stroke(width, pathEffect = PathEffect.dashPathEffect(floatArrayOf(3.dp.toPx(), 4.dp.toPx()))),
                )
            }.padding(12.dp),
        Arrangement.spacedBy(10.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
    ) {
        Icon(painterResource(R.drawable.ic_add), null, tint = color)
        Text(t("Enter an address"), color = color, textAlign = TextAlign.Center, style = MaterialTheme.typography.labelLarge)
    }
}

@Composable
fun TargetScreen(
    app: Actions, status: Status, several: Set<String>?, choose: (Set<String>) -> Unit,
) = Column(Modifier.widthIn(max = 1000.dp)) {
    val outbox = app.outbox ?: return@Column
    val picker = rememberPicker(app)
    var sharing by rememberSaveable { mutableStateOf(false) }
    var adding by rememberSaveable { mutableStateOf(false) }
    var expanded by rememberSaveable { mutableStateOf(false) }

    Box(Modifier.weight(1f)) {
        Page {
            Group {
                val single = outbox.items.size == 1
                if (!single) Item(
                    t("{0} items", outbox.items.size), R.drawable.ic_file, if (outbox.size > 0) human(outbox.size) else null,
                    { expanded = !expanded },
                ) { Text(if (expanded) t("Hide") else t("Show")) }
                if (single || expanded) outbox.items.forEach { item ->
                    Item(item.name, item.kind.icon, item.size?.let { human(it) } ?: item.kind.label, warm = item.kind.ordinal % 2 == 1) {
                        IconAction(R.drawable.ic_close, t("Remove {0}", item.name)) { app.remove(item) }
                    }
                }
                Box {
                    Item(t("Add more"), R.drawable.ic_add, onClick = { adding = true }) {}
                    DropdownMenu(adding, { adding = false }) {
                        Kind.entries.forEach { kind ->
                            DropdownMenuItem(
                                { Text(kind.label) }, { adding = false; picker(kind, null) },
                                leadingIcon = { Icon(painterResource(kind.icon), null) },
                            )
                        }
                    }
                }
            }
            Devices(app, status, several) { device ->
                if (several == null) app.send(device.id)
                else choose(if (device.id in several) several - device.id else several + device.id)
            }
            if (several == null) Section(t("Someone else")) { Group {
                Item(t("Show a code"), R.drawable.ic_code, t("Scan it with Hopdrop on any network"), { app.send("code") })
                Item(t("Share a web link"), R.drawable.ic_web, t("Opens in a browser, without the app"), { sharing = true }, warm = true)
            } }
        }
    }
    if (several != null) Pill(
        when (several.size) { 0 -> t("Choose devices"); 1 -> t("Send to 1 device"); else -> t("Send to {0} devices", several.size) },
        modifier = Modifier.align(Alignment.CenterHorizontally).widthIn(max = 480.dp).fillMaxWidth().padding(16.dp),
        enabled = several.isNotEmpty(), large = true,
    ) { app.send(several) }
    if (sharing) LinkDialog(app.linkChoices, false, { sharing = false }, app::shareLink)
}
