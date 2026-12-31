import SwiftUI

#if os(macOS)
import AppKit
import IOKit.ps
#else
import UIKit
#endif

@MainActor
final class Model: ObservableObject {
    static let shared = Model()

    @Published private(set) var status: Status?
    @Published private(set) var speed: Int64 = 0
    @Published var outbox: Outbox?
    @Published var error: String?
    /// Set by the menu bar for the window to act on.
    @Published var asked: MenuAction?
    #if os(macOS)
    /// Set for a moment to bring up the main window.
    @Published var wantsWindow = false
    #endif
    @Published private(set) var history: [Received] = []
    /// The last result, once the user has closed it.
    @Published private var closedResult: Progress?

    /// Native calls run here, one at a time and in order.
    private let worker = DispatchQueue(label: "hopdrop")
    private var lastBytes: Int64 = 0
    private var lastTime = Date()
    /// Files outside the app stay readable only while we hold on to them.
    private var held: [URL] = []
    #if os(macOS)
    private var awake: NSObjectProtocol?
    #endif

    /// Received files that Photos did not take, or is taking right now.
    private var triedPhotos: Set<String> = []
    static let galleryKey = "saveToPhotos"
    static let closeKey = "closeResults"
    /// Since when the last result is on screen.
    private var resultSince: Date?
    @Published private var answeredPin: UInt64?
    private static let folderKey = "folder"

    #if os(macOS)
    static var folderName: String { t("Downloads") }
    #else
    static let folderName = "Hopdrop"
    #endif

    /// Where received files go, unless the user chooses another folder.
    static let folder: URL = {
        #if os(macOS)
        let kind = FileManager.SearchPathDirectory.downloadsDirectory
        #else
        let kind = FileManager.SearchPathDirectory.documentDirectory
        #endif
        return FileManager.default.urls(for: kind, in: .userDomainMask)[0].resolvingSymlinksInPath()
    }()

    private init() {
        let environment = ProcessInfo.processInfo.environment
        let support = URL.applicationSupportDirectory.appending(path: "Hopdrop App")
        #if os(macOS)
        let name = Host.current().localizedName ?? "Mac"
        let sources = IOPSCopyPowerSourcesInfo()?.takeRetainedValue()
        let portable = sources.flatMap { IOPSCopyPowerSourcesList($0)?.takeRetainedValue() as? [CFTypeRef] }?.contains {
            let about = IOPSGetPowerSourceDescription(sources, $0)?.takeUnretainedValue() as? [String: Any]
            return about?[kIOPSTypeKey] as? String == kIOPSInternalBatteryType
        } == true
        let (kind, model) = portable ? ("laptop", "MacBook") : ("desktop", "Mac")
        #else
        let name = UIDevice.current.shownName
        let kind = UIDevice.current.userInterfaceIdiom == .pad ? "tablet" : "phone"
        let model = UIDevice.current.product
        #endif
        // The overrides let tests run apart from the user's real identity and files.
        send([
            "do": "start",
            "data": environment["HOPDROP_HOME"] ?? support.path,
            "folder": environment["HOPDROP_FOLDER"] ?? Self.folder.path,
            "device": environment["HOPDROP_NAME"] ?? name,
            "kind": kind, "model": model,
        ])
        #if os(iOS) || STORE
        restoreFolder()
        #endif
        Task { await poll() }
    }

    func setFolder(_ url: URL?) {
        let path: Any = url?.path ?? NSNull()
        #if os(iOS) || STORE
        // Only a bookmark gives access again after a restart.
        guard let url else {
            UserDefaults.standard.removeObject(forKey: Self.folderKey)
            return send(["do": "folder", "path": path])
        }
        do {
            guard url.startAccessingSecurityScopedResource() else { throw CocoaError(.fileReadNoPermission) }
            UserDefaults.standard.set(try url.bookmarkData(options: Self.making), forKey: Self.folderKey)
        } catch { return self.error = error.localizedDescription }
        #endif
        send(["do": "folder", "path": path])
    }

    #if os(iOS) || STORE
    #if os(macOS)
    private static let making: URL.BookmarkCreationOptions = .withSecurityScope
    private static let using: URL.BookmarkResolutionOptions = .withSecurityScope
    #else
    private static let making: URL.BookmarkCreationOptions = []
    private static let using: URL.BookmarkResolutionOptions = []
    #endif

