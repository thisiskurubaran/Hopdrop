package app.hopdrop

import android.os.LocaleList
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.json.JSONArray
import org.json.JSONObject

/**
 * A text in the user's language. Values take the places of {0}, {1} and so on.
 * The languages are in lang/, and the Rust side picks the best one.
 */
fun t(english: String, vararg values: Any?): String =
    values.foldIndexed(Words.say(english)) { place, text, value -> text.replace("{$place}", value.toString()) }

object Words {
    private var words by mutableStateOf(mapOf<String, String>())
    /** Such as "de". */
    var code = "en"
        private set
    /** Codes with the names that their speakers use. */
    var languages = listOf<Pair<String, String>>()
        private set

    fun load(wanted: LocaleList) {
        val tags = List(wanted.size()) { wanted[it].toLanguageTag() }
        val pack = Native.run("words", "prefer" to JSONArray(tags)) ?: return
        code = pack.getString("code")
        languages = pack.getJSONArray("languages").let { all ->
            List(all.length()) { all.getJSONObject(it).run { getString("code") to getString("name") } }
        }
        words = pack.getJSONObject("words").run { keys().asSequence().associateWith(::getString) }
    }

    /** Capitals and the final "…" are the same as in the English text. */
    fun say(english: String): String {
        val own = words[english.removeSuffix("…").lowercase()] ?: return english
        return if (english.endsWith("…")) "$own…" else own
    }
}
