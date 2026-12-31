import SwiftUI
import UniformTypeIdentifiers

#if os(iOS)
import PhotosUI
#endif

/// The areas of the app. The Mac has a window for its settings instead.
enum Page: Hashable { case send, receive, settings, scan }

struct ContentView: View {
    @ObservedObject var model = Model.shared
    /// Set when sending began by picking a device.
    @State private var device: Device?
    @State private var page = Page.send
    @State private var pickingFiles = false
    @State private var writing = false
    #if os(macOS)
    @State private var receiving = false
    #endif
    @State private var linking = false
    @State private var pin = ""
    @AppStorage(Appearance.animationsKey) private var animations = true
    @State private var dropping = false
    #if os(iOS)
    @Environment(\.scenePhase) private var phase
    @State private var pickingPhotos = false
    @State private var photos: [PhotosPickerItem] = []
    @State private var loadingPhotos = false
    #endif

    var body: some View {
        TabView(selection: $page) {
            Tab(t("Send"), systemImage: "paperplane", value: .send) { send }
            Tab(t("Receive"), systemImage: "tray.and.arrow.down", value: .receive) { receive }
            #if os(iOS)
            Tab(t("Settings"), systemImage: "gearshape", value: .settings) { NavigationStack { SettingsView() } }
            Tab(t("Scan"), systemImage: "qrcode.viewfinder", value: .scan, role: scanRole) {
                NavigationStack { ScanView(shown: page == .scan) }
            }
            #endif
        }
        .tabViewStyle(.sidebarAdaptable)
        #if os(iOS)
        .task(id: phase) { if phase == .active { await model.searchWhileAlone() } }
        .transferBar(model.busy && (page == .settings || page == .scan) ? model.status?.progress : nil) { showTransfer() }
        #endif
        .dropDestination(for: URL.self) { urls, _ in
            guard model.status != nil, !model.busy else { return false }
            model.choose(urls)
            return true
        } isTargeted: { dropping = $0 && !model.busy }
        .overlay {
            if dropping {
                RoundedRectangle(cornerRadius: Theme.corner).strokeBorder(Theme.amber, lineWidth: 2).padding(8)
                    .allowsHitTesting(false)
            }
        }
        .fileImporter(
            isPresented: $pickingFiles, allowedContentTypes: [.item, .folder], allowsMultipleSelection: true
        ) { result in
            switch result {
            case .success(let urls): model.choose(urls, for: device)
            case .failure(let error): model.error = error.localizedDescription
            }
        }
        #if os(iOS)
        .photosPicker(isPresented: $pickingPhotos, selection: $photos)
        .onChange(of: photos) { Task { await loadPhotos() } }
        #endif
        .sheet(isPresented: $writing) { TextSheet { model.choose(text: $0, for: device) } }
        #if os(macOS)
        .sheet(isPresented: $receiving) { ReceiveSheet() }
        #endif
        .sheet(isPresented: $linking) { LinkSheet(receiving: true) }
        .sheet(item: Binding(get: { model.status?.invite }, set: { _ in })) { InviteSheet(invite: $0) }
        .alert(t("Something went wrong"), isPresented: Binding(
            get: { model.error != nil }, set: { if !$0 { model.error = nil } })) {
            Button(t("OK")) {}
        } message: { Text(model.error ?? "") }
        .alert(model.pinQuestion?.wrong == true ? t("Wrong PIN") : t("PIN Needed"), isPresented: Binding(
            get: { model.pinQuestion != nil }, set: { _ in }), presenting: model.pinQuestion) { question in
            TextField(t("PIN"), text: $pin).autocorrectionDisabled()
                #if os(iOS)
                .textInputAutocapitalization(.never)
                #endif
            Button(t("Cancel"), role: .cancel) { answer(question, nil) }
            Button(t("Send")) { answer(question, pin) }
        } message: { Text(t("{0} asks for the PIN shown in its Hopdrop settings.", $0.peer)) }
        .onAppear { Appearance.apply() }
        #if os(macOS)
        .toolbarBackgroundVisibility(.hidden, for: .windowToolbar)
        #endif
        .onChange(of: model.asked, initial: true) { _, action in
            guard let action else { return }
            model.asked = nil
            start(action)
        }
        // Show what is going on, wherever it was started.
        .onChange(of: model.outbox == nil) { if model.outbox != nil { page = .send } }
        .onChange(of: model.busy) { if model.busy { showTransfer() } }
        .onOpenURL { model.open($0) }
        #if os(iOS)
        .onChange(of: phase, initial: true) { if phase == .active { model.takeShared() } }
        #endif
        .animation(animations ? .snappy : nil, value: model.busy)
        .animation(animations ? .snappy : nil, value: model.result)
        .animation(animations ? .snappy : nil, value: model.outbox)
        .colored()
        .speaking()
    }

