package app.hopdrop

import android.content.Context
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.graphics.drawable.Drawable
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.OpenableColumns
import android.system.Os
import android.system.OsConstants
import androidx.annotation.DrawableRes
import androidx.documentfile.provider.DocumentFile
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

/** One thing the user has chosen to send. */
data class Item(
    val kind: Kind, val name: String, val size: Long? = null,
    val uri: Uri? = null, val apks: List<File> = listOf(), val text: String = "",
)

enum class Kind(private val english: String, @param:DrawableRes val icon: Int) {
    Files("Files", R.drawable.ic_file),
    Photos("Photos", R.drawable.ic_photo),
    Folder("Folder", R.drawable.ic_folder),
    Text("Text", R.drawable.ic_text),
    Paste("Paste", R.drawable.ic_paste),
    Apps("Apps", R.drawable.ic_apps);

    val label get() = t(english)
}

/** Everything the user has chosen to send. */
data class Outbox(val items: List<Item>) {
    val size get() = items.sumOf { it.size ?: 0 }

    /** Open everything and hand it to Rust. Runs off the main thread. */
    fun send(context: Context, vararg target: Pair<String, Any>) {
        val open = mutableListOf<Pair<String, ParcelFileDescriptor>>()
        try {
            for (item in items) when {
                item.apks.size == 1 -> open += "${item.name}.apk" to read(item.apks[0])
                // Large apps come in parts, which belong together.
                item.apks.isNotEmpty() -> item.apks.forEach { open += "${item.name}/${it.name}" to read(it) }
                item.kind == Kind.Folder -> {
                    val root = checkNotNull(DocumentFile.fromTreeUri(context, item.uri!!))
                    val before = open.size
                    walk(context, root, item.name, open)
                    check(open.size > before) { t("The folder {0} is empty.", item.name) }
                }
                item.uri != null -> open += item.name to open(context, item.uri)
            }
        } catch (error: Exception) {
            open.forEach { it.second.close() }
            throw error
        }
        // From here on Rust owns the descriptors and closes them.
        val picks = open.map { (path, file) -> JSONObject().put("path", path).put("fd", file.detachFd()) }
        val text = items.filter { it.text.isNotEmpty() }.joinToString("\n") { it.text }
        Native.run("send", "files" to JSONArray(picks), "text" to text, *target)
    }

    private fun read(file: File) = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)

    private fun walk(
        context: Context, folder: DocumentFile, path: String,
        open: MutableList<Pair<String, ParcelFileDescriptor>>,
    ) {
        for (child in folder.listFiles()) {
            val name = "$path/${child.name ?: "file"}"
            if (child.isDirectory) walk(context, child, name, open)
            else {
                // Every file stays open, and Android limits how many may be.
                check(open.size < 800) { t("That folder has more than 800 files. Send it as a zip file.") }
                open += name to open(context, child.uri)
            }
        }
    }

    private fun open(context: Context, uri: Uri): ParcelFileDescriptor {
        // Another app must not be able to make us send our own private files.
        require(uri.scheme == "content" && uri.authority?.startsWith(context.packageName) != true) {
            t("That item cannot be sent.")
        }
        val file = checkNotNull(context.contentResolver.openFileDescriptor(uri, "r")) { t("Cannot open that file.") }
        if (OsConstants.S_ISREG(Os.fstat(file.fileDescriptor).st_mode)) return file
        // Cloud storage may stream instead. Resuming needs a real file, so copy it.
        val copy = File.createTempFile("send", null, context.cacheDir)
        try {
            ParcelFileDescriptor.AutoCloseInputStream(file).use { input ->
                copy.outputStream().use { input.copyTo(it, 1 shl 20) }
            }
            return ParcelFileDescriptor.open(copy, ParcelFileDescriptor.MODE_READ_ONLY)
        } finally {
            // The open descriptor keeps the content until it is closed.
            copy.delete()
        }
    }
}

/** Describe a picked file. May be slow for cloud storage. */
fun file(context: Context, uri: Uri): Item {
    val columns = arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
    val found = runCatching {
        context.contentResolver.query(uri, columns, null, null, null)?.use {
            if (it.moveToFirst()) it.getString(0) to (if (it.isNull(1)) null else it.getLong(1)) else null
        }
    }.getOrNull()
    return Item(Kind.Files, found?.first ?: uri.lastPathSegment ?: "file", found?.second, uri)
}

fun folder(context: Context, uri: Uri) =
    Item(Kind.Folder, DocumentFile.fromTreeUri(context, uri)?.name ?: t("Folder"), uri = uri)

fun text(words: String) = Item(Kind.Text, words, text = words)

/** Installed apps that did not come with the phone. Slow. */
fun installedApps(context: Context): List<Pair<Item, Drawable>> {
    val packages = context.packageManager
    val launchable = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
    return packages.queryIntentActivities(launchable, 0)
        .map { it.activityInfo.applicationInfo }
        .distinctBy { it.packageName }
        .filter { it.flags and ApplicationInfo.FLAG_SYSTEM == 0 }
        .map { app ->
            val files = (listOf(app.sourceDir) + app.splitSourceDirs.orEmpty()).map(::File)
            // The name becomes a file name.
            val name = app.loadLabel(packages).toString().replace('/', '-')
            Item(Kind.Apps, name, files.sumOf { it.length() }, apks = files) to app.loadIcon(packages)
        }
        .sortedBy { it.first.name.lowercase() }
}
