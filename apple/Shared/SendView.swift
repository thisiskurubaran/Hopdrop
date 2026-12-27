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

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 28) {
                if let outbox { chosen(outbox) } else {
                    if let result = model.result, result.sending { ResultCard(progress: result) }
                    kinds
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

    /// What to send, all in one row.
    private var kinds: some View {
        VStack(spacing: 14) {
            HStack(alignment: .top, spacing: 4) {
                ForEach(Array(Kind.allCases.enumerated()), id: \.element) { index, kind in
                    Button { pick(kind, nil) } label: {
                        VStack(spacing: 8) {
                            let busy = kind.rawValue == "photos" && loadingPhotos
                            Chip(kind.icon, look: index % 2 == 0 ? .soft : .warm, size: 58)
                                .opacity(busy ? 0.4 : 1).overlay { if busy { ProgressView() } }
                            Text(kind.title).font(.subheadline.weight(.medium)).foregroundStyle(Color.primary)
                                .lineLimit(1).minimumScaleFactor(0.7)
                        }
                        .frame(maxWidth: .infinity).contentShape(Rectangle())
                    }
                    .buttonStyle(Press())
                    .accessibilityLabel(kind.title)
                }
            }
            #if os(macOS)
            Text(t("Drop files or folders here")).font(.callout).foregroundStyle(.secondary)
            #endif
        }
        .padding(.vertical, 2)
        .card()
    }

    @ViewBuilder
    private var devices: some View {
        let near = status.favorites.map { ($0, true) } + status.others.map { ($0, false) }
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 8) {
                Heading(near.isEmpty ? t("Looking for devices") : t("Nearby"))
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
                Image(systemName: "plus").font(.title2.weight(.medium))
                Text(t("Enter an Address…")).font(.subheadline.weight(.medium)).multilineTextAlignment(.center)
            }
            .foregroundStyle(.secondary)
            .padding(12)
            .frame(maxWidth: .infinity, minHeight: DeviceCard.height)
            .overlay {
                RoundedRectangle(cornerRadius: Theme.corner, style: .continuous)
                    .strokeBorder(.tertiary, style: StrokeStyle(lineWidth: 1.5, dash: [6, 5]))
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(Press())
    }

    private var searching: some View {
        Hero { Beacon(searching: true) } words: {
            VStack(alignment: .leading, spacing: 14) {
                VStack(alignment: .leading, spacing: 3) {
                    OwnName(status: status)
                    Text(t("Open Hopdrop on the other device.")).font(.subheadline).foregroundStyle(.secondary)
                }
                Button(t("Enter an Address…")) { asking = true }.buttonStyle(Pill(look: .soft, small: true))
            }
        }
    }

    private func chosen(_ outbox: Outbox) -> some View {
        VStack(spacing: 12) {
            ForEach(outbox.items.prefix(4)) { item in
                HStack {
                    SymbolLabel(title: item.name, detail: item.size.map(human) ?? (item.url == nil ? t("Text") : t("Folder")), icon: item.icon, file: item.url)
                    Button { model.remove(item) } label: { Label(t("Remove {0}", item.name), systemImage: "xmark.circle.fill") }
                        .labelStyle(.iconOnly).buttonStyle(.borderless).font(.title3)
                        .symbolRenderingMode(.hierarchical).foregroundStyle(.secondary)
                }
            }
            Divider()
            HStack {
                Menu {
                    ForEach(Kind.allCases) { kind in
                        Button { pick(kind, nil) } label: { Label(kind.title, systemImage: kind.icon) }
                    }
                } label: { Label(t("Add More"), systemImage: "plus").font(.subheadline.weight(.semibold)) }
                #if os(macOS)
                .menuStyle(.borderlessButton).fixedSize()
                #endif
                Spacer()
                if outbox.items.count > 1 {
                    Text(t("{0} items", outbox.items.count) + (outbox.size > 0 ? " · " + human(outbox.size) : ""))
                        .font(.subheadline).foregroundStyle(.secondary)
                }
            }
        }
        .card()
    }

    private var others: some View {
        VStack(alignment: .leading, spacing: 14) {
            Heading(t("Someone else"))
            VStack(spacing: 12) {
                Button { model.deliver(to: "code") } label: {
                    SymbolLabel(title: t("Show a Code"), detail: t("Scan it with Hopdrop on any network"), icon: "qrcode", go: true)
                }
                Line()
                Button { sharing = true } label: {
                    SymbolLabel(title: t("Share a Web Link…"), detail: t("Opens in a browser, without the app"), icon: "globe", look: .warm, go: true)
                }
            }
            .buttonStyle(Press())
            .card()
        }
    }
}

/// A device, what it looks like, and what a tap does.
struct DeviceCard: View {
    let device: Device
    var favorite = false
    /// Whether it is chosen, while choosing several.
    var chosen: Bool?
    static let height = 214.0

    var body: some View {
        VStack(spacing: 0) {
            DeviceArt(icon: device.icon, size: 68)
                .frame(maxWidth: .infinity).frame(height: 96)
                .background(Theme.soft.opacity(0.6), in: RoundedRectangle(cornerRadius: Theme.corner - 8, style: .continuous))
                .overlay(alignment: .topTrailing) {
                    if favorite { Image(systemName: "star.fill").font(.footnote).foregroundStyle(Theme.amber).padding(10) }
                }
            Text(device.name).font(.headline).foregroundStyle(Color.primary)
                .lineLimit(2).minimumScaleFactor(0.85).multilineTextAlignment(.center).padding(.top, 12)
            // Not twice the same, such as "iPhone 16" for a device with that name.
            if !device.model.isEmpty && !device.name.localizedCaseInsensitiveContains(device.model) {
                Text(device.model).font(.caption).foregroundStyle(Color.secondary).lineLimit(1).padding(.top, 1)
            }
            Spacer(minLength: 12)
            Group {
                if let chosen {
                    Image(systemName: chosen ? "checkmark.circle.fill" : "circle").font(.title2)
                        .foregroundStyle(chosen ? AnyShapeStyle(Theme.accent) : AnyShapeStyle(.tertiary))
                        .contentTransition(.symbolEffect(.replace))
                } else {
                    Text(t("Send")).font(.subheadline.weight(.semibold)).foregroundStyle(Theme.onBrand)
                        .frame(maxWidth: .infinity, maxHeight: .infinity).background(Theme.brand, in: Capsule())
                }
            }
            .frame(height: 36)
        }
        .padding(8).padding(.bottom, 4)
        .frame(maxWidth: .infinity, minHeight: Self.height, maxHeight: .infinity)
        .surface()
        .overlay {
            if chosen == true { RoundedRectangle(cornerRadius: Theme.corner, style: .continuous).strokeBorder(Theme.accent, lineWidth: 2) }
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(device.name)
        .accessibilityValue(favorite ? t("Favorite") : "")
        .accessibilityAddTraits(chosen == true ? .isSelected : [])
    }
}
