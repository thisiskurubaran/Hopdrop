package app.hopdrop

import android.content.ContentResolver
import android.content.ContentValues
import android.content.Context
import android.media.MediaScannerConnection
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.webkit.MimeTypeMap
import androidx.annotation.RequiresApi
import androidx.documentfile.provider.DocumentFile
import java.io.File

/** Where received files go. The user may change both. */
class Destination(context: Context) {
    private val settings = context.getSharedPreferences("receiving", Context.MODE_PRIVATE)

    /** A folder the user picked, or null for Downloads. */
    var folder: Uri?
        get() = settings.getString("folder", null)?.let(Uri::parse)
        set(value) = settings.edit().putString("folder", value?.toString()).apply()

    /** Whether pictures and videos go to the gallery instead. */
    var gallery: Boolean
        get() = settings.getBoolean("gallery", true)
        set(value) = settings.edit().putBoolean("gallery", value).apply()
}

/** Moves received files and folders out of the app's private storage. */
class Downloads(private val context: Context, destination: Destination) {
    private val resolver: ContentResolver = context.contentResolver
    private val gallery = destination.gallery
    private val chosen = destination.folder?.let {
        checkNotNull(DocumentFile.fromTreeUri(context, it)?.takeIf(DocumentFile::canWrite)) {
            t("the folder you chose is not available")
        }
    }

    /** Returns an address to open the file by, or nothing for a folder. */
    fun move(source: File): String {
        val type = type(source)
        val uri = when {
            source.isDirectory -> { moveFolder(source, chosen, "${source.name}/"); null }
            gallery && type.startsWith("image/") -> toGallery(source, type, Environment.DIRECTORY_PICTURES)
            gallery && type.startsWith("video/") -> toGallery(source, type, Environment.DIRECTORY_MOVIES)
            else -> moveFile(source, chosen, "")
        }
        return uri?.toString().orEmpty()
    }

    private fun moveFolder(source: File, parent: DocumentFile?, path: String) {
        val target = parent?.let { checkNotNull(it.createDirectory(source.name)) { t("cannot create {0}", source.name) } }
        for (child in source.listFiles().orEmpty()) {
            if (child.isDirectory) moveFolder(child, target, "$path${child.name}/")
            else moveFile(child, target, path)
        }
        source.delete()
    }

    private fun moveFile(source: File, parent: DocumentFile?, path: String): Uri? {
        if (parent == null) return toPublic(source, type(source), Environment.DIRECTORY_DOWNLOADS, path)
        // The name already has its ending, and a known type could add another.
        val target = checkNotNull(parent.createFile("application/octet-stream", source.name)) {
            t("cannot save {0}", source.name)
        }
        try { copy(source, target.uri) } catch (error: Exception) { target.delete(); throw error }
        remove(source)
        return target.uri
    }

    private fun toGallery(source: File, type: String, folder: String) = toPublic(source, type, folder, "Hopdrop/")

    private fun toPublic(source: File, type: String, root: String, path: String): Uri? {
        val uri = if (Build.VERSION.SDK_INT >= 29) toMediaStore(source, type, root, path) else {
            toOldStorage(source, root, path)
            null
        }
        remove(source)
        return uri
    }

    @RequiresApi(29)
    private fun toMediaStore(source: File, type: String, root: String, path: String): Uri {
        val table = when (root) {
            Environment.DIRECTORY_PICTURES -> MediaStore.Images.Media.EXTERNAL_CONTENT_URI
            Environment.DIRECTORY_MOVIES -> MediaStore.Video.Media.EXTERNAL_CONTENT_URI
            else -> MediaStore.Downloads.EXTERNAL_CONTENT_URI
        }
        val values = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, source.name)
            put(MediaStore.MediaColumns.MIME_TYPE, type)
            put(MediaStore.MediaColumns.RELATIVE_PATH, "$root/$path")
            put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        val target = checkNotNull(resolver.insert(table, values)) { t("{0} is not available", root) }
        try {
            copy(source, target)
            values.clear()
            values.put(MediaStore.MediaColumns.IS_PENDING, 0)
            resolver.update(target, values, null, null)
        } catch (error: Exception) {
            resolver.delete(target, null, null)
            throw error
        }
        return target
    }

    @Suppress("DEPRECATION")
    private fun toOldStorage(source: File, root: String, path: String) {
        val parent = File(Environment.getExternalStoragePublicDirectory(root), path)
        check(parent.isDirectory || parent.mkdirs()) { t("allow storage access for Hopdrop in Settings") }
        val target = generateSequence(0) { it + 1 }
            .map { n ->
                val dot = if (source.extension.isEmpty()) "" else "."
                val name = if (n == 0) source.name
                    else "${source.nameWithoutExtension} ($n)$dot${source.extension}"
                File(parent, name)
            }
            .first { it.createNewFile() }
        try { source.copyTo(target, overwrite = true) } catch (error: Exception) {
            target.delete()
            throw error
        }
        // Otherwise the gallery would only notice it after a restart.
        MediaScannerConnection.scanFile(context, arrayOf(target.path), null, null)
    }

    private fun copy(source: File, target: Uri) {
        checkNotNull(resolver.openOutputStream(target)) { t("cannot write {0}", source.name) }.use { out ->
            source.inputStream().use { it.copyTo(out, 1 shl 20) }
        }
    }

    private fun remove(source: File) =
        check(source.delete()) { t("cannot remove the temporary copy of {0}", source.name) }

    private fun type(source: File) =
        MimeTypeMap.getSingleton().getMimeTypeFromExtension(source.extension.lowercase()) ?: "application/octet-stream"
}
