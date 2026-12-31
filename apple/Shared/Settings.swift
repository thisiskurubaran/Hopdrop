import SwiftUI

#if os(macOS)
import ServiceManagement
#endif

#if os(iOS)
struct SettingsView: View {
    @ObservedObject var model = Model.shared

    var body: some View {
        Choices {
            if let status = model.status {
                Section {
                    page(t("This device")) { DeviceSettings(status: $0) } label: {
                        HStack(spacing: 20) {
                            DeviceArt(icon: status.icon, size: 72)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(status.device).type(.title).foregroundStyle(Theme.text)
                                Text(status.model).type(.detail).foregroundStyle(Theme.second)
                            }
                        }
                        .padding(.vertical, 4)
                    }
                }
                Section {
                    page(t("Receiving")) { ReceivingSettings(status: $0) } label: {
                        SettingLabel(title: t("Receiving"), icon: "arrow.down")
                    }
                    page(t("Appearance")) { _ in AppearanceSettings() } label: {
                        SettingLabel(title: t("Appearance"), icon: "paintpalette", look: .warm)
                    }
                    page(t("Advanced")) { LocalOnlySetting(status: $0); AdvancedSettings() } label: {
                        SettingLabel(title: t("Advanced"), icon: "network")
                    }
                    page(t("Paired devices")) { PairedDevices(status: $0) } label: {
                        SettingLabel(title: t("Paired devices"), icon: "link", look: .warm)
                    }
                }
                HelpRows()
                Section {
                    NavigationLink { AboutPage() } label: { SettingLabel(title: "Hopdrop", detail: About.version, icon: "info.circle") }
                    OutsideRow(title: t("Report a problem"), icon: "exclamationmark.triangle", look: .warm, to: Bridge.site + "support/")
                } header: { SectionTitle(t("About")) }
            }
        }
        .navigationTitle(t("Settings"))
    }

    private func page(_ title: String, @ViewBuilder content: @escaping (Status) -> some View, @ViewBuilder label: () -> some View) -> some View {
        NavigationLink { SettingsPage(title: title, content: content) } label: { label() }
    }
}

/// Follows the status by itself, because it is pushed onto the others.
private struct SettingsPage<Content: View>: View {
    @ObservedObject var model = Model.shared
    let title: String
    @ViewBuilder let content: (Status) -> Content

    var body: some View {
        Choices { if let status = model.status { content(status) } }
            .navigationTitle(title).smallTitle()
    }
}

private struct HelpRows: View {
    @State private var pages: [HelpPage] = []

    var body: some View {
        Section {
            ForEach(pages) { page in
                NavigationLink {
                    HelpText(page: page).navigationTitle(page.title).navigationBarTitleDisplayMode(.inline)
                } label: { Text(page.title) }
            }
        } header: { SectionTitle(t("Help")) }
        .task(id: Words.shared.code) { pages = await Model.shared.load(Bridge.help) }
    }
}
#else
struct SettingsView: View {
    @ObservedObject var model = Model.shared

    var body: some View {
        TabView {
            tab(t("General"), "gearshape") { SystemSettings(); DeviceSettings(status: $0); AppearanceSettings() }
            tab(t("Receiving"), "arrow.down.circle") { ReceivingSettings(status: $0) }
            tab(t("Devices"), "laptopcomputer.and.iphone") { PairedDevices(status: $0) }
            tab(t("Advanced"), "network") { LocalOnlySetting(status: $0); AdvancedSettings() }
            AboutPage().tabItem { Label(t("About"), systemImage: "info.circle") }
        }
        .frame(width: 500, height: 470)
        // The window's own alert would open behind this one.
        .alert(t("Something went wrong"), isPresented: Binding(
            get: { model.error != nil }, set: { if !$0 { model.error = nil } })) {
            Button(t("OK")) {}
        } message: { Text(model.error ?? "") }
        .colored()
        .speaking()
    }

    private func tab(_ title: String, _ icon: String, @ViewBuilder content: @escaping (Status) -> some View) -> some View {
        Choices { if let status = model.status { content(status) } }
            .tabItem { Label(title, systemImage: icon) }
    }
}