    private func restoreFolder() {
        guard let bookmark = UserDefaults.standard.data(forKey: Self.folderKey) else { return }
        var stale = false
        if let url = try? URL(resolvingBookmarkData: bookmark, options: Self.using, bookmarkDataIsStale: &stale),
           url.startAccessingSecurityScopedResource() {
            if stale, let fresh = try? url.bookmarkData(options: Self.making) { UserDefaults.standard.set(fresh, forKey: Self.folderKey) }
            send(["do": "folder", "path": url.path])
        } else {
            setFolder(nil)
            error = t("The folder you chose is gone, so files go to Hopdrop’s own folder again.")
        }
    }
    #endif

    #if os(iOS)

    /// Received pictures go to Photos, if the user wants that.
    private func fillGallery(_ status: Status) {
        let progress = status.progress
        let wanted = UserDefaults.standard.object(forKey: Self.galleryKey) as? Bool ?? true
        // A link for receiving stays open while files keep arriving.
        guard wanted, progress.state == .done || status.link?.arrived != nil, !progress.sending else { return }
        let new = progress.saved.filter { !triedPhotos.contains($0) && Gallery.takes(URL(filePath: $0)) }
        guard !new.isEmpty else { return }
        triedPhotos.formUnion(new)
        Task {
            for path in new where await Gallery.move(URL(filePath: path)) {
                triedPhotos.remove(path)
                send(["do": "moved", "from": path, "to": Places.photos])
            }
        }
    }
    #endif

    func loadHistory() {
        worker.async {
            let history = (try? Bridge.history()) ?? []
            Task { @MainActor in if history != self.history { self.history = history } }
        }
    }

    private func poll() async {
        while true {
            let latest = await withCheckedContinuation { done in
                worker.async { done.resume(returning: try? Bridge.status()) }
            }
            if let latest { update(latest) }
            try? await Task.sleep(for: .milliseconds(400))
        }
    }

    private func update(_ latest: Status) {
        let elapsed = Date().timeIntervalSince(lastTime)
        // Publishing an unchanged value would still redraw, even under an open menu.
        let now = max(0, Int64(Double(latest.progress.bytes - lastBytes) / elapsed))
        if now != speed { speed = now }
        (lastBytes, lastTime) = (latest.progress.bytes, Date())
        #if os(macOS)
        if latest.invite != nil && status?.invite == nil {
            NSApp.requestUserAttention(.criticalRequest)
        }
        if latest.progress.busy, awake == nil {
            let options: ProcessInfo.ActivityOptions = [.userInitiated, .idleSystemSleepDisabled]
            awake = ProcessInfo.processInfo.beginActivity(options: options, reason: "Transferring files")
        } else if !latest.progress.busy, let activity = awake {
            ProcessInfo.processInfo.endActivity(activity)
            awake = nil
        }
        #else
        // Locking the screen suspends the app, which would pause the transfer.
        UIApplication.shared.isIdleTimerDisabled = latest.progress.busy
        fillGallery(latest)
        #endif
        if latest != status { status = latest }
        closeOldResult()
    }

    /// Text stays, because closing it would be the last chance to read it.
    private func closeOldResult() {
        guard UserDefaults.standard.bool(forKey: Self.closeKey), let result, result.state == .done, result.text == nil
        else { return resultSince = nil }
        if let resultSince, Date().timeIntervalSince(resultSince) > 4 { closeResult() }
        resultSince = resultSince ?? Date()
    }

    /// The PIN to ask the user for. Not again while the answer is on its way.
    var pinQuestion: PinQuestion? {
        status?.pin_question.flatMap { $0.id == answeredPin ? nil : $0 }
    }

    func answer(_ question: PinQuestion, pin: String?) {
        answeredPin = question.id
        send(["do": "pin", "pin": pin ?? NSNull()])
    }

    /// See `App::set` in the bridge.
    func set(_ key: String, _ value: Any?) { send(["do": "set", "key": key, "value": value ?? NSNull()]) }
    /// The menus, and messages that are on screen.
    func languageChanged() { objectWillChange.send() }
    func restart() { send(["do": "restart"]) }

    func load<T>(_ what: @escaping () throws -> [T]) async -> [T] {
        await withCheckedContinuation { done in
            worker.async { done.resume(returning: (try? what()) ?? []) }
        }
    }

    private func send(_ command: [String: Any]) {
        error = nil
        worker.async {
            do { try Bridge.run(command) } catch {
                let message = error.localizedDescription
                Task { @MainActor in self.error = message }
            }
        }
    }

    var busy: Bool { status?.progress.busy == true }

    /// A finished transfer that is still worth showing.
    var result: Progress? {
        guard let progress = status?.progress, [.done, .failed].contains(progress.state),
              progress != closedResult else { return nil }
        return progress
    }
    func closeResult() { closedResult = status?.progress }

