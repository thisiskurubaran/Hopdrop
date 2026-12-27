import SwiftUI

@main
struct HopdropApp: App {
    #if os(macOS)
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        Window("Hopdrop", id: "main") {
            ContentView().frame(minWidth: 620, minHeight: 520)
        }
        .defaultSize(width: 860, height: 680)
        .commands { FileCommands() }

        Settings {
            SettingsView()
        }

        Window(t("Hopdrop Help"), id: "help") { HelpWindow() }
            .defaultSize(width: 640, height: 480)
            // Otherwise it opens with the app.
            .helpWindow()

        // Closing the window keeps receiving; this brings it back.
        MenuBarExtra { MenuItems() } label: { MenuIcon() }
    }
    #else
    var body: some Scene {
        // An iPad shows these in its menu bar, and when holding down the Command key.
        WindowGroup { ContentView() }.commands { FileCommands() }
    }
    #endif
}

/// What the menu bar can ask the window to do.
enum MenuAction: Equatable { case send(Kind), receive, receiveLink, history }

/// Everything in the window is also in the menu bar.
private struct FileCommands: Commands {
    @ObservedObject var model = Model.shared
    #if os(macOS)
    @Environment(\.openWindow) private var openWindow
    #endif

    var body: some Commands {
        CommandGroup(replacing: .newItem) {
            Button(t("Send Files…")) { ask(.send(.files)) }.keyboardShortcut(files).disabled(!ready)
            Button(t("Send Text…")) { ask(.send(.text)) }.keyboardShortcut("t").disabled(!ready)
            Button(t("Send from Clipboard")) { ask(.send(.paste)) }
                .keyboardShortcut("v", modifiers: [.command, .shift]).disabled(!ready)
            Divider()
            Button(t("Receive with a Code…")) { ask(.receive) }.keyboardShortcut("r").disabled(!ready)
            Button(t("Receive Through a Link…")) { ask(.receiveLink) }.keyboardShortcut("l").disabled(!ready)
            Button(t("Search Again")) { model.rescan() }.keyboardShortcut("r", modifiers: [.command, .shift]).disabled(!ready)
            Button(t("Show Received")) { ask(.history) }.keyboardShortcut("y").disabled(!ready)
        }
        #if os(macOS)
        CommandGroup(replacing: .help) {
            Button(t("Hopdrop Help")) { openWindow(id: "help") }.keyboardShortcut("?")
            SwiftUI.Link(t("Privacy policy"), destination: Bridge.privacyPolicy)
        }
        #endif
    }

    #if os(macOS)
    private let files: KeyEquivalent = "o"
    #else
    // iPadOS has its own ⌘O, and leaves out all of these if one is taken.
    private let files: KeyEquivalent = "n"
    #endif

    private var ready: Bool { model.status != nil && !model.busy }

    private func ask(_ action: MenuAction) {
        #if os(macOS)
        openWindow(id: "main")
        #endif
        model.asked = action
    }
}

#if os(macOS)
private extension Scene {
    func helpWindow() -> some Scene {
        if #available(macOS 15, *) { return defaultLaunchBehavior(.suppressed) } else { return self }
    }
}

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { false }

    /// Opened by the system at login, stay in the menu bar. Otherwise show the
    /// window, which the system leaves closed if it was closed the last time.
    func applicationDidFinishLaunching(_ notification: Notification) {
        let event = NSAppleEventManager.shared().currentAppleEvent
        let reason = event?.paramDescriptor(forKeyword: keyAEPropData)?.enumCodeValue
        let atLogin = reason == keyAELaunchedAsLogInItem || ProcessInfo.processInfo.environment["HOPDROP_AT_LOGIN"] != nil
        DispatchQueue.main.async {
            if atLogin { NSApp.windows.filter { $0.canBecomeMain }.forEach { $0.close() } } else { Model.shared.wantsWindow = true }
        }
    }
}

/// Always on screen, so it can show the window when someone wants to send.
private struct MenuIcon: View {
    @ObservedObject var model = Model.shared
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        Image("MenuMark")
            .accessibilityLabel("Hopdrop")
            .onChange(of: model.status?.invite?.id) { _, invite in
                if invite != nil { openWindow(id: "main") }
            }
            .onChange(of: model.wantsWindow, initial: true) {
                if model.wantsWindow { openWindow(id: "main") }
                model.wantsWindow = false
            }
    }
}

private struct MenuItems: View {
    @ObservedObject var model = Model.shared
    @Environment(\.openWindow) private var openWindow

    var body: some View {
        if let invite = model.status?.invite { Text(t("{0} wants to send something", invite.peer)) }
        Button(t("Open Hopdrop")) {
            openWindow(id: "main")
            NSApp.activate()
        }
        SettingsLink { Text(t("Settings…")) }
        Divider()
        Button(t("Quit Hopdrop")) { NSApp.terminate(nil) }
    }
}
#endif