    private func start(_ action: MenuAction) {
        switch action {
        case .send(let kind):
            page = .send
            pick(kind)
        case .receive: scan()
        case .receiveLink: linking = true
        case .history: page = .receive
        }
    }

    private func showTransfer() { page = model.status?.progress.sending == true ? .send : .receive }

    private func scan() {
        #if os(iOS)
        page = .scan
        #else
        receiving = true
        #endif
    }

    #if os(iOS)
    /// Since iOS 27, a tab can stand apart from the others, within easy reach.
    private var scanRole: TabRole? {
        if #available(iOS 27, *) { .prominent } else { nil }
    }
    #endif

    private func answer(_ question: PinQuestion, _ given: String?) {
        model.answer(question, pin: given)
        pin = ""
    }

    private func pick(_ kind: Kind, _ device: Device? = nil) {
        self.device = device
        switch kind {
        case .files: pickingFiles = true
        case .text: writing = true
        case .paste: model.paste(for: device)
        #if os(iOS)
        case .photos: pickingPhotos = true
        #endif
        }
    }

    private var send: some View {
        NavigationStack {
            during { status in
                #if os(iOS)
                SendView(status: status, loadingPhotos: loadingPhotos, pick: pick)
                #else
                SendView(status: status, loadingPhotos: false, pick: pick)
                #endif
            }
        }
    }

    private var receive: some View {
        NavigationStack {
            during { ReceiveView(status: $0, scan: scan, link: { linking = true }).navigationTitle(t("Receive")) }
        }
    }

    /// Only one transfer runs at a time, so it takes the place of both pages.
    @ViewBuilder
    private func during(@ViewBuilder page: (Status) -> some View) -> some View {
        if let status = model.status {
            if status.progress.busy {
                TransferView(progress: status.progress, code: status.code, speed: model.speed)
                    .navigationTitle(status.progress.sending ? t("Sending") : t("Receiving")).smallTitle()
            } else {
                page(status).largeTitle()
                    #if os(macOS)
                    // The page has a large one.
                    .toolbar(removing: .title)
                    #endif
            }
        } else {
            DotArch(pitch: 3).frame(width: 96).frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    #if os(iOS)
    private func loadPhotos() async {
        guard !photos.isEmpty else { return }
        loadingPhotos = true
        defer { loadingPhotos = false; photos = [] }
        do {
            var urls: [URL] = []
            for photo in photos {
                if let file = try await photo.loadTransferable(type: PickedFile.self) { urls.append(file.url) }
            }
            model.choose(urls, for: device)
        } catch { model.error = error.localizedDescription }
    }
    #endif
}

#if os(iOS)
private extension View {
    /// Above the tab bar, like what is playing in Music.
    @ViewBuilder func transferBar(_ progress: Progress?, show: @escaping () -> Void) -> some View {
        if #available(iOS 26.1, *) {
            tabViewBottomAccessory(isEnabled: progress != nil) {
                if let progress { Button(action: show) { TransferBar(progress: progress) }.buttonStyle(.plain) }
            }
        } else { self }
    }
}

/// Photos hands over a file that disappears afterwards, so keep a copy.
struct PickedFile: Transferable {
    let url: URL

    static var transferRepresentation: some TransferRepresentation {
        FileRepresentation(importedContentType: .item) { Self(url: try keep($0.file)) }
    }
}
#endif