/// Asks the system each time, because these can be changed there too.
private struct SystemSettings: View {
    @State private var on = SMAppService.mainApp.status == .enabled
    #if !STORE
    @State private var shares = false
    #endif

    var body: some View {
        Section {
            Toggle(isOn: Binding(get: { on }, set: change)) {
                SettingLabel(title: t("Open at login"), detail: t("Waits in the menu bar, ready to receive."), icon: "power")
            }
            #if STORE
            // Apps from the App Store may not switch this themselves.
            OutsideRow(title: t("Show in the share menu"), detail: t("For sending from other apps."), icon: "square.and.arrow.up",
                       to: "x-apple.systempreferences:com.apple.ExtensionsPreferences?extensionPointIdentifier=com.apple.share-services")
            #else
            Toggle(isOn: Binding(get: { shares }, set: offer)) {
                SettingLabel(title: t("Show in the share menu"), detail: t("For sending from other apps."), icon: "square.and.arrow.up")
            }
            #endif
        }
        .task { refresh() }
        .onReceive(NotificationCenter.default.publisher(for: NSApplication.didBecomeActiveNotification)) { _ in refresh() }
    }

    private func refresh() {
        on = SMAppService.mainApp.status == .enabled
        #if !STORE
        Task { shares = await ShareMenu.isOn }
        #endif
    }

    #if !STORE
    private func offer(_ wanted: Bool) {
        shares = wanted
        Task {
            await ShareMenu.set(wanted)
            refresh()
        }
    }
    #endif

    private func change(_ wanted: Bool) {
        do {
            if wanted { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() }
        } catch { if SMAppService.mainApp.status != .requiresApproval { Model.shared.error = error.localizedDescription } }
        // The user turned it off in the system's settings, and must allow it there.
        if wanted && SMAppService.mainApp.status == .requiresApproval { SMAppService.openSystemSettingsLoginItems() }
        refresh()
    }
}

#if !STORE
/// The system leaves new extensions out of the share menu until the user adds them.
private enum ShareMenu {
    private static let id = (Bundle.main.bundleIdentifier ?? "") + ".share"

    static var isOn: Bool { get async { await run(["-m", "-i", id]).hasPrefix("+") } }

    static func set(_ on: Bool) async { _ = await run(["-e", on ? "use" : "ignore", "-i", id]) }

    private static func run(_ arguments: [String]) async -> String {
        await Task.detached {
            let (tool, output) = (Process(), Pipe())
            tool.executableURL = URL(filePath: "/usr/bin/pluginkit")
            tool.arguments = arguments
            tool.standardOutput = output
            guard (try? tool.run()) != nil else { return "" }
            return String(decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        }.value
    }
}
#endif

struct HelpWindow: View {
    @State private var pages: [HelpPage] = []
    @State private var chosen: HelpPage?

    var body: some View {
        NavigationSplitView {
            List(pages, selection: $chosen) { Text($0.title).tag($0) }.navigationSplitViewColumnWidth(180)
        } detail: {
            if let chosen { HelpText(page: chosen).navigationTitle(chosen.title) }
        }
        .task(id: Words.shared.code) {
            pages = await Model.shared.load(Bridge.help)
            chosen = pages.first { $0.id == chosen?.id } ?? pages.first
        }
        .colored()
        .speaking()
    }
}
#endif

/// A title over some settings.
private struct SectionTitle: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View { Text(text).type(.heading).foregroundStyle(Theme.text).textCase(nil).padding(.bottom, 2) }
}

/// Opens in the browser.
private struct OutsideRow: View {
    let title: String
    var detail: String?
    let icon: String
    var look = Look.soft
    let to: String

    var body: some View {
        SwiftUI.Link(destination: URL(string: to)!) {
            HStack {
                SettingLabel(title: title, detail: detail, icon: icon, look: look)
                Spacer()
                Image(systemName: "arrow.up.forward").font(.footnote.weight(.semibold)).foregroundStyle(Theme.outline)
            }
            .contentShape(Rectangle())
        }
        #if os(macOS)
        .buttonStyle(.plain)
        #endif
    }
}

