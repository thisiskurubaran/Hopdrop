package app.hopdrop

import android.Manifest
import android.app.DownloadManager
import android.app.LocaleManager
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.Configuration
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.os.LocaleList
import android.provider.DocumentsContract
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.documentfile.provider.DocumentFile
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions
import java.util.Locale
import org.json.JSONArray
import org.json.JSONObject

/** Connects the screens in Screens.kt to the system and to [Engine]. */
class MainActivity : ComponentActivity(), Actions {
    private lateinit var multicast: WifiManager.MulticastLock

    // What the screens show
    override var status by mutableStateOf<Status?>(null)
    override var notice by mutableStateOf("")
    override var outbox by mutableStateOf<Outbox?>(null)
    override var speed by mutableLongStateOf(0)
    private var closedResult by mutableStateOf<Progress?>(null)
    override val result get() = status?.progress?.takeIf { it.finished && it != closedResult }

    override var history by mutableStateOf(listOf<Received>())
    override var folderName by mutableStateOf<String?>(null)
    override var gallery by mutableStateOf(true)
    private var shownHistory = 0L
    override var networks by mutableStateOf(listOf<NetworkCard>())
    override var help by mutableStateOf(listOf<HelpPage>())
    override val version by lazy { packageManager.getPackageInfo(packageName, 0).versionName.orEmpty() }

    private val settings by lazy { getSharedPreferences("look", MODE_PRIVATE) }
    private var ownLook by mutableStateOf(Look())
    override var look
        get() = ownLook
        set(value) {
            ownLook = value
            settings.edit().putString("theme", value.theme).putString("color", value.color)
                .putBoolean("animations", value.animations).apply()
        }
    override var language
        get() = when {
            Build.VERSION.SDK_INT >= 33 -> if (getSystemService(LocaleManager::class.java).applicationLocales.isEmpty) "" else Words.code
            else -> settings.getString("language", "").orEmpty()
        }
        set(value) {
            // Both draw the screens again in the new language.
            if (Build.VERSION.SDK_INT >= 33) getSystemService(LocaleManager::class.java).applicationLocales = LocaleList.forLanguageTags(value)
            else { settings.edit().putString("language", value).apply(); recreate() }
        }

    /** Before Android 13 the system knows no language for one app. */
    override fun attachBaseContext(base: Context) {
        val own = if (Build.VERSION.SDK_INT >= 33) "" else base.getSharedPreferences("look", MODE_PRIVATE).getString("language", "")
        if (own.isNullOrEmpty()) return super.attachBaseContext(base)
        val locale = Locale.forLanguageTag(own)
        Locale.setDefault(locale)
        super.attachBaseContext(base.createConfigurationContext(Configuration(base.resources.configuration).apply { setLocale(locale) }))
    }

    private var ownCloses by mutableStateOf(false)
    override var closesResults
        get() = ownCloses
        set(value) { ownCloses = value; settings.edit().putBoolean("closes", value).apply() }
    private var resultSince = 0L

    override var linkChoices
        get() = settings.run {
            LinkChoices(
                if (getBoolean("link_pin", true)) getString("link_own_pin", "") else null,
                getBoolean("link_ask", false), getBoolean("link_secure", false),
            )
        }
        private set(value) {
            val edit = settings.edit().putBoolean("link_pin", value.pin != null)
                .putBoolean("link_ask", value.ask).putBoolean("link_secure", value.secure)
            value.pin?.let { edit.putString("link_own_pin", it) }
            edit.apply()
        }

    private var answeredPin by mutableStateOf<Long?>(null)
    /** Not again while the answer is on its way. */
    override val pinQuestion get() = status?.pinQuestion?.takeIf { it.id != answeredPin }

    /** Set when sending began by picking a device. */
    private var target: Device? = null
    private var lastBytes = 0L
    private var lastTime = 0L

