import QuickLook
import SwiftUI

/// Something that was received.
struct Received: Decodable, Equatable, Identifiable {
    var id: UInt64
    var time: TimeInterval
    var peer: String
    var title: String
    var size: Int64
    var files: Int
    var saved: [String]
    var text: String?

    var date: Date { Date(timeIntervalSince1970: time) }
    var places: Places { Places(saved) }
}

/// Where received files are now.
struct Places {
    /// What the app writes instead of a path once a file is in Photos.
    static let photos = "photos"

    let files: [URL]
    let inPhotos: Bool

    init(_ saved: [String]) {
        inPhotos = saved.contains(Self.photos)
        files = saved.filter { $0 != Self.photos }.map(Self.current).filter { FileManager.default.fileExists(atPath: $0.path) }
    }

    private static func current(_ path: String) -> URL {
        #if os(iOS)
        // The app's own folder gets a new address with every update.
        if let own = path.range(of: "/Documents/"), !FileManager.default.fileExists(atPath: path) {
            return URL.documentsDirectory.appending(path: path[own.upperBound...])
        }
        #endif
        return URL(filePath: path)
    }
}

/// What was received, newest first.
struct HistoryList: View {
    @ObservedObject var model = Model.shared
    @State private var clearing = false
    @State private var shown: URL?
    @State private var explained: Received?

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Heading(t("Received"))
                Spacer()
                if !model.history.isEmpty {
                    Button(t("Clear…")) { clearing = true }.buttonStyle(.borderless)
                        .confirmationDialog(t("Clear the list?"), isPresented: $clearing, titleVisibility: .visible) {
                            Button(t("Clear"), role: .destructive) { model.removeFromHistory(nil) }
                        } message: { Text(t("The files stay where they are.")) }
                }
            }
            if model.history.isEmpty {
                Text(t("What you receive is listed here.")).foregroundStyle(.secondary).card()
            }
            if !model.history.isEmpty {
                LazyVStack(spacing: 0) {
                    ForEach(model.history) { entry in
                        VStack(spacing: 0) {
                            if entry.id != model.history.first?.id { Line().padding(.leading, 16) }
                            row(entry).padding(.horizontal, 16).padding(.vertical, 12)
                        }
                        .swipedAway { model.removeFromHistory(entry) }
                    }
                }
                .swipeable()
                .surface()
                .clipShape(RoundedRectangle(cornerRadius: Theme.corner, style: .continuous))
            }
        }
        .alert(explained?.title ?? "", isPresented: Binding(
            get: { explained != nil }, set: { if !$0 { explained = nil } }), presenting: explained) { _ in
            Button(t("OK")) {}
        } message: { Text(information($0)) }
        .quickLookPreview($shown)
        .task(id: model.status?.history) { model.loadHistory() }
    }

    private func row(_ entry: Received) -> some View {
        let places = entry.places
        return Menu {
            if let text = entry.text {
                Button { copy(text) } label: { Label(t("Copy Text"), systemImage: "doc.on.doc") }
            }
            if let first = places.files.first {
                #if os(macOS)
                Button(t("Open")) { NSWorkspace.shared.open(first) }
                Button(t("Show in Finder")) { NSWorkspace.shared.activateFileViewerSelecting(places.files) }
                #else
                if !first.hasDirectoryPath {
                    Button { shown = first } label: { Label(t("Open"), systemImage: "doc") }
                }
                ShareLink(items: places.files)
                Button { showInFiles(first) } label: { Label(t("Show in Files"), systemImage: "folder") }
                #endif
            }
            Button { explained = entry } label: { Label(t("Information"), systemImage: "info.circle") }
            Divider()
            Button(role: .destructive) { model.removeFromHistory(entry) } label: {
                Label(t("Remove from List"), systemImage: "trash")
            }
        } label: {
            SymbolLabel(title: entry.text ?? entry.title, detail: details(entry, places),
                        icon: entry.text != nil ? "text.alignleft" : places.inPhotos ? "photo.fill" : "document.fill",
                        file: places.files.first)
        }
        .menuIndicator(.hidden)
        .buttonStyle(Press())
    }

    private func information(_ entry: Received) -> String {
        var lines = [t("From {0}", entry.peer), entry.date.formatted(Date.FormatStyle(date: .long, time: .shortened, locale: Words.shared.locale))]
        if entry.text == nil {
            lines.append(count(files: entry.files) + ", " + human(entry.size))
        }
        let places = entry.places
        if let folder = places.files.first?.deletingLastPathComponent() { lines.append(t("In {0}", folder.lastPathComponent)) }
        if places.inPhotos { lines.append(t("In Photos")) }
        return lines.joined(separator: "\n")
    }

    private func details(_ entry: Received, _ places: Places) -> String {
        var parts = [entry.peer, entry.date.formatted(Date.RelativeFormatStyle(presentation: .named, locale: Words.shared.locale))]
        if entry.size > 0 { parts.append(human(entry.size)) }
        if places.inPhotos { parts.append(t("In Photos")) }
        else if !entry.saved.isEmpty && places.files.isEmpty { parts.append(t("moved or deleted")) }
        return parts.joined(separator: " · ")
    }
}

private extension View {
    /// Swiping works outside of lists since the systems of 2026. The menu has it too.
    @ViewBuilder func swipedAway(_ remove: @escaping () -> Void) -> some View {
        if #available(iOS 27, macOS 27, *) {
            swipeActions { Button(role: .destructive, action: remove) { Label(t("Remove from List"), systemImage: "trash") } }
        } else { self }
    }

    @ViewBuilder func swipeable() -> some View {
        if #available(iOS 27, macOS 27, *) { swipeActionsContainer() } else { self }
    }
}

#if os(iOS)
/// Opens the Files app at the folder that holds this.
@MainActor func showInFiles(_ file: URL) {
    var place = URLComponents(url: file.deletingLastPathComponent(), resolvingAgainstBaseURL: false)
    place?.scheme = "shareddocuments"
    if let url = place?.url { UIApplication.shared.open(url) }
}
#endif

func copy(_ text: String) {
    #if os(macOS)
    NSPasteboard.general.clearContents()
    NSPasteboard.general.setString(text, forType: .string)
    #else
    UIPasteboard.general.string = text
    #endif
}
