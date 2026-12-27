#if os(iOS)
import UIKit
import UniformTypeIdentifiers

/// "Hopdrop" in the share sheet: hands everything to the app and opens it.
@objc(ShareViewController)
final class ShareViewController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        let spinner = UIActivityIndicatorView(style: .large)
        spinner.startAnimating()
        spinner.center = view.center
        spinner.autoresizingMask = [.flexibleTopMargin, .flexibleBottomMargin, .flexibleLeftMargin, .flexibleRightMargin]
        view.addSubview(spinner)
        Task {
            let items = extensionContext?.inputItems as? [NSExtensionItem] ?? []
            do {
                for provider in items.flatMap({ $0.attachments ?? [] }) { try await take(provider) }
                openApp()
                extensionContext?.completeRequest(returningItems: nil)
            } catch {
                extensionContext?.cancelRequest(withError: error)
            }
        }
    }

    private func take(_ provider: NSItemProvider) async throws {
        let link = provider.hasItemConformingToTypeIdentifier(UTType.url.identifier)
            && !provider.hasItemConformingToTypeIdentifier(UTType.fileURL.identifier)
        if link, let url = try await provider.loadItem(forTypeIdentifier: UTType.url.identifier) as? URL {
            return try Inbox.put(text: url.absoluteString)
        }
        if provider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier), provider.suggestedName == nil,
           let text = try await provider.loadItem(forTypeIdentifier: UTType.plainText.identifier) as? String {
            return try Inbox.put(text: text)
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

    /// Extensions have no official way to open their app. If this stops
    /// working, the app still finds everything when it is next opened.
    private func openApp() {
        var next: UIResponder? = self
        while let responder = next {
            if let app = responder as? UIApplication {
                app.open(Inbox.link, options: [:], completionHandler: nil)
                return
            }
            next = responder.next
        }
    }
}
#endif
