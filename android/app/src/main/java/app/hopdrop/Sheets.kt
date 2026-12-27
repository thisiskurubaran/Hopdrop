package app.hopdrop

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.focusTarget
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.graphics.drawable.toBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun InviteSheet(app: Actions, invite: Invite) = ModalBottomSheet(
    // Swiping it away would leave the sender waiting, so that declines.
    onDismissRequest = { app.answer(invite, false) },
    sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
) { InviteContent(app, invite) }

@Composable
fun InviteContent(app: Actions, invite: Invite) {
    // With a keyboard, Ctrl and Enter accept. Escape closes the sheet, which declines.
    val keys = remember { FocusRequester() }
    var agree by remember { mutableStateOf<(() -> Unit)?>(null) }
    LaunchedEffect(invite.id) { keys.requestFocus() }
    Column(
        Modifier.fillMaxWidth().padding(horizontal = edge).padding(bottom = 24.dp)
            .onPreviewKeyEvent {
                val both = it.isCtrlPressed && it.key == Key.Enter && it.type == KeyEventType.KeyDown
                if (both) agree?.invoke()
                both
            }
            .focusRequester(keys).focusTarget(),
        Arrangement.spacedBy(16.dp), Alignment.CenterHorizontally,
    ) {
        val other = app.status?.run { nearby + favorites + paired }?.find { it.name == invite.peer } ?: Device("", invite.peer)
        Journey(other.shape, Device("", "", app.status?.kind.orEmpty()).shape, size = 68.dp)
        Heading(
            t(if (invite.isText) "{0} wants to send text" else "{0} wants to send files", invite.peer),
            if (invite.isText) "" else "${invite.title}\n${count(invite.files)}, ${human(invite.size)}",
        )
        if (!invite.paired) Text(
            t("You haven’t paired with this device. Accept only if you expect this."),
            textAlign = TextAlign.Center, style = MaterialTheme.typography.bodyMedium,
        )
        var choosing by remember(invite.id) { mutableStateOf(false) }
        var skipped by remember(invite.id) { mutableStateOf(setOf<Int>()) }
        var names by remember(invite.id) { mutableStateOf(mapOf<Int, String>()) }
        var renaming by remember(invite.id) { mutableStateOf<Int?>(null) }
        if (choosing) LazyColumn(Modifier.weight(1f, fill = false).bleed()) {
            itemsIndexed(invite.choices) { index, file ->
                Item(
                    names[index] ?: file.name, R.drawable.ic_edit,
                    listOf(file.path.substringBeforeLast('/', ""), human(file.size)).filter { it.isNotEmpty() }.joinToString(", "),
                    { renaming = index },
                ) {
                    Checkbox(index !in skipped, { skipped = if (it) skipped - index else skipped + index })
                }
            }
        } else if (invite.choices.isNotEmpty()) TextButton({ choosing = true }) {
            Text(if (invite.choices.size == 1) t("Rename") else t("Choose or rename files"))
        }
        renaming?.let { index ->
            InputDialog(t("Rename file"), t("Name"), t("Rename"), { renaming = null }, names[index] ?: invite.choices[index].name) {
                names = if (it == invite.choices[index].name) names - index else names + (index to it)
            }
        }
        val wanted = invite.choices.indices.filter { it !in skipped }
        // Nothing special means everything, which also covers lists too long to send.
        val picks = if (skipped.isEmpty() && names.isEmpty()) null else wanted.associateWith { names[it] }
        val possible = wanted.isNotEmpty() || invite.choices.isEmpty()
        SideEffect { agree = if (possible) ({ app.answer(invite, true, picks) }) else null }
        Row(Modifier.padding(top = 8.dp), Arrangement.spacedBy(12.dp)) {
            Pill(t("Decline"), Tone.Quiet, Modifier.weight(1f), large = true) { app.answer(invite, false) }
            Pill(
                when {
                    skipped.isEmpty() -> t("Accept")
                    wanted.size == 1 -> t("Accept 1 file")
                    else -> t("Accept {0} files", wanted.size)
                },
                Tone.Brand, Modifier.weight(1f), possible, large = true,
            ) { app.answer(invite, true, picks) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DeviceSheet(
    app: Actions, device: Device, favorite: Boolean, close: () -> Unit, pick: (Kind) -> Unit,
) {
    var renaming by rememberSaveable { mutableStateOf(false) }
    if (renaming) return InputDialog(t("Rename favorite"), t("Name"), t("Save"), close, device.name) {
        app.setFavorite(device, true, it)
    }
    ModalBottomSheet(onDismissRequest = close, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)) {
        DeviceContent(app, device, favorite, close, { renaming = true }, pick)
    }
}

/** What can be done with a device. */
@Composable
fun DeviceContent(app: Actions, device: Device, favorite: Boolean, close: () -> Unit, rename: () -> Unit, pick: (Kind) -> Unit) {
    Column(Modifier.verticalScroll(rememberScrollState()).navigationBarsPadding().padding(horizontal = edge), Arrangement.spacedBy(20.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
            DeviceArt(device.shape, 60.dp)
            Text(t("Send to {0}", device.name), Modifier.weight(1f).semantics { heading() }, style = MaterialTheme.typography.headlineSmall)
        }
        Kinds { close(); pick(it) }
        Group {
            if (favorite) Item(t("Rename"), R.drawable.ic_edit, onClick = rename)
            Item(if (favorite) t("Remove from favorites") else t("Add to favorites"), R.drawable.ic_star, onClick = { close(); app.setFavorite(device, !favorite) }, warm = true) {}
        }
        Spacer(Modifier.height(4.dp))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AppSheet(close: () -> Unit, done: (Item) -> Unit) = ModalBottomSheet(onDismissRequest = close) {
    val context = LocalContext.current
    val apps by produceState<List<Pair<Item, ImageBitmap>>?>(null) {
        value = withContext(Dispatchers.IO) {
            installedApps(context).map { (item, icon) -> item to icon.toBitmap(96, 96).asImageBitmap() }
        }
    }
    Text(
        t("Send an app"), Modifier.padding(horizontal = edge, vertical = 8.dp).semantics { heading() },
        style = MaterialTheme.typography.headlineSmall,
    )
    when (val found = apps) {
        null -> CircularProgressIndicator(Modifier.align(Alignment.CenterHorizontally).padding(48.dp))
        else -> LazyColumn(Modifier.navigationBarsPadding()) {
            if (found.isEmpty()) item { Text(t("No apps besides those that came with the phone."), Modifier.padding(24.dp)) }
            items(found) { (item, icon) ->
                Surface({ close(); done(item) }, color = Color.Transparent) {
                    ListItem(
                        headlineContent = { Text(item.name) },
                        supportingContent = { Text(human(item.size ?: 0)) },
                        leadingContent = { Image(icon, null, Modifier.size(40.dp)) },
                        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                    )
                }
            }
        }
    }
}

/** How to share or receive through a web page. */
@Composable
fun LinkDialog(before: LinkChoices, receiving: Boolean, close: () -> Unit, open: (LinkChoices) -> Unit) {
    var needsPin by rememberSaveable { mutableStateOf(before.pin != null) }
    var pin by rememberSaveable { mutableStateOf(before.pin.orEmpty()) }
    var ask by rememberSaveable { mutableStateOf(before.ask) }
    var secure by rememberSaveable { mutableStateOf(before.secure) }
    val wrong = needsPin && pin.isNotBlank() && pin.trim().length !in 4..32
    AlertDialog(
        onDismissRequest = close,
        title = { Text(if (receiving) t("Receive through a link") else t("Share a web link")) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), Arrangement.spacedBy(8.dp)) {
                Text(
                    if (receiving) t("Anyone with the link can send files and text to this device from a browser on this network.")
                    else t("Anyone with the link can download this in a browser on this network."),
                )
                SwitchRow(t("Require a PIN"), null, needsPin) { needsPin = it }
                if (needsPin) OutlinedTextField(
                    pin, { pin = it }, Modifier.fillMaxWidth(), label = { Text(t("Your own PIN")) }, singleLine = true, isError = wrong,
                    supportingText = { Text(if (wrong) t("4 to 32 characters") else t("Leave it empty to have one chosen")) },
                )
                SwitchRow(t("Ask me about each visitor"), null, ask) { ask = it }
                SwitchRow(
                    t("Encrypt"),
                    if (secure) t("Browsers warn first, because they don’t know this device’s certificate.")
                    else t("Without this, others on the network could read along."),
                    secure,
                ) { secure = it }
            }
        },
        confirmButton = {
            TextButton({ close(); open(LinkChoices(pin.takeIf { needsPin }, ask, secure)) }, enabled = !wrong) {
                Text(if (receiving) t("Open link") else t("Share"))
            }
        },
        dismissButton = { TextButton(close) { Text(t("Cancel")) } },
    )
}

@Composable
fun InputDialog(
    title: String, label: String, action: String, close: () -> Unit,
    start: String = "", lines: Int = 1, hint: String = "", empty: Boolean = false,
    keyboard: KeyboardType = KeyboardType.Text, done: (String) -> Unit,
) {
    var text by rememberSaveable { mutableStateOf(start) }
    AlertDialog(
        onDismissRequest = close,
        title = { Text(title) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
                if (hint.isNotEmpty()) Text(hint)
                OutlinedTextField(text, { text = it }, Modifier.fillMaxWidth(), label = { Text(label) },
                    singleLine = lines == 1, minLines = lines, maxLines = if (lines == 1) 1 else 8,
                    keyboardOptions = KeyboardOptions(keyboardType = keyboard))
            }
        },
        confirmButton = { TextButton({ done(text); close() }, enabled = empty || text.isNotBlank()) { Text(action) } },
        dismissButton = { TextButton(close) { Text(t("Cancel")) } },
    )
}
