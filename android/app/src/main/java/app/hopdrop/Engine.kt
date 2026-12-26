package app.hopdrop

import android.content.Context
import android.net.ConnectivityManager
import android.net.LinkProperties
import android.net.Network
import android.os.Build
import android.os.Environment
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import java.io.File
import java.util.concurrent.Executors
import org.json.JSONObject

/**
 * The part of the app that outlives any screen. It starts the Rust side, polls
 * it, and moves finished files to where the user wants them.
 */
object Engine {
    private val main = Handler(Looper.getMainLooper())
    private val worker = Executors.newSingleThreadExecutor()
    private lateinit var context: Context
    private lateinit var inbox: File
    lateinit var destination: Destination
        private set
    private var running = false

    /** Latest status, or null until started. Read on the main thread. */
    var status: JSONObject? = null
        private set
    /** Something to tell the user that is not part of a transfer. */
    var notice = ""
    var screen: (() -> Unit)? = null
    private var saving = false
    private var saveFailed = false

    val state: String get() = status?.getJSONObject("progress")?.getString("state") ?: "idle"
    val busy: Boolean
        get() = state in setOf("preparing", "waiting", "connecting", "transferring", "reconnecting")

    fun start(app: Context) {
        if (running) return
        running = true
        context = app.applicationContext
        destination = Destination(context)
        run {
            inbox = checkNotNull(context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS)) {
                t("Storage is not available")
            }
            val chosen = if (Build.VERSION.SDK_INT >= 25)
                Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) else null
            Native.prepare(context)
            Native.run("start", "data" to context.filesDir.path, "folder" to inbox.path,
                "device" to (chosen ?: Build.MODEL),
                "kind" to (if (context.resources.configuration.smallestScreenWidthDp >= 600) "tablet" else "phone"),
                "model" to Build.MODEL)
            main.post { watchNetwork(); main.post(poll) }
        }
    }

    /** Native calls may block, so they all run here, one at a time. */
    fun run(action: () -> Unit) {
        worker.execute {
            try { action() } catch (error: Exception) {
                main.post { notice = error.message ?: error.toString(); screen?.invoke() }
            }
        }
    }

    private val poll = object : Runnable {
        override fun run() {
            runCatching { status = Native.run("status") }
            // After a failure, wait for the next transfer before trying again.
            if (busy && !linked) saveFailed = false
            // Looks at the folder, not the state, so it also catches very short
            // transfers and files left behind if the app was closed while saving.
            else if (!saving && !saveFailed && finished().isNotEmpty()) save()
            screen?.invoke()
            main.postDelayed(this, 500)
        }
    }

    /** The user chose another place to save, so what could not be saved may fit there. */
    fun retrySaving() { saveFailed = false }

    /** Whether browsers may send to us, which stays open while files keep arriving. */
    private val linked get() = status?.optJSONObject("link")?.isNull("arrived") == false

    /** Hidden entries are unfinished downloads. */
    private fun finished(): List<File> {
        val files = inbox.listFiles().orEmpty().filter { !it.name.startsWith(".") }
        if (!linked) return files
        // More may be moving in right now, so take only what is reported as complete.
        val saved = status?.optJSONObject("progress")?.optJSONArray("saved") ?: return listOf()
        val complete = List(saved.length()) { saved.getString(it) }.toSet()
        return files.filter { it.path in complete }
    }

    private fun save() {
        saving = true
        notice = t("Saving…")
        run {
            val files = finished()
            val error = runCatching {
                val downloads = Downloads(context, destination)
                files.forEach {
                    val from = it.path
                    Native.run("moved", "from" to from, "to" to downloads.move(it))
                }
            }.exceptionOrNull()
            main.post {
                saving = false
                saveFailed = error != null
                notice = if (error == null) t("Saved: {0}", files.joinToString { it.name })
                    else t("Received, but could not save: {0}", error.message ?: error) + "\n" +
                        t("Choose another folder in Settings, or it will try again after the next transfer.")
            }
        }
    }

    private fun watchNetwork() {
        val changed = { runCatching { Native.run("network_changed") }; Unit }
        context.getSystemService(ConnectivityManager::class.java)
            .registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
                override fun onAvailable(network: Network) = changed()
                override fun onLost(network: Network) = changed()
                override fun onLinkPropertiesChanged(network: Network, properties: LinkProperties) = changed()
            })
    }
}
