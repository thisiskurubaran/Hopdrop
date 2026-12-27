import SwiftUI

extension View {
    func addressAlert(isPresented: Binding<Bool>) -> some View { modifier(AddressAlert(asking: isPresented)) }
}

private struct AddressAlert: ViewModifier {
    @ObservedObject var model = Model.shared
    @Binding var asking: Bool
    @AppStorage("address") private var address = ""

    func body(content: Content) -> some View {
        content.alert(t("Enter an Address"), isPresented: $asking) {
            TextField("192.168.1.20", text: $address)
                #if os(iOS)
                .textInputAutocapitalization(.never).keyboardType(.numbersAndPunctuation)
                #endif
                .autocorrectionDisabled()
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Find")) { find() }
        } message: {
            Text(t("For a device on this network that doesn’t show up. Hopdrop must be open on it. You can type just the last number."))
        }
    }

    private func find() {
        guard !address.isEmpty else { return }
        Task {
            // An error alert would be lost while this one is still closing.
            try? await Task.sleep(for: .milliseconds(700))
            model.find(address)
        }
    }
}

/// A device on the home screen. Picking the device first saves a step.
struct DeviceMenu: View {
    @ObservedObject var model = Model.shared
    let device: Device
    let pick: (Kind) -> Void
    @State private var renaming = false
    @State private var name = ""

    var body: some View {
        let favorite = model.status?.favorites.contains { $0.id == device.id } == true
        Menu {
            ForEach(Kind.allCases) { kind in
                Button { pick(kind) } label: { Label(kind.action, systemImage: kind.icon) }
            }
            Divider()
            if favorite {
                Button { name = device.name; renaming = true } label: { Label(t("Rename…"), systemImage: "pencil") }
                Button { model.setFavorite(device, false) } label: {
                    Label(t("Remove from Favorites"), systemImage: "star.slash")
                }
            } else {
                Button { model.setFavorite(device, true) } label: { Label(t("Add to Favorites"), systemImage: "star") }
            }
        } label: {
            DeviceCard(device: device, favorite: favorite)
        }
        .menuIndicator(.hidden)
        .buttonStyle(Press())
        .dropDestination(for: URL.self) { urls, _ in
            model.choose(urls, for: device)
            return true
        }
        .alert(t("Rename Favorite"), isPresented: $renaming) {
            TextField(t("Name"), text: $name)
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Save")) { if !name.isEmpty { model.setFavorite(device, true, name: name) } }
        }
    }
}

/// How to share or receive through a web page.
struct LinkSheet: View {
    @ObservedObject var model = Model.shared
    var receiving = false
    @Environment(\.dismiss) private var dismiss
    @AppStorage("linkPin") private var pin = true
    @AppStorage("linkOwnPin") private var ownPin = ""
    @AppStorage("linkAsk") private var ask = false
    @AppStorage("linkSecure") private var secure = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Toggle(isOn: $pin) { SettingLabel(title: t("Require a PIN"), icon: "lock.fill") }
                    if pin {
                        TextField(t("PIN"), text: $ownPin, prompt: Text(t("Chosen for you")))
                            .autocorrectionDisabled()
                            #if os(iOS)
                            .textInputAutocapitalization(.never)
                            #endif
                            .accessibilityLabel(t("Your own PIN"))
                    }
                    Toggle(isOn: $ask) { SettingLabel(title: t("Ask me about each visitor"), icon: "person.fill.questionmark") }
                } header: {
                    Text(receiving
                        ? t("Anyone with the link can send files and text to this device from a browser, without the app.")
                        : t("Anyone with the link can download this in a browser, without the app."))
                        .font(.subheadline).foregroundStyle(Color.secondary).textCase(nil)
                } footer: {
                    if tooShort { Text(t("A PIN needs 4 to 32 characters.")).foregroundStyle(Color.secondary) }
                }
                Section {
                    Toggle(isOn: $secure) { SettingLabel(title: t("Encrypt"), icon: "checkmark.shield.fill") }
                } footer: {
                    Text(secure
                        ? t("Browsers show a warning first, because they don’t know this device’s certificate. The link works on this network only.")
                        : t("Without encryption, others on the network could read along. The link works on this network only."))
                        .foregroundStyle(Color.secondary)
                }
            }
            .formStyle(.grouped)
            .onCanvas()
            .navigationTitle(receiving ? t("Receive Through a Link") : t("Share a Web Link"))
            .smallTitle()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { CancelButton { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(receiving ? t("Open Link") : t("Share")) { open() }.disabled(tooShort)
                }
            }
        }
        #if os(macOS)
        .frame(width: 420, height: 360)
        #else
        .presentationDetents([.large])
        #endif
    }

    private var tooShort: Bool {
        let length = ownPin.trimmingCharacters(in: .whitespaces).count
        return pin && length > 0 && !(4...32).contains(length)
    }

    private func open() {
        dismiss()
        let choices = LinkChoices(pin: pin ? ownPin : nil, ask: ask, https: secure)
        if receiving { model.openInbox(choices) } else { model.deliver(to: "link", link: choices) }
    }
}
