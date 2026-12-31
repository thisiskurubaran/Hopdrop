import Foundation

/// Where the share extension leaves things for the app.
enum Inbox {
    #if os(iOS) || STORE
    static let group = "group.app.hopdrop"
    #endif
    static let link = URL(string: "hopdrop://shared")!
    private static let textFile = ".text"
    private static let placeFile = ".place"

    private static var folder: URL? {
        #if os(macOS) && !STORE
        // The extension may use only this folder. Its own home is elsewhere, so ask for the user's.
        guard let home = getpwuid(getuid())?.pointee.pw_dir else { return nil }
        return URL(filePath: String(cString: home)).appending(path: "Library/Caches/app.hopdrop.in/Shared")
        #else
        return FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: group)?.appending(path: "Shared")
        #endif
    }

    static func put(file: URL) throws {
        // Two files may share a name, so each gets its own folder.
        guard let folder = folder?.appending(path: UUID().uuidString) else { return }
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: file, to: folder.appending(path: file.lastPathComponent))
    }

    #if os(macOS)
    /// Only where the file is, for the app to read it from there.
    static func put(place: URL) throws { try put(place.path, as: placeFile) }
    #endif

    static func put(text: String) throws { try put(text, as: textFile) }

    private static func put(_ text: String, as name: String) throws {
        guard let folder = folder?.appending(path: UUID().uuidString) else { return }
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try Data(text.utf8).write(to: folder.appending(path: name))
    }

    /// Move everything out, so that it is offered once.
    static func take() -> (files: [URL], texts: [String]) {
        let files = FileManager.default
        guard let folder, files.fileExists(atPath: folder.path) else { return ([], []) }
        let mine = URL.temporaryDirectory.appending(path: UUID().uuidString)
        guard (try? files.moveItem(at: folder, to: mine)) != nil else { return ([], []) }
        let all = (try? files.contentsOfDirectory(at: mine, includingPropertiesForKeys: nil)) ?? []
        let items = all.flatMap { (try? files.contentsOfDirectory(at: $0, includingPropertiesForKeys: nil)) ?? [] }
        let read = { (name: String) in
            items.filter { $0.lastPathComponent == name }.compactMap { try? String(contentsOf: $0, encoding: .utf8) }
        }
        let own = items.filter { ![textFile, placeFile].contains($0.lastPathComponent) }
        return (own + read(placeFile).map { URL(filePath: $0) }, read(textFile))
    }
}