    /// Choose text to send. With a device it goes straight there.
    func choose(text: String, for device: Device? = nil) {
        guard !text.isEmpty else { return }
        var chosen = outbox ?? Outbox()
        chosen.add(text)
        outbox = chosen
        if let device { deliver(to: device.id) }
    }

    /// Choose files to send, in addition to what is already chosen.
    /// With a device they go straight there.
    func choose(_ urls: [URL], for device: Device? = nil) {
        guard !urls.isEmpty else { return }
        if outbox == nil {
            held.forEach { $0.stopAccessingSecurityScopedResource() }
            held = []
        }
        held += urls.filter { $0.startAccessingSecurityScopedResource() }
        var chosen = outbox ?? Outbox()
        chosen.add(urls)
        outbox = chosen
        if let device { deliver(to: device.id) }
    }

    func paste(for device: Device? = nil) {
        Task {
            do {
                switch try await Clipboard.read() {
                case .files(let urls): choose(urls, for: device)
                case .text(let text): choose(text: text, for: device)
                case .nothing: error = t("There is nothing on the clipboard that can be sent.")
                }
            } catch { self.error = error.localizedDescription }
        }
    }

    func remove(_ item: Outbox.Item) {
        outbox?.remove(item)
        if outbox?.items.isEmpty == true { outbox = nil }
    }

    /// Files opened with the app, or things handed over by the share extension.
    func open(_ url: URL) {
        guard !url.isFileURL else { return choose([url]) }
        takeShared()
    }

    func takeShared() {
        let shared = Inbox.take()
        choose(shared.files)
        shared.texts.forEach { choose(text: $0) }
    }

    /// To a device, or "code" or "link".
    func deliver(to target: String, link: LinkChoices? = nil) {
        deliver(["target": target].merging(link?.command ?? [:]) { $1 })
    }

    /// Let browsers send to us.
    func openInbox(_ link: LinkChoices) {
        closeResult()
        send(["do": "inbox"].merging(link.command) { $1 })
    }

    func deliver(to several: Set<String>) { deliver(["targets": Array(several)]) }

    private func deliver(_ target: [String: Any]) {
        guard let chosen = outbox else { return }
        outbox = nil
        closeResult()
        let content: [String: Any] = [
            "do": "send", "files": chosen.urls.map { ["path": $0.path] }, "text": chosen.text,
        ]
        send(content.merging(target) { $1 })
    }

    func receive(code: String) {
        send(["do": "receive", "code": code.trimmingCharacters(in: .whitespacesAndNewlines)])
    }
    /// With `picks`, only those files, perhaps under other names.
    func answer(_ invite: Invite, accept: Bool, picks: [[String: Any]]? = nil) {
        if accept { closeResult() }
        send(["do": "answer", "id": invite.id, "accept": accept, "picks": picks ?? NSNull()])
    }
    func setAutoAccept(_ on: Bool) { send(["do": "auto_accept", "on": on]) }
    func setKeepHistory(_ on: Bool) { send(["do": "keep_history", "on": on]) }
    func removeFromHistory(_ entry: Received?) { send(["do": "forget_history", "id": entry?.id ?? NSNull()]) }
    func cancel() { send(["do": "cancel"]) }
    func setLocalOnly(_ on: Bool) { send(["do": "local_only", "on": on]) }
    func find(_ address: String) { send(["do": "find", "address": address]) }
    #if os(iOS)
    /// Without Apple's multicast permission, others are only found by asking every address.
    func searchWhileAlone() async {
        while !Task.isCancelled {
            if status?.nearby.isEmpty != false { rescan() }
            try? await Task.sleep(for: .seconds(15))
        }
    }
    #endif
    func rescan() { send(["do": "rescan"]) }
    func answer(_ visitor: Visitor, accept: Bool) {
        send(["do": "answer_visitor", "id": visitor.id, "accept": accept])
    }
    func setFavorite(_ device: Device, _ on: Bool, name: String? = nil) {
        send(["do": "favorite", "id": device.id, "on": on].merging(name.map { ["name": $0] } ?? [:]) { $1 })
    }
    func forget(_ device: Device) { send(["do": "forget", "id": device.id]) }
}

/// Who may use a web link, and how.
struct LinkChoices {
    /// Empty to have one chosen, nil for none.
    var pin: String?
    var ask: Bool
    var https: Bool

    var command: [String: Any] { ["pin": pin ?? NSNull(), "ask": ask, "https": https] }
}
