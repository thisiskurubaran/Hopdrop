package app.hopdrop

import android.content.ClipData
import android.content.ClipboardManager
import android.text.format.DateUtils
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

@Composable
fun ReceiveScreen(app: Actions, status: Status) {
    var linking by rememberSaveable { mutableStateOf(false) }
    var clearing by rememberSaveable { mutableStateOf(false) }
    LazyColumn(
        Modifier.widthIn(max = 1000.dp).fillMaxSize(), contentPadding = PaddingValues(edge, 4.dp, edge, 32.dp),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(28.dp)) {
                app.result?.takeIf { !it.sending }?.let { ResultCard(app, it) }
                if (app.notice.isNotEmpty()) MessageCard(R.drawable.ic_info, app.notice, null, app::closeNotice)
                Identity(app, status)
                Group {
                    Item(t("Receive with a code"), R.drawable.ic_scan, onClick = app::scan)
                    Item(t("Receive through a link"), R.drawable.ic_web, t("Others send from a browser, without the app"), { linking = true }, true)
                    status.paired.firstOrNull()?.let {
                        Item(t("Get files from {0}", it.name), R.drawable.ic_download, t("Works while that device is showing a code."), app::fetchLast)
                    }
                }
                Title(t("Received"), if (app.history.isEmpty()) null else ({ TextButton({ clearing = true }) { Text(t("Clear")) } }))
            }
            Spacer(Modifier.height(8.dp))
        }
        if (app.history.isEmpty()) item {
            Text(t("What you receive is listed here."), color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        items(app.history, { it.id }) { entry -> Box(Modifier.bleed()) { HistoryRow(app, entry) } }
    }
    if (linking) LinkDialog(app.linkChoices, true, { linking = false }, app::openInbox)
    if (clearing) AlertDialog(
        onDismissRequest = { clearing = false },
        title = { Text(t("Clear the list?")) },
        text = { Text(t("The files stay where they are.")) },
        confirmButton = { TextButton({ clearing = false; app.forget(null as Received?) }) { Text(t("Clear")) } },
        dismissButton = { TextButton({ clearing = false }) { Text(t("Cancel")) } },
    )
}

/** Who this device is to others, and whether they can see it. */
@Composable
private fun Identity(app: Actions, status: Status) = Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
    val on = !status.hidden
    Scene(190.dp, Modifier.bleed(), on)
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Column(Modifier.weight(1f)) {
            OwnName(app, status)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Box(Modifier.size(8.dp).background(if (on) tones.amber else MaterialTheme.colorScheme.outline, CircleShape))
                Text(if (on) t("Visible to nearby devices") else t("Receiving is off"), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        val label = t("Receiving")
        Toggle(on, Modifier.semantics { contentDescription = label }) { app.set("hidden", !it) }
    }
    if (on) Text(asks(status), color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium)
}

/** Whether anything can arrive without a question. */
fun asks(status: Status) = when {
    status.hidden -> t("Receiving is off")
    status.acceptAll -> t("Everyone nearby can send to you without asking.")
    status.autoAccept -> t("Paired devices and favorites can send to you without asking.")
    else -> t("You’re always asked before anything is received.")
}

@Composable
private fun HistoryRow(app: Actions, entry: Received) {
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    var open by remember { mutableStateOf(false) }
    var explained by remember { mutableStateOf(false) }
    val first = entry.saved.firstOrNull { it.startsWith("content:") }
    val ago = DateUtils.getRelativeTimeSpanString(entry.time * 1000, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
    val size = if (entry.size > 0) " · " + human(entry.size) else ""
    // A tap does what is wanted most. Everything else is behind the dots.
    val tap = { if (entry.text != null) explained = true else if (entry.file != null) app.open(entry.file!!) else app.openFolder() }
    Item(
        entry.text ?: entry.title, if (entry.text != null) R.drawable.ic_text else R.drawable.ic_file,
        "${entry.peer} · $ago$size", tap,
    ) {
        Box(Modifier.offset(x = 12.dp)) {
            IconAction(R.drawable.ic_more, t("More options")) { open = true }
            Choices(open, { open = false }, app, entry, first) { explained = true }
        }
    }
    if (explained) AlertDialog(
        onDismissRequest = { explained = false },
        title = { Text(entry.title) },
        text = {
            val time = DateUtils.formatDateTime(
                LocalContext.current, entry.time * 1000,
                DateUtils.FORMAT_SHOW_DATE or DateUtils.FORMAT_SHOW_YEAR or DateUtils.FORMAT_SHOW_TIME,
            )
            val about = t("From {0}", entry.peer) + "\n$time" + if (entry.text != null) "" else "\n${count(entry.files)}, ${human(entry.size)}"
            Column(Modifier.verticalScroll(rememberScrollState()), Arrangement.spacedBy(16.dp)) {
                entry.text?.let { SelectionContainer { Text(it, color = MaterialTheme.colorScheme.onSurface, style = MaterialTheme.typography.bodyLarge) } }
                SelectionContainer { Text(about) }
            }
        },
        confirmButton = { TextButton({ explained = false }) { Text(t("Close")) } },
        dismissButton = entry.text?.let { text ->
            { TextButton({ explained = false; clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) }) { Text(t("Copy text")) } }
        },
    )
}

@Composable
private fun Choices(open: Boolean, close: () -> Unit, app: Actions, entry: Received, file: String?, explain: () -> Unit) = DropdownMenu(open, close) {
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    val choice: @Composable (String, () -> Unit) -> Unit = { label, action -> DropdownMenuItem({ Text(label) }, { close(); action() }) }
    entry.text?.let { text -> choice(t("Copy text")) { clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) } }
    if (file != null) choice(t("Open")) { app.open(file) }
    if (entry.text == null) choice(t("Open folder"), app::openFolder)
    choice(t("Information"), explain)
    choice(t("Remove from list")) { app.forget(entry) }
}
