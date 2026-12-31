#if os(macOS)
import AppKit
import UniformTypeIdentifiers

/// "Hopdrop" in the Mac's share menu: hands everything to the app and opens it.
@objc(ShareViewController)
final class ShareViewController: NSViewController {
    override func loadView() {
        let spinner = NSProgressIndicator(frame: NSRect(x: 24, y: 24, width: 32, height: 32))
        spinner.style = .spinning
        spinner.startAnimation(nil)
        view = NSView(frame: NSRect(x: 0, y: 0, width: 80, height: 80))
        view.addSubview(spinner)
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        Task {
            let items = extensionContext?.inputItems as? [NSExtensionItem] ?? []
            do {
                let all = items.flatMap { $0.attachments ?? [] }
                for provider in all { try await take(provider) }
                // Some apps share selected text without an attachment.
                if all.isEmpty { try items.compactMap(\.attributedContentText).forEach { try Inbox.put(text: $0.string) } }
                NSWorkspace.shared.open(Inbox.link)
                extensionContext?.completeRequest(returningItems: nil)
            } catch {
                extensionContext?.cancelRequest(withError: error)
            }
        }
    }

    private func take(_ provider: NSItemProvider) async throws {
        if provider.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier),
           let url = try await url(from: provider, UTType.fileURL) {
            // Files that only live for the moment are copied. All others stay where they are.
            #if STORE
            // The app may not read them there. On the same disk a copy takes no space.
            let passing = true
            #else
            let passing = ["/Library/Containers/", "/var/folders/", "/Library/Group Containers/"].contains { url.path.contains($0) }
            #endif
            return passing ? try Inbox.put(file: url) : try Inbox.put(place: url)
        }
        if provider.hasItemConformingToTypeIdentifier(UTType.url.identifier), let url = try await url(from: provider, UTType.url) {
            return try Inbox.put(text: url.absoluteString)
        }
        if provider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier), provider.suggestedName == nil {
            let item = try await provider.loadItem(forTypeIdentifier: UTType.plainText.identifier)
            if let text = item as? String ?? (item as? Data).map({ String(decoding: $0, as: UTF8.self) }) { return try Inbox.put(text: text) }
        }
        let type = provider.registeredTypeIdentifiers.first ?? UTType.data.identifier
        try await withCheckedThrowingContinuation { (done: CheckedContinuation<Void, Error>) in
            _ = provider.loadFileRepresentation(forTypeIdentifier: type) { url, error in
                do {
                    guard let url else { throw error ?? CocoaError(.fileReadUnknown) }
                    try Inbox.put(file: url)
                    done.resume()
                } catch { done.resume(throwing: error) }
            }
        }
    }

    /// Apps hand over addresses either as such or as data.
    private func url(from provider: NSItemProvider, _ type: UTType) async throws -> URL? {
        let item = try await provider.loadItem(forTypeIdentifier: type.identifier)
        let url = item as? URL ?? (item as? Data).flatMap { URL(dataRepresentation: $0, relativeTo: nil) }
        return url.map { ($0 as NSURL).filePathURL ?? $0 }
    }
}
#endif
