import SwiftUI

/// Choose what to send and whom to send it to, in either order.
struct SendView: View {
    @ObservedObject var model = Model.shared
    let status: Status
    let loadingPhotos: Bool
    let pick: (Kind, Device?) -> Void
    /// The chosen devices, while sending to several.
    @State private var several: Set<String>?
    @State private var sharing = false
    @State private var asking = false
    @AppStorage(Appearance.animationsKey) private var animations = true

    private var outbox: Outbox? { model.outbox }
    private var alone: Bool { status.favorites.isEmpty && status.others.isEmpty }

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 28) {
                PageTitle(outbox == nil ? t("Send") : t("Send To"))
                if let outbox { chosen(outbox) } else {
                    if let result = model.result, result.sending { ResultCard(progress: result) }
                    VStack(spacing: 12) {
                        Space(height: alone ? 180 : 116, searching: alone).bleed()
                        kinds
                    }
                }
                devices
                if outbox != nil && several == nil { others }
            }
            .page()
        }
        .refreshable { model.rescan() }
        .background(Theme.canvas, ignoresSafeAreaEdges: .all)
        .navigationTitle(outbox == nil ? t("Send") : t("Send To"))
        .toolbar { buttons }
        .safeAreaInset(edge: .bottom) {
            if let several, outbox != nil {
                Button { model.deliver(to: several) } label: {
                    Text(several.isEmpty ? t("Choose Devices") : several.count == 1 ? t("Send to 1 Device") : t("Send to {0} Devices", several.count))
                }
                .buttonStyle(Pill()).disabled(several.isEmpty)
                .frame(maxWidth: 420)
                .padding(.horizontal, 20).padding(.vertical, 12)
            }
        }
        .sheet(isPresented: $sharing) { LinkSheet() }
        .addressAlert(isPresented: $asking)
        .onChange(of: outbox == nil) { several = nil }
        .animation(animations ? .snappy : nil, value: several)
        .animation(animations ? .snappy : nil, value: status.nearby)
        .sensoryFeedback(.selection, trigger: several)
    }

    @ToolbarContentBuilder
    private var buttons: some ToolbarContent {
        if outbox != nil {
            ToolbarItem(placement: .cancellationAction) { CancelButton { model.outbox = nil } }
            ToolbarItem(placement: .primaryAction) {
                Button(several == nil ? t("Select") : t("Done")) { several = several == nil ? [] : nil }
                    .help(t("Send to several devices at once"))
            }
        } else {
            ToolbarItem(placement: .primaryAction) {
                Button { model.rescan() } label: { Label(t("Search Again"), systemImage: "arrow.clockwise") }
                    .help(t("Search again")).disabled(status.scanning)
            }
        }
    }

    /// What to send, in one frame with thin lines between.
    private var kinds: some View {
        VStack(spacing: 10) {
            HStack(spacing: 0) {
                ForEach(Array(Kind.allCases.enumerated()), id: \.element) { index, kind in
                    if index > 0 { Rectangle().fill(Theme.line).frame(width: 1) }
                    Button { pick(kind, nil) } label: {
                        VStack(spacing: 6) {
                            let busy = kind.rawValue == "photos" && loadingPhotos
                            DotIcon(kind: kind, warm: index % 2 == 1)
                                .opacity(busy ? 0.3 : 1).overlay { if busy { ProgressView() } }
                            Text(kind.title).type(.label).foregroundStyle(Theme.text)
                                .lineLimit(1).minimumScaleFactor(0.7)
                        }
                        .padding(.vertical, 14).padding(.horizontal, 4)
                        .frame(maxWidth: .infinity).contentShape(Rectangle())
                    }
                    .buttonStyle(Press())
                    .accessibilityLabel(kind.title)
                }
            }
            .fixedSize(horizontal: false, vertical: true)
            .surface()
            #if os(macOS)
            Text(t("Drop files or folders here")).type(.detail).foregroundStyle(Theme.second)
            #endif
        }
    }

    @ViewBuilder
    private var devices: some View {
        let near = status.favorites.map { ($0, true) } + status.others.map { ($0, false) }
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 8) {
                Heading(!near.isEmpty ? t("Nearby") : status.address.isEmpty ? t("Not connected") : t("Looking for devices"))
                if status.scanning { ProgressView().controlSize(.small) }
            }
            if near.isEmpty { searching }
            grid {
                ForEach(near, id: \.0.id) { spot($0.0, favorite: $0.1) }
                if !near.isEmpty { addressCard }
            }
        }
        if !status.elsewhere.isEmpty {
            VStack(alignment: .leading, spacing: 14) {
                Heading(t("Paired"))
                grid { ForEach(status.elsewhere) { spot($0, favorite: false) } }
            }
        }
    }

    private func grid(@ViewBuilder _ content: () -> some View) -> some View {
        LazyVGrid(columns: [GridItem(.adaptive(minimum: 150, maximum: 260), spacing: 12)], spacing: 12, content: content)
    }

    @ViewBuilder
    private func spot(_ device: Device, favorite: Bool) -> some View {
        if outbox == nil {
            DeviceMenu(device: device) { pick($0, device) }
        } else {
            Button { tap(device) } label: { DeviceCard(device: device, favorite: favorite, chosen: several.map { $0.contains(device.id) }) }
                .buttonStyle(Press())
        }
    }

    private func tap(_ device: Device) {
        guard several != nil else { return model.deliver(to: device.id) }
        if several?.remove(device.id) == nil { several?.insert(device.id) }
    }

    /// Where the next device would be.
    private var addressCard: some View {
        Button { asking = true } label: {
            VStack(spacing: 10) {
                Image(systemName: "plus").font(.title2)
                Text(t("Enter an Address…")).type(.label).multilineTextAlignment(.center)
            }
            .foregroundStyle(Theme.second)
            .padding(12)
            .frame(maxWidth: .infinity, minHeight: DeviceCard.height, maxHeight: .infinity)
            .overlay {
                RoundedRectangle(cornerRadius: Theme.corner)
                    .strokeBorder(Theme.line, style: StrokeStyle(lineWidth: 1, dash: [3, 4]))
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(Press())
    }

    private var searching: some View {
        VStack(alignment: .leading, spacing: 16) {
            if outbox != nil { Space(height: 200, searching: true).bleed() }
            VStack(alignment: .leading, spacing: 3) {
                OwnName(status: status)
                Text(status.address.isEmpty ? t("Connect to Wi-Fi to find devices nearby.") : t("Open Hopdrop on the other device."))
                    .type(.body).foregroundStyle(Theme.second)
            }
            Button(t("Enter an Address…")) { asking = true }.buttonStyle(Pill(look: .soft, small: true))
        }
    }

    private func chosen(_ outbox: Outbox) -> some View {
        Rows {
            ForEach(outbox.items.prefix(4)) { item in
                HStack {
                    SymbolLabel(title: item.name, detail: item.size.map(human) ?? (item.url == nil ? t("Text") : t("Folder")), icon: item.icon, file: item.url)
                    Button { model.remove(item) } label: { Label(t("Remove {0}", item.name), systemImage: "xmark") }
                        .labelStyle(.iconOnly).buttonStyle(.borderless).font(.title3)
                        .foregroundStyle(Theme.second)
                }
            }
            HStack {
                Menu {
                    ForEach(Kind.allCases) { kind in
                        Button { pick(kind, nil) } label: { Label(kind.title, systemImage: kind.icon) }
                    }
                } label: { Label(t("Add More"), systemImage: "plus").type(.row) }
                #if os(macOS)
                .menuStyle(.borderlessButton).fixedSize()
                #endif
                Spacer()
                if outbox.items.count > 1 {
                    Text(t("{0} items", outbox.items.count) + (outbox.size > 0 ? " · " + human(outbox.size) : ""))
                        .type(.detail).foregroundStyle(Theme.second)
                }
            }
        }
    }

    private var others: some View {
        VStack(alignment: .leading, spacing: 14) {
            Heading(t("Someone else"))
            Rows {
                Button { model.deliver(to: "code") } label: {
                    SymbolLabel(title: t("Show a Code"), detail: t("Scan it with Hopdrop on any network"), icon: "qrcode", go: true)
                }
                Button { sharing = true } label: {
                    SymbolLabel(title: t("Share a Web Link…"), detail: t("Opens in a browser, without the app"), icon: "globe", look: .warm, go: true)
                }
            }
        }
    }
}

/// A device, what it looks like, and what a tap does.
struct DeviceCard: View {
    let device: Device
    var favorite = false
    /// Whether it is chosen, while choosing several.
    var chosen: Bool?
    #if os(iOS)
    static let height = 176.0
    #else
    static let height = 160.0
    #endif

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .top) {
                DeviceArt(icon: device.icon, size: 70)
                Spacer(minLength: 0)
                if favorite { Image(systemName: "star.fill").font(.footnote).foregroundStyle(Theme.warm) }
            }
            .padding(.bottom, 12)
            Text(device.name).type(.row).foregroundStyle(Theme.text)
                .lineLimit(2).multilineTextAlignment(.leading)
            // Not twice the same, such as "iPhone 16" for a device with that name.
            if !device.model.isEmpty && !device.name.localizedCaseInsensitiveContains(device.model) {
                Text(device.model).type(.detail).foregroundStyle(Theme.second).lineLimit(1).padding(.top, 1)
            }
            Spacer(minLength: 10)
            Group {
                if let chosen {
                    Image(systemName: chosen ? "checkmark.square.fill" : "square").font(.title3)
                        .foregroundStyle(chosen ? Theme.accent : Theme.outline)
                        .contentTransition(.symbolEffect(.replace))
                } else {
                    HStack(spacing: 6) {
                        Text(t("Send")).type(.label)
                        Image(systemName: "arrow.up.forward").font(.footnote.weight(.semibold))
                    }
                    .foregroundStyle(Theme.accent)
                }
            }
            .frame(minHeight: 24)
        }
        .padding(14)
        .frame(maxWidth: .infinity, minHeight: Self.height, maxHeight: .infinity, alignment: .topLeading)
        .surface()
        .overlay {
            if chosen == true { RoundedRectangle(cornerRadius: Theme.corner).strokeBorder(Theme.accent, lineWidth: 2) }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(device.name)
        .accessibilityValue(favorite ? t("Favorite") : "")
        .accessibilityAddTraits(chosen == true ? .isSelected : [])
    }
}
