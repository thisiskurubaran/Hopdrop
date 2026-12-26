package app.hopdrop

import androidx.annotation.DrawableRes
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp

@Composable
fun SettingsScreen(app: Actions, status: Status, open: (String) -> Unit) = Page {
    Panel(Modifier.fillMaxWidth(), tap = { open("This device") }) {
        Row(Modifier.padding(16.dp), Arrangement.spacedBy(16.dp), Alignment.CenterVertically) {
            Box(Modifier.size(76.dp).background(tones.soft.copy(alpha = 0.6f), RoundedCornerShape(16.dp)), Alignment.Center) {
                DeviceArt(Device("", "", status.kind).shape, 60.dp)
            }
            Column(Modifier.weight(1f)) {
                Text(status.device, style = MaterialTheme.typography.titleLarge)
                if (status.model != status.device) Text(status.model, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Icon(painterResource(R.drawable.ic_next), null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
    Group {
        Item(t("Receiving"), R.drawable.ic_download, onClick = { open("Receiving") })
        Item(t("Appearance"), R.drawable.ic_palette, onClick = { open("Appearance") }, warm = true)
        Item(t("Advanced"), R.drawable.ic_tune, onClick = { open("Advanced") })
        Item(t("Paired devices"), R.drawable.ic_link, onClick = { open("Paired devices") }, warm = true)
    }
    Section(t("Help")) {
        Group { app.help.forEach { page -> Item(page.title, null, onClick = { open(page.id) }) } }
    }
    Note("Hopdrop · " + t("Version {0}", app.version))
}

@Composable
fun ReceivingScreen(app: Actions, status: Status) = Page {
    Group {
        SwitchRow(t("Receiving"), t("Others can find this device and send to it."), !status.hidden, R.drawable.ic_radio) {
            app.set("hidden", !it)
        }
        if (!status.hidden) {
            SwitchRow(
                t("Accept from known devices"), t("Paired devices and favorites can send without asking."),
                status.autoAccept, R.drawable.ic_check, app::setAutoAccept,
            )
            SwitchRow(t("Accept from everyone"), t("Anyone on your network can send without asking."), status.acceptAll, R.drawable.ic_people) {
                app.set("accept_all", it)
            }
            SwitchRow(t("Ask new devices for a PIN"), t("Known devices don’t need it."), status.pin != null, R.drawable.ic_lock) {
                app.set("pin", if (it) "" else null)
            }
            status.pin?.let { pin ->
                EditItem(t("PIN"), R.drawable.ic_number, pin, pin, t("4 to 32 characters. Leave it empty for a new one.")) { app.set("pin", it) }
            }
        }
    }
    Section(t("Received files")) { Group {
        Item(t("Save to"), R.drawable.ic_folder, app.folderName ?: t("Downloads"), app::pickSaveFolder) {
            if (app.folderName != null) TextButton(app::resetSaveFolder) { Text(t("Use Downloads")) }
            else Icon(painterResource(R.drawable.ic_next), null)
        }
        SwitchRow(
            t("Save to gallery"), t("Pictures and videos go to the gallery instead of the folder."),
            app.gallery, R.drawable.ic_photo, app::saveToGallery,
        )
        SwitchRow(t("Keep a list of what you receive"), null, status.keepHistory, R.drawable.ic_history, app::setKeepHistory)
        SwitchRow(
            t("Close results by themselves"), t("After a few seconds. Text stays until you close it."),
            app.closesResults, R.drawable.ic_close,
        ) { app.closesResults = it }
    } }
}

@Composable
fun DeviceScreen(app: Actions, status: Status) = Page {
    Group {
        EditItem(t("Name"), R.drawable.ic_edit, status.device, status.device, t("Leave it empty for the usual name.")) { app.set("name", it) }
        ChoiceItem(
            t("Type"), Device("", "", status.kind).icon, status.kind,
            listOf("phone" to t("Phone"), "tablet" to t("Tablet"), "laptop" to t("Laptop"), "desktop" to t("Desktop")),
        ) { app.set("kind", it) }
        EditItem(t("Model"), R.drawable.ic_device, status.model, status.model, t("Leave it empty for the usual one.")) { app.set("model", it) }
        val number = status.address.substringAfterLast('.')
        Item(
            if (status.address.isEmpty()) t("Not connected") else "${status.address} (#$number)", R.drawable.ic_number,
            t("If another device can’t find this one, enter the address or just the number there."),
        )
    }
}

@Composable
fun AppearanceScreen(app: Actions) = Page {
    Group {
        ChoiceItem(
            t("Theme"), R.drawable.ic_theme, app.look.theme, listOf("system" to t("System"), "light" to t("Light"), "dark" to t("Dark")),
        ) { app.look = app.look.copy(theme = it) }
        ColorItem(app.look.color) { app.look = app.look.copy(color = it) }
        ChoiceItem(
            t("Language"), R.drawable.ic_text, app.language, listOf("" to t("System")) + Words.languages,
        ) { app.language = it }
        SwitchRow(t("Animations"), null, app.look.animations, R.drawable.ic_refresh) { app.look = app.look.copy(animations = it) }
    }
}

@Composable
fun PairedScreen(app: Actions, status: Status) = Page {
    var forgetting by remember { mutableStateOf<Device?>(null) }
    Group {
        if (status.paired.isEmpty()) Item(t("None yet"), R.drawable.ic_link, t("Devices pair when one scans the other’s code"))
        status.paired.forEach { device ->
            Item(device.name, R.drawable.ic_link) {
                TextButton({ forgetting = device }) { Text(t("Remove")) }
            }
        }
    }
    forgetting?.let { device ->
        AlertDialog(
            onDismissRequest = { forgetting = null },
            title = { Text(t("Remove {0}?", device.name)) },
            text = { Text(t("You’ll need a new code to pair again.")) },
            confirmButton = { TextButton({ forgetting = null; app.forget(device) }) { Text(t("Remove")) } },
            dismissButton = { TextButton({ forgetting = null }) { Text(t("Cancel")) } },
        )
    }
}

@Composable
fun AdvancedScreen(app: Actions, status: Status) = Page {
    LaunchedEffect(Unit) { app.findNetworks() }
    if (app.notice.isNotEmpty()) MessageCard(R.drawable.ic_warning, app.notice, null, app::closeNotice)
    Group {
        SwitchRow(
            t("Local network only"), t("Contacts no outside server. Devices on other networks can’t be reached."),
            status.localOnly, R.drawable.ic_web, app::setLocalOnly,
        )
        val port = status.ownPort?.toString() ?: t("Automatic")
        val shown = if (status.port != null && status.port != status.ownPort) t("{0} (now {1})", port, status.port) else port
        EditItem(
            t("Port"), R.drawable.ic_number, shown, status.ownPort?.toString().orEmpty(),
            t("For direct connections and web links. From 1024 to 65535, or empty to let the system choose. Changing it stops a running transfer."),
            KeyboardType.Number,
        ) { app.set("port", if (it.isBlank()) null else it.trim().toIntOrNull() ?: 0) }
        val networks = listOf("" to t("Automatic")) + app.networks.map { it.id to "${it.name} (${it.ip})" }
        val gone = status.network?.takeIf { chosen -> networks.none { it.first == chosen } }?.let { it to t("{0} (not connected)", it) }
        ChoiceItem(t("Network"), R.drawable.ic_web, status.network.orEmpty(), networks + listOfNotNull(gone)) { app.set("network", it) }
        ChoiceItem(
            t("Search time"), R.drawable.ic_history, status.searchTime.toString(),
            listOf(400, 800, 2000, 5000).map { "$it" to seconds(it / 1000.0) },
        ) { app.set("search_ms", it.toInt()) }
    }
    Note(t("The network is where web links open and Hopdrop searches. The search time is how long each device may take to answer."))
    Group {
        Item(t("Restart the connection"), R.drawable.ic_refresh, t("Can help when devices don’t find each other. Stops a running transfer."), app::restart)
    }
}

@Composable
fun HelpScreen(page: HelpPage?) = Page {
    page?.sections?.forEach { (title, text) ->
        Column(Modifier.padding(horizontal = 8.dp), Arrangement.spacedBy(4.dp)) {
            Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleMedium)
            SelectionContainer { Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant) }
        }
    }
}

@Composable
private fun Note(text: String) = Text(
    text, Modifier.padding(horizontal = 16.dp), MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodySmall,
)

/** A value that is typed in a dialog. */
@Composable
private fun EditItem(
    title: String, @DrawableRes icon: Int, value: String, text: String, hint: String,
    keyboard: KeyboardType = KeyboardType.Text, save: (String) -> Unit,
) {
    var editing by rememberSaveable { mutableStateOf(false) }
    Item(title, icon, value, { editing = true })
    if (editing) InputDialog(title, title, t("Save"), { editing = false }, text, hint = hint, empty = true, keyboard = keyboard, done = save)
}

/** The main color: a few to pick from, or any other by its hue, strength and brightness. */
@Composable
private fun ColorItem(value: String, choose: (String) -> Unit) {
    var choosing by rememberSaveable { mutableStateOf(false) }
    val name = if (value == "wallpaper") t("Like the wallpaper") else presetColors.find { it.first == value }?.second
    Item(t("Color"), R.drawable.ic_palette, name?.let { t(it) } ?: value, { choosing = true })
    if (!choosing) return
    val before = remember { value }
    var draft by rememberSaveable { mutableStateOf(value) }
    val parts = remember(draft) { FloatArray(3).also { android.graphics.Color.colorToHSV(mainColor(draft).toArgb(), it) } }
    // Black and white have no hue of their own, so remember where the slider was.
    var hue by rememberSaveable { mutableFloatStateOf(parts[0]) }
    val change = { h: Float, s: Float, v: Float ->
        hue = h
        draft = "#%06X".format(android.graphics.Color.HSVToColor(floatArrayOf(h, s, v)) and 0xFFFFFF)
        choose(draft)
    }
    AlertDialog(
        onDismissRequest = { choosing = false },
        title = { Text(t("Color")) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), Arrangement.spacedBy(16.dp)) {
                FlowRow(Modifier.selectableGroup(), Arrangement.spacedBy(8.dp), Arrangement.spacedBy(8.dp)) {
                    presetColors.forEach { (id, label) ->
                        val chosen = draft == id
                        Box(
                            Modifier.size(48.dp).border(if (chosen) 3.dp else 0.dp, if (chosen) MaterialTheme.colorScheme.onSurface else Color.Transparent, CircleShape)
                                .padding(6.dp).clip(CircleShape).background(mainColor(id))
                                .selectable(chosen, role = Role.RadioButton) { draft = id; choose(id) }
                                .semantics { contentDescription = t(label) },
                        )
                    }
                }
                if (hasWallpaperColors) TextButton({ choosing = false; choose("wallpaper") }) { Text(t("Like the wallpaper")) }
                Text(t("Any color"), style = MaterialTheme.typography.titleSmall)
                Box(Modifier.fillMaxWidth().heightIn(min = 40.dp).background(mainColor(draft), RoundedCornerShape(12.dp)))
                Amount(t("Hue"), hue / 360) { change(it * 360, parts[1], parts[2]) }
                Amount(t("Strength"), parts[1]) { change(hue, it, parts[2]) }
                Amount(t("Brightness"), parts[2]) { change(hue, parts[1], it) }
            }
        },
        confirmButton = { TextButton({ choosing = false }) { Text(t("Done")) } },
        dismissButton = { TextButton({ choosing = false; choose(before) }) { Text(t("Cancel")) } },
    )
}

@Composable
private fun Amount(name: String, value: Float, change: (Float) -> Unit) = Column {
    Text(name)
    Slider(value, change, Modifier.semantics { contentDescription = name })
}

/** A value that is chosen from a few. */
@Composable
private fun ChoiceItem(
    title: String, @DrawableRes icon: Int, value: String, choices: List<Pair<String, String>>, choose: (String) -> Unit,
) {
    var choosing by rememberSaveable { mutableStateOf(false) }
    Item(title, icon, choices.find { it.first == value }?.second ?: value, { choosing = true })
    if (choosing) AlertDialog(
        onDismissRequest = { choosing = false },
        title = { Text(title) },
        text = {
            Column(Modifier.selectableGroup().verticalScroll(rememberScrollState())) {
                choices.forEach { (id, label) ->
                    Row(
                        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).heightIn(min = 56.dp)
                            .selectable(id == value, role = Role.RadioButton) { choosing = false; choose(id) },
                        Arrangement.spacedBy(16.dp), Alignment.CenterVertically,
                    ) {
                        RadioButton(id == value, null)
                        Text(label, style = MaterialTheme.typography.bodyLarge)
                    }
                }
            }
        },
        confirmButton = {},
        dismissButton = { TextButton({ choosing = false }) { Text(t("Cancel")) } },
    )
}
