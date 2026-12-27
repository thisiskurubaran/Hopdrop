package app.hopdrop

import android.content.ClipData
import android.content.ClipboardManager
import android.graphics.Bitmap
import android.text.format.DateUtils
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.material3.VerticalDivider
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import com.google.zxing.BarcodeFormat
import com.google.zxing.qrcode.QRCodeWriter

@Composable
fun TransferScreen(app: Actions, status: Status) = Column(
    Modifier.widthIn(max = 480.dp).fillMaxSize().padding(edge), horizontalAlignment = Alignment.CenterHorizontally,
) {
    val p = status.progress
    val context = LocalContext.current
    Column(
        Modifier.weight(1f).verticalScroll(rememberScrollState()),
        Arrangement.spacedBy(24.dp, Alignment.CenterVertically), Alignment.CenterHorizontally,
    ) {
        if (p.state == "waiting" && status.code.isNotEmpty()) {
            val link = status.code.startsWith("http")
            QrCode(status.code)
            Heading(
                if (status.link?.arrived != null) t("Open this link to send to this device")
                else if (link) t("Open this link in a browser") else t("Scan with Hopdrop"),
                if (status.link?.secure == true) t("The browser warns about the certificate first. Continue if the address matches.")
                else if (link) t("The other device must be on this network.") else t("This also pairs the two devices."),
            )
            if (link) SelectionContainer { Text(status.code, fontFamily = FontFamily.Monospace) }
            status.link?.pin?.let { SelectionContainer { Text(t("PIN") + " $it", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.headlineMedium) } }
            CopyButton(if (link) t("Copy link") else t("Copy code"), status.code)
            status.link?.visitors?.forEach { visitor ->
                Panel {
                    Column(Modifier.fillMaxWidth().padding(16.dp), Arrangement.spacedBy(12.dp)) {
                        Text(t("{0} opened the link", visitor.name), style = MaterialTheme.typography.titleMedium)
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Pill(t("Don’t allow"), Tone.Quiet, Modifier.weight(1f)) { app.answer(visitor, false) }
                            Pill(t("Allow"), Tone.Brand, Modifier.weight(1f)) { app.answer(visitor, true) }
                        }
                    }
                }
            }
            status.link?.incoming?.let { Arriving(it) }
            status.link?.arrived?.takeIf { it.isNotEmpty() }?.let { Arrivals(it) }
        } else {
            val moving = p.state == "transferring" && p.size > 0
            val own = Device("", "", status.kind).shape
            val other = (status.nearby + status.favorites + status.paired).find { it.name == p.peer }?.shape ?: Device("", p.peer).shape
            Journey(if (p.sending) own else other, if (p.sending) other else own, if (moving) p.bytes.toFloat() / p.size else null)
            Heading(
                when (p.state) {
                    "preparing" -> t("Reading files")
                    "waiting" -> t("Waiting for them to accept")
                    "connecting" -> t("Connecting")
                    "reconnecting" -> t("Connection lost, resuming")
                    else -> p.title
                },
                buildList {
                    if (p.peer.isNotEmpty()) add(t(if (p.sending) "To {0}" else "From {0}", p.peer))
                }.joinToString("\n"),
            )
            if (moving) {
                Panel(Modifier.fillMaxWidth()) {
                    Row(Modifier.height(IntrinsicSize.Max)) {
                        Reading(t("{0}/s", human(app.speed)), t("{0} of {1}", human(p.bytes), human(p.size)), Modifier.weight(1f))
                        VerticalDivider()
                        Reading(
                            if (app.speed > 0) t("{0} left", DateUtils.formatElapsedTime((p.size - p.bytes) / app.speed + 1)) else "–",
                            when (p.route) { "direct" -> t("Direct connection"); "relay" -> t("Through a relay"); else -> "" }, Modifier.weight(1f),
                        )
                    }
                }
                if (p.resumedFrom > 0) Text(t("Resumed from {0}", human(p.resumedFrom)), color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (p.recipients.isNotEmpty()) Group {
                p.recipients.forEach { recipient ->
                    Item(recipient.name, Device("", recipient.name).icon) {
                        Text(when (recipient.state) {
                            "connecting" -> t("Connecting")
                            "transferring" -> t("Sending")
                            "reconnecting" -> t("Resuming")
                            "done" -> t("Sent")
                            "failed" -> t("Not sent")
                            else -> t("Waiting")
                        })
                    }
                }
            }
        }
    }
    Pill(t("Stop"), Tone.Quiet, Modifier.fillMaxWidth(), large = true, tap = app::stop)
}

/** A large number with what it means below. */
@Composable
private fun Reading(value: String, detail: String, modifier: Modifier) = Column(modifier.padding(16.dp), Arrangement.spacedBy(2.dp)) {
    Text(value, style = MaterialTheme.typography.headlineSmall)
    if (detail.isNotEmpty()) Text(detail, color = MaterialTheme.colorScheme.onSurfaceVariant)
}

/** What a browser is sending right now. */
@Composable
private fun Arriving(incoming: Incoming) = Panel {
    Column(Modifier.fillMaxWidth().padding(16.dp), Arrangement.spacedBy(8.dp)) {
        Text(incoming.title, style = MaterialTheme.typography.titleMedium)
        LinearProgressIndicator(
            { if (incoming.size > 0) incoming.bytes.toFloat() / incoming.size else 1f }, Modifier.fillMaxWidth(),
            color = tones.brand, trackColor = tones.quiet,
        )
        Text(t("{0} of {1}", human(incoming.bytes), human(incoming.size)))
    }
}

/** What browsers sent so far. */
@Composable
private fun Arrivals(all: List<Arrived>) = Section(t("Received")) { Group {
    val clipboard = LocalContext.current.getSystemService(ClipboardManager::class.java)
    all.forEach { one ->
        val icon = if (one.text == null) R.drawable.ic_check else R.drawable.ic_text
        Item(one.text ?: one.title, icon, one.peer) {
            one.text?.let { text ->
                TextButton({ clipboard.setPrimaryClip(ClipData.newPlainText("Hopdrop", text)) }) { Text(t("Copy")) }
            }
        }
    }
} }

@Composable
private fun QrCode(code: String) {
    val image = remember(code) {
        val matrix = QRCodeWriter().encode(code, BarcodeFormat.QR_CODE, 0, 0)
        val pixels = IntArray(matrix.width * matrix.height) {
            if (matrix[it % matrix.width, it / matrix.width]) android.graphics.Color.BLACK else android.graphics.Color.WHITE
        }
        Bitmap.createBitmap(pixels, matrix.width, matrix.height, Bitmap.Config.ARGB_8888).asImageBitmap()
    }
    Image(
        image, t("QR code"),
        Modifier.widthIn(max = 280.dp).fillMaxWidth().aspectRatio(1f)
            .clip(MaterialTheme.shapes.medium).background(Color.White).padding(10.dp),
        filterQuality = FilterQuality.None,
    )
}
