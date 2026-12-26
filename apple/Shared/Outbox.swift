import SwiftUI
import UniformTypeIdentifiers

/// The kinds of thing a person can choose to send.
enum Kind: String, CaseIterable, Identifiable {
    case files
    #if os(iOS)
    case photos
    #endif
    case text, paste

    var id: Self { self }
    var title: String {
        switch self {
        case .files: t("Files")
        #if os(iOS)
        case .photos: t("Photos")
        #endif
        case .text: t("Text")
        case .paste: t("Paste")
        }
    }

    var icon: String {
        switch self {
        case .files: "folder.fill"
        #if os(iOS)
        case .photos: "photo.fill"
        #endif
        case .text: "text.alignleft"
        case .paste: "document.on.clipboard.fill"
        }
    }

    var action: String {
        switch self {
        case .files: t("Send Files…")
        #if os(iOS)
        case .photos: t("Send Photos…")
        #endif
        case .text: t("Send Text…")
        case .paste: t("Send from Clipboard")
        }
    }
}

/// What the user has chosen to send.
struct Outbox: Equatable {
    struct Item: Identifiable, Equatable {
        /// A file or folder, or nothing for the text.
        var url: URL?
        var name: String
        var size: Int64?

        var id: String { url?.absoluteString ?? "text" }
        var icon: String { url == nil ? "text.alignleft" : url!.hasDirectoryPath ? "folder.fill" : "document.fill" }
    }

    private(set) var items: [Item] = []
    private(set) var text = ""

    var urls: [URL] { items.compactMap(\.url) }
    var size: Int64 { items.compactMap(\.size).reduce(0, +) }

    mutating func add(_ urls: [URL]) {
        for url in urls where !self.urls.contains(url) {
            let size = url.hasDirectoryPath ? nil : try? url.resourceValues(forKeys: [.fileSizeKey]).fileSize
            items.append(Item(url: url, name: url.lastPathComponent, size: size.map(Int64.init)))
        }
    }

    mutating func add(_ more: String) {
        text += text.isEmpty ? more : "\n" + more
        items.removeAll { $0.url == nil }
        items.append(Item(name: text))
    }

    mutating func remove(_ item: Item) {
        items.removeAll { $0.id == item.id }
        if item.url == nil { text = "" }
    }
}

/// What is on the clipboard.
enum Clipboard {
    case files([URL]), text(String), nothing

    #if os(macOS)
    @MainActor static func read() async throws -> Clipboard {
        let board = NSPasteboard.general
        let files = board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true])
        if let files = files as? [URL], !files.isEmpty { return .files(files) }
        if let text = board.string(forType: .string), !text.isEmpty { return .text(text) }
        if let image = NSImage(pasteboard: board)?.tiffRepresentation,
           let png = NSBitmapImageRep(data: image)?.representation(using: .png, properties: [:]) {
            return .files([try save(png, as: "Pasted image.png")])
        }
        return .nothing
    }
    #else
    @MainActor static func read() async throws -> Clipboard {
        let board = UIPasteboard.general
        if board.hasImages, let png = board.image?.pngData() {
            return .files([try save(png, as: "Pasted image.png")])
        }
        if board.hasStrings, let text = board.string, !text.isEmpty { return .text(text) }
        if board.hasURLs, let url = board.url { return .text(url.absoluteString) }
        for provider in board.itemProviders where provider.hasItemConformingToTypeIdentifier(UTType.data.identifier) {
            let copy: URL? = try await withCheckedThrowingContinuation { done in
                _ = provider.loadFileRepresentation(forTypeIdentifier: UTType.data.identifier) { url, error in
                    do { done.resume(returning: try url.map(keep)) } catch { done.resume(throwing: error) }
                }
            }
            if let copy { return .files([copy]) }
        }
        return .nothing
    }
    #endif

    private static func save(_ data: Data, as name: String) throws -> URL {
        let url = try newFolder().appending(path: name)
        try data.write(to: url)
        return url
    }
}

/// The system clears the temporary folder.
func newFolder() throws -> URL {
    let folder = URL.temporaryDirectory.appending(path: UUID().uuidString)
    try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
    return folder
}

/// Copy a file that the system would take away again.
func keep(_ url: URL) throws -> URL {
    let copy = try newFolder().appending(path: url.lastPathComponent)
    try FileManager.default.copyItem(at: url, to: copy)
    return copy
}