private enum About {
    static let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""
    static let id = Bundle.main.bundleIdentifier ?? ""
}

/// What Hopdrop is, which one this is, and where it comes from.
private struct AboutPage: View {
    @State private var copied = false

    var body: some View {
        Choices {
            Section {
                VStack(alignment: .leading, spacing: 8) {
                    Space(height: 170)
                    Text(verbatim: "Hopdrop").type(.large).foregroundStyle(Theme.text)
                    Text(t("Sends files, folders, photos and text between your devices. Free, open source, and no account."))
                        .type(.body).foregroundStyle(Theme.second)
                }
            }
            Section {
                SettingLabel(title: t("Version"), detail: About.version, icon: "info.circle")
                Button { copy(About.id); copied = true } label: {
                    HStack {
                        SettingLabel(title: t("Package name"), detail: About.id, icon: "shippingbox", look: .warm)
                        Spacer()
                        Text(copied ? t("Copied") : t("Copy")).type(.label).foregroundStyle(Theme.accent)
                    }
                    .contentShape(Rectangle())
                }
                #if os(macOS)
                .buttonStyle(.plain)
                #endif
            }
            Section {
                OutsideRow(title: t("Source code"), icon: "chevron.left.forwardslash.chevron.right", to: Bridge.source)
                OutsideRow(title: t("Licenses"), icon: "doc.text", look: .warm, to: Bridge.site + "licenses/")
                OutsideRow(title: t("Privacy policy"), icon: "lock", to: Bridge.site + "privacy/")
                OutsideRow(title: t("Terms of use"), icon: "text.alignleft", look: .warm, to: Bridge.site + "terms/")
                #if os(macOS)
                OutsideRow(title: t("Report a problem"), icon: "exclamationmark.triangle", to: Bridge.site + "support/")
                #endif
            }
        }
        #if os(iOS)
        .navigationTitle(t("About")).smallTitle()
        #endif
    }
}

struct HelpText: View {
    let page: HelpPage

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 24) {
                ForEach(page.sections, id: \.self) { part in
                    VStack(alignment: .leading, spacing: 6) {
                        Text(part.title).type(.heading).foregroundStyle(Theme.text).accessibilityAddTraits(.isHeader)
                        Text(part.text).type(.body).foregroundStyle(Theme.second)
                    }
                }
            }
            .textSelection(.enabled)
            .frame(maxWidth: 640, alignment: .leading)
            .padding(24)
            .frame(maxWidth: .infinity)
        }
        .background(Theme.canvas, ignoresSafeAreaEdges: .all)
    }
}

/// A value that is changed in a small dialog.
private struct EditRow: View {
    let title: String
    let value: String
    var hint = ""
    /// What the text field begins with.
    let text: String
    var numbers = false
    let save: (String) -> Void
    @State private var editing = false
    @State private var draft = ""

    var body: some View {
        Group {
            #if os(iOS)
            Button { edit() } label: {
                LabeledContent {
                    Text(value).foregroundStyle(.tint)
                } label: { Text(title).foregroundStyle(Theme.text) }
            }
            #else
            LabeledContent(title) { Button(value) { edit() }.accessibilityLabel("\(title), \(value)") }
            #endif
        }
        .alert(title, isPresented: $editing) {
            TextField(title, text: $draft).autocorrectionDisabled()
                #if os(iOS)
                .keyboardType(numbers ? .numberPad : .default)
                #endif
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Save")) { save(draft) }
        } message: { if !hint.isEmpty { Text(hint) } }
    }

    private func edit() {
        draft = text
        editing = true
    }
}

private struct DeviceSettings: View {
    @ObservedObject var model = Model.shared
    let status: Status

