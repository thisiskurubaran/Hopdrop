package app.hopdrop

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBarDefaults
import androidx.compose.material3.NavigationRail
import androidx.compose.material3.NavigationRailItem
import androidx.compose.material3.NavigationRailItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.key.key
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp

/** What the screens show, and what they can ask for. */
interface Actions {
    val status: Status?
    val notice: String
    val outbox: Outbox?
    val speed: Long
    val result: Progress?
    val history: List<Received>
    /** The folder the user chose to save in, or null for Downloads. */
    val folderName: String?
    val gallery: Boolean
    /** Asked for by a device that we send to. */
    val pinQuestion: PinQuestion?
    val networks: List<NetworkCard>
    val help: List<HelpPage>
    val version: String
    var look: Look
    var closesResults: Boolean
    /** Such as "de", or empty to follow the system. */
    var language: String
    /** Those from the last time. */
    val linkChoices: LinkChoices

    /** Opens the system's picker, or reads the clipboard. */
    fun pick(kind: Kind, device: Device? = null)
    fun choose(items: List<Item>, device: Device? = null)
    fun remove(item: Item)
    fun cancelSending()
    /** To a device ID, or "code". */
    fun send(target: String)
    fun shareLink(choices: LinkChoices)
    /** Let browsers send to us. */
    fun openInbox(choices: LinkChoices)
    /** Without a PIN, give up. */
    fun answer(question: PinQuestion, pin: String?)
    /** Change a setting on the Rust side. Null goes back to the default. */
    fun set(key: String, value: Any?)
    fun restart()
    fun findNetworks()
    /** Where received files go. */
    fun openFolder()
    fun send(devices: Set<String>)
    fun rescan()
    fun find(address: String)
    fun answer(visitor: Visitor, accept: Boolean)
    fun setFavorite(device: Device, on: Boolean, name: String = "")
    fun scan()
    fun fetchLast()
    /** With picks, only those files, by their place in the list and perhaps with a new name. */
    fun answer(invite: Invite, accept: Boolean, picks: Map<Int, String?>? = null)
    fun stop()
    fun closeResult()
    fun closeNotice()
    fun setLocalOnly(on: Boolean)
    fun setAutoAccept(on: Boolean)
    fun setKeepHistory(on: Boolean)
    fun saveToGallery(on: Boolean)
    fun pickSaveFolder()
    fun resetSaveFolder()
    fun open(address: String)
    /** One entry of the history, or all of it. Files stay. */
    fun forget(entry: Received?)
    fun forget(device: Device)
}

/** What the app opens with, each a tap away. */
private val areas = listOf("Send" to R.drawable.ic_send, "Receive" to R.drawable.ic_download, "Settings" to R.drawable.ic_settings)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HopdropApp(app: Actions, first: String = "Send") {
    var page by rememberSaveable { mutableStateOf(first) }
    val open = { to: String -> page = to }
    val status = app.status
    val busy = status?.progress?.busy == true
    val sending = status?.progress?.sending == true
    val choosing = app.outbox != null && !busy
    val area = areas.any { it.first == page }
    /** The chosen devices, while sending to several. */
    var several by remember(choosing) { mutableStateOf<Set<String>?>(null) }
    // Where the result will be.
    LaunchedEffect(busy, sending, choosing) {
        if (busy) page = if (sending) "Send" else "Receive" else if (choosing) page = "Send"
    }
    BackHandler(!busy && (choosing || page != "Send")) {
        if (choosing) app.cancelSending() else page = if (area) "Send" else "Settings"
    }
    SystemBarIcons()
    val tabs = status != null && !busy && !choosing
    val wide = LocalConfiguration.current.screenWidthDp >= 600
    Row {
        if (tabs && wide) AreaRail(page) { page = it }
        Scaffold(
            Modifier.weight(1f),
            topBar = {
                // As wide as the page, so the title lines up with the cards.
                Box(Modifier.fillMaxWidth(), Alignment.TopCenter) {
                    TopAppBar(
                        modifier = Modifier.widthIn(max = 1000.dp),
                        colors = TopAppBarDefaults.topAppBarColors(scrolledContainerColor = MaterialTheme.colorScheme.surface),
                        title = {
                            val large = tabs && area
                            Text(
                                when {
                                    status == null -> "Hopdrop"
                                    busy -> if (sending) t("Sending") else t("Receiving")
                                    choosing -> t("Send to")
                                    else -> app.help.find { it.id == page }?.title ?: t(page)
                                },
                                Modifier.padding(start = if (tabs && area || busy || status == null) edge - 16.dp else 0.dp).semantics { heading() },
                                style = if (large) MaterialTheme.typography.displaySmall else MaterialTheme.typography.headlineSmall,
                            )
                        },
                        navigationIcon = {
                            if (choosing) IconAction(R.drawable.ic_close, t("Cancel"), app::cancelSending)
                            else if (tabs && !area) IconAction(R.drawable.ic_back, t("Back")) { page = "Settings" }
                        },
                        actions = {
                            if (choosing) TextButton({ several = if (several == null) setOf() else null }) {
                                Text(if (several == null) t("Select") else t("Done"))
                            }
                            if (tabs && page != "Settings" && area) IconAction(R.drawable.ic_scan, t("Scan a code to receive"), app::scan)
                        },
                    )
                }
            },
            bottomBar = { if (tabs && !wide) AreaBar(page) { page = it } },
        ) { padding ->
            Box(Modifier.padding(padding).fillMaxSize(), Alignment.TopCenter) {
                when {
                    status == null -> Starting(app.notice)
                    busy -> TransferScreen(app, status)
                    choosing -> TargetScreen(app, status, several) { several = it }
                    else -> Pages(page) { page -> when (page) {
                        "Send" -> SendScreen(app, status, open)
                        "Receive" -> ReceiveScreen(app, status)
                        "Settings" -> SettingsScreen(app, status, open)
                        "About" -> AboutScreen(app)
                        "This device" -> DeviceScreen(app, status)
                        "Receiving" -> ReceivingScreen(app, status)
                        "Appearance" -> AppearanceScreen(app)
                        "Paired devices" -> PairedScreen(app, status)
                        "Advanced" -> AdvancedScreen(app, status)
                        else -> HelpScreen(app.help.find { it.id == page })
                    } }
                }
            }
        }
    }
    status?.invite?.let { InviteSheet(app, it) }
    app.pinQuestion?.let { question ->
        // A new question gets a new, empty dialog.
        key(question.id) {
            InputDialog(
                if (question.wrong) t("Wrong PIN") else t("PIN needed"), t("PIN"), t("Send"), { app.answer(question, null) },
                hint = t("{0} asks for the PIN shown in its Hopdrop settings.", question.peer),
            ) { app.answer(question, it) }
        }
    }
}

