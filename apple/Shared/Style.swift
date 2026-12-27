import SwiftUI

extension View {
    /// Forms on the app's own background.
    func onCanvas() -> some View { scrollContentBackground(.hidden).font(TextType.body.font).background(Theme.canvas, ignoresSafeAreaEdges: .all) }

    /// Said outright, because a page that takes another one's place keeps its title's size.
    @ViewBuilder func largeTitle() -> some View {
        #if os(iOS)
        navigationBarTitleDisplayMode(.large)
        #else
        self
        #endif
    }

    @ViewBuilder func smallTitle() -> some View {
        #if os(iOS)
        navigationBarTitleDisplayMode(.inline)
        #else
        self
        #endif
    }
}

/// Settings between thin lines, on the app's own background.
struct Choices<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        #if os(iOS)
        List { rows }.listStyle(.grouped).onCanvas()
        #else
        Form { rows }.formStyle(.grouped).onCanvas()
        #endif
    }

    private var rows: some View {
        Group { content }.listRowBackground(Color.clear).listRowSeparatorTint(Theme.line).listSectionSeparatorTint(Theme.line)
    }
}

/// Closes a sheet without doing anything.
struct CancelButton: View {
    let action: () -> Void

    var body: some View {
        #if os(iOS)
        if #available(iOS 26, *) {
            Button(role: .cancel, action: action) { Label(t("Cancel"), systemImage: "xmark") }
        } else { Button(t("Cancel"), role: .cancel, action: action) }
        #else
        Button(t("Cancel"), role: .cancel, action: action)
        #endif
    }
}

/// Answers that take a second key, so that nobody gives them while typing.
extension KeyboardShortcut {
    static let agree = KeyboardShortcut(.return, modifiers: .command)
    static let refuse = KeyboardShortcut(.delete, modifiers: .command)
}

/// A row: a symbol or a picture, a title and perhaps a second line.
struct SymbolLabel: View {
    let title: String
    var detail: String?
    let icon: String
    /// A file to show a picture of.
    var file: URL?
    var look = Look.soft
    /// Whether it leads somewhere.
    var go = false

    var body: some View {
        HStack(spacing: 16) {
            Thumbnail(url: file, icon: icon, look: look)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).type(.row).foregroundStyle(Theme.text).lineLimit(2)
                if let detail { Text(detail).type(.detail).foregroundStyle(Theme.second) }
            }
            Spacer(minLength: 0)
            if go { Image(systemName: "chevron.forward").font(.footnote.weight(.semibold)).foregroundStyle(Theme.outline) }
        }
        .multilineTextAlignment(.leading)
        .contentShape(Rectangle())
    }
}

/// The name of a setting. Settings on iPhone and iPad have symbols, those on the Mac have none.
struct SettingLabel: View {
    let title: String
    var detail: String?
    let icon: String
    var look = Look.soft

    var body: some View {
        HStack(spacing: 16) {
            #if os(iOS)
            Chip(icon, look: look)
            #endif
            VStack(alignment: .leading, spacing: 2) {
                Text(title).foregroundStyle(Theme.text)
                if let detail { Text(detail).type(.note).foregroundStyle(Theme.second) }
            }
        }
    }
}
