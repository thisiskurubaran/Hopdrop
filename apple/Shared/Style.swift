import SwiftUI

extension View {
    /// Forms on the app's own background.
    func onCanvas() -> some View { scrollContentBackground(.hidden).background(Theme.canvas, ignoresSafeAreaEdges: .all) }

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
        HStack(spacing: 12) {
            Thumbnail(url: file, icon: icon, look: look)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).fontWeight(.medium).foregroundStyle(Color.primary).lineLimit(2)
                if let detail { Text(detail).font(.subheadline).foregroundStyle(Color.secondary) }
            }
            Spacer(minLength: 0)
            if go { Image(systemName: "chevron.forward").font(.footnote.weight(.semibold)).foregroundStyle(.tertiary) }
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
        HStack(spacing: 12) {
            #if os(iOS)
            Chip(icon, look: look, size: 34)
            #endif
            VStack(alignment: .leading, spacing: 2) {
                Text(title).foregroundStyle(Color.primary)
                if let detail { Text(detail).font(.footnote).foregroundStyle(Color.secondary) }
            }
        }
    }
}
