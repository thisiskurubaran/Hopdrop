import SwiftUI

/// A text in the user's language. Values take the places of {0}, {1} and so on.
/// The languages are in lang/, and the Rust side picks the best one.
func t(_ english: String, _ values: Any...) -> String {
    var text = Words.shared.say(english)
    for (place, value) in values.enumerated() {
        text = text.replacingOccurrences(of: "{\(place)}", with: "\(value)")
    }
    return text
}

/// Views that use a text are drawn again when the language changes.
@Observable
final class Words {
    static let shared = Words()

    private var pack: Pack
    var languages: [Pack.Language] { pack.languages }
    /// Such as "de".
    var code: String { pack.code }
    var direction: LayoutDirection { pack.right_to_left ? .rightToLeft : .leftToRight }

    /// For dates and sizes: the language with the user's own region.
    var locale: Locale {
        let current = Locale.current
        guard let region = current.region, current.language.languageCode?.identifier != code else { return current }
        return Locale(identifier: "\(code)_\(region.identifier)")
    }

    struct Pack: Decodable {
        var code = "en"
        var right_to_left = false
        var words: [String: String] = [:]
        var languages: [Language] = []

        struct Language: Decodable, Hashable {
            var code: String
            var name: String
        }
    }

    // The system keeps each app's own language here, and its settings change it too.
    private static let key = "AppleLanguages"

    private init() { pack = Self.load() }

    /// What the user chose for this app, or nil to follow the system.
    var chosen: String? {
        _ = pack.code
        let own = UserDefaults.standard.persistentDomain(forName: Bundle.main.bundleIdentifier ?? "")
        return (own?[Self.key] as? [String])?.first == nil ? nil : code
    }

    func choose(_ code: String?) {
        if let code { UserDefaults.standard.set([code], forKey: Self.key) } else { UserDefaults.standard.removeObject(forKey: Self.key) }
        pack = Self.load()
    }

    private static func load() -> Pack {
        let wanted = UserDefaults.standard.stringArray(forKey: key) ?? Locale.preferredLanguages
        return (try? Bridge.words(wanted)) ?? Pack()
    }

    fileprivate func say(_ english: String) -> String {
        // Capitals and the final "…" are the same as in the English text.
        let open = english.hasSuffix("…")
        guard let own = pack.words[(open ? String(english.dropLast()) : english).lowercased()] else { return english }
        return open ? own + "…" : own
    }
}

extension View {
    /// Dates and the reading direction follow the chosen language.
    func speaking() -> some View {
        environment(\.locale, Words.shared.locale).environment(\.layoutDirection, Words.shared.direction)
    }
}

struct LanguagePicker: View {
    var body: some View {
        Picker(selection: Binding(get: { Words.shared.chosen ?? "" }, set: { Words.shared.choose($0.isEmpty ? nil : $0); Model.shared.languageChanged() })) {
            Text(t("System")).tag("")
            ForEach(Words.shared.languages, id: \.code) { Text(verbatim: $0.name).tag($0.code) }
        } label: { Text(t("Language")) }
        #if os(iOS)
        // Too many for a menu.
        .pickerStyle(.navigationLink)
        #endif
    }
}
