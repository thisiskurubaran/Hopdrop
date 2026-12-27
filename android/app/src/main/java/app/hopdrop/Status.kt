package app.hopdrop

import org.json.JSONArray
import org.json.JSONObject

/** What the Rust side reports, in a form that Compose can compare. */
data class Status(
    val device: String, val localOnly: Boolean, val code: String, val progress: Progress,
    val invite: Invite?, val nearby: List<Device>, val paired: List<Device>,
    val favorites: List<Device>, val scanning: Boolean, val link: Link?,
    val autoAccept: Boolean, val keepHistory: Boolean,
    /** Changes whenever the history does. */
    val history: Long,
    val kind: String = "", val model: String = "",
    /** Ours on this network, or empty. */
    val address: String = "",
    val port: Int? = null,
    /** What the user chose, or null. */
    val ownPort: Int? = null,
    val network: String? = null,
    val searchTime: Int = 800,
    val acceptAll: Boolean = false,
    /** What new devices must know before they may send. */
    val pin: String? = null,
    /** Whether receiving is off. */
    val hidden: Boolean = false,
    val pinQuestion: PinQuestion? = null,
) {
    /** Nearby devices that are not favorites. */
    val others get() = nearby.without(favorites)
    /** Paired devices that are in neither of the other lists. */
    val elsewhere get() = if (localOnly) listOf() else paired.without(nearby + favorites)
}

private fun List<Device>.without(known: List<Device>) = filter { device -> known.none { it.id == device.id } }

/** An open web link. The visitors are waiting to be let in. */
data class Link(
    val pin: String?, val visitors: List<Visitor>, val secure: Boolean = false,
    /** What came in, or null if the link offers something instead. */
    val arrived: List<Arrived>? = null,
    val incoming: Incoming? = null,
)

data class Arrived(val title: String, val peer: String, val text: String?)

data class Incoming(val title: String, val bytes: Long, val size: Long)

/** Who may use a web link, and how. An empty PIN means that one is chosen. */
data class LinkChoices(val pin: String?, val ask: Boolean, val secure: Boolean)

/** A device that we send to wants its PIN. */
data class PinQuestion(val id: Long, val peer: String, val wrong: Boolean)

/** A network that this device is connected to. */
data class NetworkCard(val id: String, val name: String, val ip: String)

data class HelpPage(val id: String, val title: String, val sections: List<Pair<String, String>>)

data class Visitor(val id: Long, val name: String)

data class Recipient(val name: String, val state: String)

data class Device(
    val id: String, val name: String,
    /** Such as "phone", or empty if unknown. */
    val kind: String = "",
    val model: String = "",
) {
    fun describe(detail: String) = if (model.isEmpty() || name.contains(model, ignoreCase = true)) detail else "$model · $detail"
}

data class Invite(
    val id: Long, val peer: String, val paired: Boolean,
    val title: String, val files: Long, val size: Long, val isText: Boolean,
    /** Empty if there are too many to choose from. */
    val choices: List<Offered>,
)

data class Offered(val path: String, val size: Long) {
    val name get() = path.substringAfterLast('/')
}

/** Something that was received. */
data class Received(
    val id: Long, val time: Long, val peer: String, val title: String, val size: Long,
    /** Addresses to open the files by. */
    val saved: List<String>, val text: String?,
    val files: Long = 1,
) {
    /** The only file, if it can be opened. */
    val file get() = saved.singleOrNull { it.startsWith("content:") }
}

data class Progress(
    val state: String, val sending: Boolean, val peer: String, val title: String,
    val size: Long, val bytes: Long, val resumedFrom: Long, val route: String,
    val message: String, val text: String?, val recipients: List<Recipient>,
) {
    val finished get() = state == "done" || state == "failed"
    val busy get() = !finished && state != "idle"
}

fun JSONObject.toStatus() = Status(
    device = getString("device"),
    localOnly = getBoolean("local_only"),
    code = getString("code"),
    progress = getJSONObject("progress").run {
        Progress(
            getString("state"), getBoolean("sending"), getString("peer"), getString("title"),
            getLong("size"), getLong("bytes"), getLong("resumed_from"), getString("route"),
            getString("message"), text("text"),
            getJSONArray("recipients").map { Recipient(it.getString("name"), it.getString("state")) },
        )
    },
    invite = optJSONObject("invite")?.run {
        val about = getJSONObject("summary")
        Invite(
            getLong("id"), getString("peer"), getBoolean("paired"),
            about.getString("title"), about.getLong("files"), about.getLong("size"), about.getBoolean("is_text"),
            getJSONArray("files").map { Offered(it.getString("path"), it.getLong("size")) },
        )
    },
    nearby = getJSONArray("nearby").toDevices(),
    paired = getJSONArray("paired").toDevices(),
    favorites = getJSONArray("favorites").toDevices(),
    scanning = getBoolean("scanning"),
    autoAccept = getBoolean("auto_accept"),
    keepHistory = getBoolean("keep_history"),
    history = getLong("history"),
    kind = getString("kind"),
    model = getString("model"),
    address = getString("address"),
    port = number("port"),
    ownPort = number("own_port"),
    network = text("network"),
    searchTime = getInt("search_ms"),
    acceptAll = getBoolean("accept_all"),
    pin = text("pin"),
    hidden = getBoolean("hidden"),
    pinQuestion = optJSONObject("pin_question")?.run { PinQuestion(getLong("id"), getString("peer"), getBoolean("wrong")) },
    link = optJSONObject("link")?.run {
        Link(
            text("pin"),
            getJSONArray("visitors").map { Visitor(it.getLong("id"), it.getString("name")) },
            getBoolean("secure"),
            optJSONArray("arrived")?.map { Arrived(it.getString("title"), it.getString("peer"), it.text("text")) },
            optJSONObject("incoming")?.run { Incoming(getString("title"), getLong("bytes"), getLong("size")) },
        )
    },
)

fun JSONArray.toHistory() = map { entry ->
    val saved = entry.getJSONArray("saved")
    Received(
        entry.getLong("id"), entry.getLong("time"), entry.getString("peer"), entry.getString("title"),
        entry.getLong("size"), List(saved.length()) { saved.getString(it) },
        entry.text("text"), entry.getLong("files"),
    )
}

fun JSONArray.toNetworks() = map { NetworkCard(it.getString("id"), it.getString("name"), it.getString("ip")) }

fun JSONArray.toHelp() = map { page ->
    HelpPage(page.getString("id"), page.getString("title"), page.getJSONArray("sections").map { it.getString("title") to it.getString("text") })
}

private fun JSONObject.text(key: String) = if (isNull(key)) null else getString(key)
private fun JSONObject.number(key: String) = if (isNull(key)) null else getInt(key)

private fun JSONArray.toDevices() = map {
    Device(it.getString("id"), it.getString("name"), it.getString("kind"), it.getString("model"))
}

private fun <T> JSONArray.map(read: (JSONObject) -> T) = List(length()) { read(getJSONObject(it)) }