    var body: some View {
        Section {
            EditRow(title: t("Name"), value: status.device, hint: t("Leave it empty for the usual name."), text: status.device) { model.set("name", $0) }
            Picker(t("Type"), selection: Binding(get: { status.kind }, set: { model.set("kind", $0) })) {
                Text(t("Phone")).tag("phone")
                Text(t("Tablet")).tag("tablet")
                Text(t("Laptop")).tag("laptop")
                Text(t("Desktop")).tag("desktop")
            }
            EditRow(title: t("Model"), value: status.model, hint: t("Leave it empty for the usual one."), text: status.model) { model.set("model", $0) }
            LabeledContent(t("Address")) {
                Text(status.address.isEmpty ? t("Not connected") : status.address).textSelection(.enabled)
            }
            if let number = status.address.split(separator: ".").last { LabeledContent(t("Number"), value: "#\(number)") }
        } footer: {
            Text(t("If another device can’t find this one, enter the address or just the number there."))
                .type(.note).foregroundStyle(Theme.second)
        }
    }
}

private struct ReceivingSettings: View {
    @ObservedObject var model = Model.shared
    let status: Status
    @AppStorage(Model.closeKey) private var closes = false
    @State private var pickingFolder = false
    #if os(iOS)
    @AppStorage(Model.galleryKey) private var gallery = true
    #endif

    var body: some View {
        Section {
            Toggle(isOn: Binding(get: { !status.hidden }, set: { model.set("hidden", !$0) })) {
                SettingLabel(title: t("Receiving"), detail: t("Others can find this device and send to it."), icon: "dot.radiowaves.left.and.right")
            }
            if !status.hidden {
                Toggle(isOn: Binding(get: { status.auto_accept }, set: { model.setAutoAccept($0) })) {
                    SettingLabel(title: t("Accept from known devices"),
                                 detail: t("Paired devices and favorites can send without asking."), icon: "checkmark.shield")
                }
                Toggle(isOn: Binding(get: { status.accept_all }, set: { model.set("accept_all", $0) })) {
                    SettingLabel(title: t("Accept from everyone"),
                                 detail: t("Anyone on your network can send without asking."), icon: "person.2")
                }
                Toggle(isOn: Binding(get: { status.pin != nil }, set: { model.set("pin", $0 ? "" : nil) })) {
                    SettingLabel(title: t("Ask new devices for a PIN"), detail: t("Known devices don’t need it."), icon: "lock")
                }
                if let pin = status.pin {
                    EditRow(title: t("PIN"), value: pin, hint: t("4 to 32 characters. Leave it empty for a new one."), text: pin) { model.set("pin", $0) }
                }
            }
        }
        Section {
            #if os(macOS)
            LabeledContent {
                Button("\(status.folderName)…") { pickingFolder = true }
            } label: { SettingLabel(title: t("Save to"), icon: "folder") }
            #else
            Button { pickingFolder = true } label: {
                LabeledContent {
                    Text(status.folderName).foregroundStyle(.tint)
                } label: { SettingLabel(title: t("Save to"), icon: "folder") }
            }
            #endif
            if status.own_folder {
                Button(t("Save to {0} Again", Model.folderName)) { model.setFolder(nil) }
            }
            #if os(iOS)
            Toggle(isOn: $gallery) {
                SettingLabel(title: t("Save to Photos"),
                             detail: t("Pictures and videos go to Photos instead of the folder."), icon: "photo")
            }
            #endif
            Toggle(isOn: Binding(get: { status.keep_history }, set: { model.setKeepHistory($0) })) {
                SettingLabel(title: t("Keep a list of what you receive"), icon: "clock")
            }
            Toggle(isOn: $closes) {
                SettingLabel(title: t("Close results by themselves"),
                             detail: t("After a few seconds. Text stays until you close it."), icon: "checkmark.circle")
            }
        } header: { SectionTitle(t("Received files")) }
        .fileImporter(isPresented: $pickingFolder, allowedContentTypes: [.folder]) { result in
            switch result {
            case .success(let url): model.setFolder(url)
            case .failure(let error): model.error = error.localizedDescription
            }
        }
    }
}

private struct AppearanceSettings: View {
    @AppStorage(Appearance.themeKey) private var theme = Appearance.standard
    @AppStorage(Appearance.animationsKey) private var animations = true