/** Pages inside the settings come from the side, and the three areas fade. */
@Composable
private fun Pages(page: String, content: @Composable (String) -> Unit) {
    if (!tones.animated) return content(page)
    AnimatedContent(page, Modifier.fillMaxSize(), {
        val inner = { name: String -> areas.none { it.first == name } }
        val way = if (inner(targetState) && !inner(initialState)) 1 else if (inner(initialState) && !inner(targetState)) -1 else 0
        (fadeIn(tween(220)) + slideInHorizontally(tween(220)) { way * it / 10 }) togetherWith
            (fadeOut(tween(120)) + slideOutHorizontally(tween(120)) { -way * it / 10 })
    }, Alignment.TopCenter, contentKey = { it }) { content(it) }
}

@Composable
private fun AreaBar(page: String, open: (String) -> Unit) = Column(Modifier.background(MaterialTheme.colorScheme.background)) {
    // Pages inside the settings still belong there.
    val current = page.takeIf { areas.any { it.first == page } } ?: "Settings"
    HorizontalDivider()
    Row(Modifier.windowInsetsPadding(NavigationBarDefaults.windowInsets).selectableGroup()) {
        areas.forEach { (name, icon) ->
            val here = name == current
            val color = if (here) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant
            Column(
                Modifier.weight(1f).selectable(here, role = Role.Tab) { open(name) }.padding(top = 10.dp, bottom = 12.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                // The logo's drop lies above the open one.
                Box(Modifier.size(6.dp).background(if (here) tones.amber else Color.Transparent, CircleShape))
                Icon(painterResource(icon), null, Modifier.padding(top = 6.dp, bottom = 4.dp).size(24.dp), color)
                Text(t(name), color = color, textAlign = TextAlign.Center, style = MaterialTheme.typography.labelMedium)
            }
        }
    }
}

@Composable
private fun AreaRail(page: String, open: (String) -> Unit) = NavigationRail(containerColor = MaterialTheme.colorScheme.background) {
    val current = page.takeIf { areas.any { it.first == page } } ?: "Settings"
    Column(Modifier.fillMaxHeight(), Arrangement.spacedBy(12.dp, Alignment.CenterVertically)) {
        areas.forEach { (name, icon) ->
            NavigationRailItem(
                name == current, { open(name) }, { Icon(painterResource(icon), null) }, label = { Text(t(name)) },
                colors = NavigationRailItemDefaults.colors(indicatorColor = Color.Transparent, selectedIconColor = tones.onWarm),
            )
        }
    }
}

@Composable
private fun Starting(notice: String) = Column(
    Modifier.fillMaxSize().padding(24.dp), Arrangement.Center, Alignment.CenterHorizontally,
) {
    if (notice.isEmpty()) DotArch(null, Modifier.size(96.dp, 50.dp), 3.dp) else Text(notice, textAlign = TextAlign.Center)
}
