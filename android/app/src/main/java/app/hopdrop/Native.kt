package app.hopdrop

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject

/** The Rust side. Commands are listed in bridge/src/app.rs. */
object Native {
    init { System.loadLibrary("hopdrop") }

    @JvmStatic external fun prepare(context: Context)
    @JvmStatic private external fun call(command: String): String?

    /** Run a command, returning its result. May block. */
    fun run(name: String, vararg values: Pair<String, Any>): JSONObject? =
        reply(name, *values).optJSONObject("ok")

    /** The same, for a command that answers with a list. */
    fun list(name: String): JSONArray = reply(name).optJSONArray("ok") ?: JSONArray()

    private fun reply(name: String, vararg values: Pair<String, Any>): JSONObject {
        val command = JSONObject().put("do", name)
        values.forEach { (key, value) -> command.put(key, value) }
        val reply = JSONObject(checkNotNull(call(command.toString())) { "Hopdrop stopped responding" })
        check(!reply.has("error")) { reply.getString("error") }
        return reply
    }
}
