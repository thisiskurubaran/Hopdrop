import SwiftUI

/// Whether others can send to this device, other ways to receive, and what came.
struct ReceiveView: View {
    @ObservedObject var model = Model.shared
    let status: Status
    let scan: () -> Void
    let link: () -> Void
    @AppStorage(Appearance.animationsKey) private var animations = true

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 28) {
                if let result = model.result, !result.sending { ResultCard(progress: result) }
                identity
                VStack(spacing: 12) {
                    Button(action: scan) { SymbolLabel(title: t("Receive with a Code…"), icon: "qrcode.viewfinder", go: true) }
                    Line()
                    Button(action: link) { SymbolLabel(title: t("Receive Through a Link…"), icon: "globe", look: .warm, go: true) }
                }
                .buttonStyle(Press())
                .card()
                HistoryList()
            }
            .page()
        }
        .background(Theme.canvas, ignoresSafeAreaEdges: .all)
        .animation(animations ? .snappy : nil, value: status.hidden)
        .sensoryFeedback(.selection, trigger: status.hidden)
    }

    /// Who this device is to others, and whether they can see it.
    private var identity: some View {
        VStack(alignment: .leading, spacing: 10) {
            Hero { Beacon(on: !status.hidden) } words: {
                HStack(spacing: 12) {
                    VStack(alignment: .leading, spacing: 3) {
                        OwnName(status: status)
                        HStack(spacing: 6) {
                            Circle().fill(status.hidden ? Color.secondary : .green).frame(width: 8, height: 8)
                            Text(status.hidden ? t("Receiving is off") : t("Visible to nearby devices"))
                        }
                        .font(.subheadline).foregroundStyle(.secondary)
                    }
                    Spacer(minLength: 0)
                    Toggle(t("Receiving"), isOn: Binding(get: { !status.hidden }, set: { model.set("hidden", !$0) }))
                        .labelsHidden().toggleStyle(.switch)
                }
            }
            if !status.hidden { Text(rule).font(.footnote).foregroundStyle(.secondary).padding(.horizontal, 18) }
        }
    }

    private var rule: String {
        if status.accept_all { return t("Everyone nearby can send to you without asking.") }
        if status.auto_accept { return t("Paired devices and favorites can send to you without asking.") }
        return t("You’re always asked before anything is received.")
    }
}

/// How the last transfer ended.
struct ResultCard: View {
    @ObservedObject var model = Model.shared
    let progress: Progress
    @State private var landed = false

    var body: some View {
        let failed = progress.state == .failed
        let places = Places(progress.saved)
        VStack(alignment: .leading, spacing: 14) {
            HStack(alignment: .top, spacing: 12) {
                Image(systemName: failed ? "exclamationmark.circle.fill" : "checkmark.circle.fill")
                    .font(.system(size: 34)).foregroundStyle(failed ? Color.orange : .green).accessibilityHidden(true)
                    .symbolEffect(.bounce, value: landed)
                    .onAppear { landed = true }
                    .sensoryFeedback(failed ? .error : .success, trigger: landed)
                VStack(alignment: .leading, spacing: 3) {
                    Text(failed ? t("Not finished") : progress.sending ? t("Sent") : t("Received")).font(.headline)
                    Group {
                        Text(failed ? progress.message : progress.text ?? progress.title).textSelection(.enabled)
                        if !failed && !progress.message.isEmpty { Text(t("Not everyone got it. {0}", progress.message)) }
                        #if os(iOS)
                        if !failed, let place = place(places) { Text(place) }
                        #endif
                    }
                    .font(.subheadline).foregroundStyle(.secondary)
                }
                Spacer(minLength: 0)
                Button { model.closeResult() } label: { Label(t("Dismiss"), systemImage: "xmark.circle.fill").font(.title3) }
                    .labelStyle(.iconOnly).buttonStyle(.borderless)
                    .symbolRenderingMode(.hierarchical).foregroundStyle(.secondary)
            }
            Group {
                if let text = progress.text, !failed {
                    CopyButton(title: t("Copy Text"), text: text)
                } else if !places.files.isEmpty && !failed {
                    #if os(macOS)
                    Button(t("Show in Finder")) { NSWorkspace.shared.activateFileViewerSelecting(places.files) }
                    #else
                    ShareLink(items: places.files) { Label(t("Open or Share"), systemImage: "square.and.arrow.up") }
                    #endif
                }
            }
            .buttonStyle(Pill(look: .soft, small: true))
        }
        .card()
        .transition(.move(edge: .top).combined(with: .opacity))
    }

    #if os(iOS)
    private func place(_ places: Places) -> String? {
        guard let status = model.status, !places.files.isEmpty else { return places.inPhotos ? t("Saved in Photos.") : nil }
        if status.own_folder {
            return t(places.inPhotos ? "Saved in {0} and in Photos." : "Saved in {0}.", status.folderName)
        }
        if UIDevice.current.userInterfaceIdiom == .pad {
            return places.inPhotos ? t("Saved in Files, under On My iPad > Hopdrop and in Photos.")
                : t("Saved in Files, under On My iPad > Hopdrop.")
        }
        return places.inPhotos ? t("Saved in Files, under On My iPhone > Hopdrop and in Photos.")
            : t("Saved in Files, under On My iPhone > Hopdrop.")
    }
    #endif
}