    var body: some View {
        Section {
            LanguagePicker()
            Picker(t("Theme"), selection: $theme) {
                Text(t("System")).tag("system")
                Text(t("Light")).tag("light")
                Text(t("Dark")).tag("dark")
            }
            .onChange(of: theme) { Appearance.apply() }
            ColorRow()
            Toggle(t("Animations"), isOn: $animations)
        }
    }
}

private struct LocalOnlySetting: View {
    @ObservedObject var model = Model.shared
    let status: Status

    var body: some View {
        Section {
            Toggle(isOn: Binding(get: { status.local_only }, set: { model.setLocalOnly($0) })) {
                SettingLabel(title: t("Local network only"), icon: "wifi")
            }
        } footer: {
            Text(t("Hopdrop contacts no outside server, so devices on other networks can’t be reached. Changing this stops a running transfer."))
                .type(.note).foregroundStyle(Theme.second)
        }
    }
}

private struct AdvancedSettings: View {
    @ObservedObject var model = Model.shared
    @State private var networks: [NetworkCard] = []

    var body: some View {
        if let status = model.status {
            Section {
                EditRow(title: t("Port"), value: status.own_port.map { "\($0)" } ?? t("Automatic"),
                        hint: t("From 1024 to 65535. Leave it empty to let the system choose."),
                        text: status.own_port.map { "\($0)" } ?? "", numbers: true) {
                    // Text that is no number is refused, with an explanation.
                    model.set("port", $0.isEmpty ? nil : Int($0) ?? 0)
                }
                if let port = status.port, port != status.own_port {
                    LabeledContent(t("Port in use"), value: "\(port)")
                }
            } footer: {
                Text(t("For direct connections and web links. Useful behind a firewall. Changing this stops a running transfer."))
                    .type(.note).foregroundStyle(Theme.second)
            }
            Section {
                Picker(t("Network"), selection: Binding(get: { status.network ?? "" }, set: { model.set("network", $0) })) {
                    Text(t("Automatic")).tag("")
                    ForEach(networks) { Text("\($0.name) (\($0.ip))").tag($0.id) }
                    if let chosen = status.network, !networks.contains(where: { $0.id == chosen }) {
                        Text(t("{0} (not connected)", chosen)).tag(chosen)
                    }
                }
                Picker(t("Search time"), selection: Binding(get: { status.search_ms }, set: { model.set("search_ms", $0) })) {
                    ForEach([400, 800, 2000, 5000], id: \.self) { Text(Duration.milliseconds($0), format: .units(allowed: [.seconds], width: .wide, fractionalPart: .show(length: $0 % 1000 == 0 ? 0 : 1))).tag($0) }
                }
            } footer: {
                Text(t("Where web links open and Hopdrop searches, and how long each device may take to answer."))
                    .type(.note).foregroundStyle(Theme.second)
            }
            .task { networks = await model.load(Bridge.networks) }
            Section {
                Button(t("Restart the Connection")) { model.restart() }
            } footer: {
                Text(t("Can help when devices don’t find each other. Stops a running transfer.")).type(.note).foregroundStyle(Theme.second)
            }
        }
    }
}

private struct PairedDevices: View {
    @ObservedObject var model = Model.shared
    let status: Status
    @State private var forgetting: Device?

    var body: some View {
        Section {
            if status.paired.isEmpty {
                Text(t("None yet. Devices pair when one scans the other’s code.")).foregroundStyle(.secondary)
            }
            ForEach(status.paired) { device in
                HStack {
                    Text(device.name)
                    Spacer()
                    Button(t("Remove…"), role: .destructive) { forgetting = device }
                        .buttonStyle(.borderless)
                        .accessibilityLabel(t("Remove {0}", device.name))
                }
            }
        }
        .confirmationDialog(t("Remove {0}?", forgetting?.name ?? ""), isPresented: Binding(
            get: { forgetting != nil }, set: { if !$0 { forgetting = nil } }), titleVisibility: .visible) {
            Button(t("Remove"), role: .destructive) { if let forgetting { model.forget(forgetting) } }
        } message: { Text(t("You’ll need a new code to pair again.")) }
    }
}