    private val scanner = registerForActivityResult(ScanContract()) { result ->
        result.contents?.let { code -> start { Native.run("receive", "code" to code) } }
    }
    private val filePicker = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) {
        choose { it.map { uri -> file(this, uri) } }
    }
    private val photoPicker = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) {
        choose { it.map { uri -> file(this, uri) } }
    }
    private val folderPicker = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) {
        if (it != null) choose { listOf(folder(this, it)) }
    }
    private val savePicker = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) runCatching {
            // Without this, access ends when the phone restarts.
            contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
            )
            Engine.destination.folder = uri
            Engine.retrySaving()
            showDestination()
        }.onFailure { notify(t("That folder cannot be used.")) }
    }
    private val permission = registerForActivityResult(ActivityResultContracts.RequestPermission()) {}

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        Words.load(resources.configuration.locales)
        multicast = applicationContext.getSystemService(WifiManager::class.java)
            .createMulticastLock("hopdrop:nearby").apply { setReferenceCounted(false) }
        if (Build.VERSION.SDK_INT < 29) ask(Manifest.permission.WRITE_EXTERNAL_STORAGE)
        Engine.start(this)
        showDestination()
        ownLook = settings.run {
            Look(getString("theme", null) ?: "dark", getString("color", null) ?: "blue", getBoolean("animations", true))
        }
        ownCloses = settings.getBoolean("closes", false)
        Engine.run {
            val pages = Native.list("help").toHelp()
            runOnUiThread { help = pages }
        }
        // A recreated screen gets its old intent again; do not offer it twice.
        if (savedInstanceState == null) takeShared(intent)
        setContent { HopdropTheme(look) { HopdropApp(this) } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        takeShared(intent)
    }

    override fun onStart() {
        super.onStart()
        // Phones ignore multicast without this, and would find nobody.
        multicast.acquire()
        Engine.screen = ::refresh
        refresh()
    }

    override fun onStop() {
        Engine.screen = null
        multicast.release()
        super.onStop()
    }

    private fun refresh() {
        val latest = Engine.status?.toStatus()
        val now = System.nanoTime()
        latest?.progress?.let {
            speed = if (it.bytes > lastBytes) ((it.bytes - lastBytes) * 1e9 / (now - lastTime)).toLong() else 0
            lastBytes = it.bytes
            lastTime = now
        }
        status = latest
        if (latest != null && latest.history != shownHistory) {
            shownHistory = latest.history
            Engine.run {
                val received = Native.list("history").toHistory()
                runOnUiThread { history = received }
            }
        }
        // Text stays, because closing it would be the last chance to read it.
        if (!ownCloses || result?.state != "done" || result?.text != null) resultSince = 0
        else if (resultSince == 0L) resultSince = now
        else if (now - resultSince > 4_000_000_000) { closeResult(); resultSince = 0 }
        notice = Engine.notice
        if (Engine.busy) runCatching { TransferService.ensureRunning(this) }
    }

    @Suppress("DEPRECATION")
    private fun takeShared(intent: Intent) {
        val files = when (intent.action) {
            Intent.ACTION_SEND -> listOfNotNull(intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM))
            Intent.ACTION_SEND_MULTIPLE ->
                intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM).orEmpty()
            else -> return
        }
        val text = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString().orEmpty()
        target = null
        if (files.isNotEmpty()) choose { files.map { file(this, it) } }
        else if (text.isNotEmpty()) choose { listOf(text(text)) }
    }

    // What the screens can do

    override fun pick(kind: Kind, device: Device?) {
        target = device
        when (kind) {
            Kind.Files -> filePicker.launch(arrayOf("*/*"))
            Kind.Photos -> photoPicker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageAndVideo))
            Kind.Folder -> folderPicker.launch(null)
            Kind.Paste -> paste()
            // These two are screens of our own, and end in choose().
            Kind.Text, Kind.Apps -> {}
        }
    }

    private fun paste() {
        val clip = getSystemService(ClipboardManager::class.java).primaryClip
        val parts = List(clip?.itemCount ?: 0) { clip!!.getItemAt(it) }
        val files = parts.mapNotNull { it.uri }.filter { it.scheme == "content" }
        val words = parts.mapNotNull { it.text?.toString() }.filter { it.isNotEmpty() }.joinToString("\n")
        if (files.isEmpty() && words.isEmpty()) notify(t("There is nothing on the clipboard that can be sent."))
        else choose { files.map { file(this, it) }.ifEmpty { listOf(text(words)) } }
    }

    private fun notify(message: String) { Engine.notice = message; notice = message }

    override fun choose(items: List<Item>, device: Device?) {
        target = device
        choose { items }
    }

    /** Add to what is already chosen. With a target it goes straight there. */
    private fun choose(find: () -> List<Item>) = Engine.run {
        val found = find()
        runOnUiThread {
            if (found.isNotEmpty()) {
                outbox = Outbox((outbox?.items.orEmpty() + found).distinct())
                target?.let { send(it.id) }
            }
            target = null
        }
    }

    override fun remove(item: Item) { outbox = outbox?.let { Outbox(it.items - item) }?.takeIf { it.items.isNotEmpty() } }
    override fun cancelSending() { outbox = null }

    override fun send(target: String) = send("target" to target)

    override fun shareLink(choices: LinkChoices) {
        linkChoices = choices
        send("target" to "link", *choices.command())
    }

    override fun openInbox(choices: LinkChoices) {
        linkChoices = choices
        start { Native.run("inbox", *choices.command()) }
    }

    private fun LinkChoices.command() =
        arrayOf<Pair<String, Any>>("pin" to (pin ?: JSONObject.NULL), "ask" to ask, "https" to secure)

    override fun answer(question: PinQuestion, pin: String?) {
        // Closing the dialog also gives up, which must not undo an answer.
        if (answeredPin == question.id) return
        answeredPin = question.id
        Engine.run { Native.run("pin", "pin" to (pin ?: JSONObject.NULL)) }
    }

    override fun set(key: String, value: Any?) =
        Engine.run { Native.run("set", "key" to key, "value" to (value ?: JSONObject.NULL)) }

    override fun restart() = Engine.run { Native.run("restart") }

    override fun findNetworks() = Engine.run {
        val found = Native.list("networks").toNetworks()
        runOnUiThread { networks = found }
    }
    override fun send(devices: Set<String>) = send("targets" to JSONArray(devices))

    private fun send(vararg target: Pair<String, Any>) {
        val selection = outbox ?: return
        outbox = null
        start { selection.send(applicationContext, *target) }
    }

    override fun scan() = scanner.launch(
        ScanOptions()
            .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
            .setPrompt(t("Point at the Hopdrop code"))
            .setBeepEnabled(false)
            .setOrientationLocked(false),
    )

    override fun fetchLast() = start { Native.run("receive", "code" to "") }

    override fun answer(invite: Invite, accept: Boolean, picks: Map<Int, String?>?) {
        val chosen = picks?.map { (index, name) -> JSONObject().put("index", index).put("name", name) }
        val reply = {
            Native.run("answer", "id" to invite.id, "accept" to accept, "picks" to (chosen?.let(::JSONArray) ?: JSONObject.NULL))
            Unit
        }
        if (accept) start(reply) else Engine.run(reply)
    }

    override fun stop() = Engine.run { Native.run("cancel") }
    override fun closeResult() { closedResult = status?.progress }
    override fun closeNotice() { Engine.notice = ""; notice = "" }
    override fun setLocalOnly(on: Boolean) = Engine.run { Native.run("local_only", "on" to on) }
    override fun setAutoAccept(on: Boolean) = Engine.run { Native.run("auto_accept", "on" to on) }
    override fun setKeepHistory(on: Boolean) = Engine.run { Native.run("keep_history", "on" to on) }
    override fun forget(entry: Received?) =
        Engine.run { Native.run("forget_history", "id" to (entry?.id ?: JSONObject.NULL)) }

    override fun pickSaveFolder() = savePicker.launch(null)
    override fun resetSaveFolder() { Engine.destination.folder = null; Engine.retrySaving(); showDestination() }
    override fun saveToGallery(on: Boolean) { Engine.destination.gallery = on; showDestination() }

    private fun showDestination() {
        gallery = Engine.destination.gallery
        folderName = Engine.destination.folder?.let { DocumentFile.fromTreeUri(this, it)?.name ?: t("Chosen folder") }
    }

    override fun open(address: String) {
        val view = Intent(Intent.ACTION_VIEW, Uri.parse(address)).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        runCatching { startActivity(view) }
            .onFailure { notify(t("The file is gone, or no app can open it.")) }
    }

    override fun openFolder() {
        val chosen = Engine.destination.folder
        val view = if (chosen == null) Intent(DownloadManager.ACTION_VIEW_DOWNLOADS) else {
            val place = DocumentsContract.buildDocumentUriUsingTree(chosen, DocumentsContract.getTreeDocumentId(chosen))
            Intent(Intent.ACTION_VIEW).setDataAndType(place, DocumentsContract.Document.MIME_TYPE_DIR)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        runCatching { startActivity(view) }.onFailure { notify(t("No app on this phone can show that folder.")) }
    }

    override fun rescan() = Engine.run { Native.run("rescan") }
    override fun find(address: String) = Engine.run { Native.run("find", "address" to address) }
    override fun answer(visitor: Visitor, accept: Boolean) =
        Engine.run { Native.run("answer_visitor", "id" to visitor.id, "accept" to accept) }
    override fun setFavorite(device: Device, on: Boolean, name: String) = Engine.run {
        val own = if (name.isEmpty()) arrayOf() else arrayOf<Pair<String, Any>>("name" to name)
        Native.run("favorite", "id" to device.id, "on" to on, *own)
    }
    override fun forget(device: Device) = Engine.run { Native.run("forget", "id" to device.id) }

    /** Begin a transfer that should survive leaving the app. */
    private fun start(action: () -> Unit) {
        closeNotice()
        closeResult()
        if (Build.VERSION.SDK_INT >= 33) ask(Manifest.permission.POST_NOTIFICATIONS)
        Engine.run(action)
    }

    private fun ask(name: String) {
        if (checkSelfPermission(name) != PackageManager.PERMISSION_GRANTED) permission.launch(name)
    }
}
