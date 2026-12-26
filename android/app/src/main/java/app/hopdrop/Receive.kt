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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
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
        Modifier.widthIn(max = 1000.dp).fillMaxSize(), contentPadding = PaddingValues(16.dp, 4.dp, 16.dp, 24.dp),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(24.dp)) {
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
            Panel(Modifier.fillMaxWidth()) {
                Text(t("What you receive is listed here."), Modifier.padding(20.dp), MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        itemsIndexed(app.history, { _, entry -> entry.id }) { index, entry ->
            // One card, however many there are.
            val (top, bottom) = (if (index == 0) 24.dp else 0.dp) to (if (index == app.history.lastIndex) 24.dp else 0.dp)
            Box(Modifier.padding(bottom = 2.dp).clip(RoundedCornerShape(top, top, bottom, bottom))) { HistoryRow(app, entry) }
        }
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
private fun Identity(app: Actions, status: Status) = Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
    val on = !status.hidden
    Hero({ Beacon(it, on) }) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Column(Modifier.weight(1f)) {
                OwnName(app, status)
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Box(Modifier.size(8.dp).background(if (on) tones.good else MaterialTheme.colorScheme.outline, CircleShape))
                    Text(
                        if (on) t("Visible to nearby devices") else t("Receiving is off"),
                        color = MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }
            val label = t("Receiving")
            Toggle(on, Modifier.semantics { contentDescription = label }) { app.set("hidden", !it) }
        }
    }
    if (on) Text(
        when {
            status.acceptAll -> t("Everyone nearby can send to you without asking.")
            status.autoAccept -> t("Paired devices and favorites can send to you without asking.")
            else -> t("You’re always asked before anything is received.")
        },
        Modifier.padding(horizontal = 18.dp), MaterialTheme.colorScheme.onSurfaceVariant, style = MaterialTheme.typography.bodySmall,
    )
}

@Composable
private fun HistoryRow(app: Actions, entry: Received) {
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    var open by remember { mutableStateOf(false) }
    var explained by remember { mutableStateOf(false) }
    val files = entry.saved.filter { it.startsWith("content:") }
    val ago = DateUtils.getRelativeTimeSpanString(entry.time * 1000, System.currentTimeMillis(), DateUtils.MINUTE_IN_MILLIS)
    val size = if (entry.size > 0) " · " + human(entry.size) else ""
    Box {
        Item(
            entry.text ?: entry.title, if (entry.text != null) R.drawable.ic_text else R.drawable.ic_file,
            "${entry.peer} · $ago$size", { open = true },
        ) {}
        DropdownMenu(open, { open = false }) {
            val choice: @Composable (String, () -> Unit) -> Unit = { label, action ->
                DropdownMenuItem({ Text(label) }, { open = false; action() })
            }
            entry.text?.let { text ->
                choice(t("Copy text")) { clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) }
            }
            files.firstOrNull()?.let { file -> choice(t("Open")) { app.open(file) } }
            if (entry.text == null) choice(t("Open folder"), app::openFolder)
            choice(t("Information")) { explained = true }
            choice(t("Remove from list")) { app.forget(entry) }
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
            val content = if (entry.text != null) "" else
                "\n${count(entry.files)}, ${human(entry.size)}"
            SelectionContainer { Text(t("From {0}", entry.peer) + "\n$time$content") }
        },
        confirmButton = { TextButton({ explained = false }) { Text(t("Close")) } },
    )
}
