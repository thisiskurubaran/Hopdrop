import CoreImage.CIFilterBuiltins
import SwiftUI

struct TransferView: View {
    @ObservedObject var model = Model.shared
    let progress: Progress
    let code: String
    let speed: Int64

    var body: some View {
        GeometryReader { space in
            ScrollView {
                VStack(spacing: 24) {
                    if progress.state == .waiting && !code.isEmpty { codeView } else { ring; recipients }
                }
                .multilineTextAlignment(.center)
                .padding(24)
                .frame(maxWidth: 420)
                // Centered while it fits, and from the top once it does not.
                .frame(maxWidth: .infinity, minHeight: space.size.height)
            }
            .scrollBounceBehavior(.basedOnSize)
        }
        .safeAreaInset(edge: .bottom) {
            Button(role: .cancel) { model.cancel() } label: { Text(t("Stop")) }
                .buttonStyle(Pill(look: .quiet))
                .keyboardShortcut(.cancelAction)
                .frame(maxWidth: 420)
                .padding(20)
        }
        .background(Theme.canvas, ignoresSafeAreaEdges: .all)
    }

    /// The other device, if it is one we know.
    private var peer: String {
        let all = (model.status?.nearby ?? []) + (model.status?.favorites ?? []) + (model.status?.paired ?? [])
        return all.first { $0.name == progress.peer }?.icon ?? "laptopcomputer"
    }

    @ViewBuilder
    private var codeView: some View {
        let link = code.hasPrefix("http")
        let inbox = model.status?.link?.arrived
        QRCode(text: code)
        VStack(spacing: 6) {
            Text(inbox != nil ? t("Open this link to send to this device") : link ? t("Open this link in a browser") : t("Scan with Hopdrop"))
                .font(.title2.weight(.semibold))
            Text(link ? t("The other device must be on this network.") : t("This also pairs the two devices."))
                .foregroundStyle(.secondary)
        }
        if link {
            Text(code).font(.callout.monospaced()).textSelection(.enabled)
            if model.status?.link?.secure == true {
                Text(t("The browser warns about the certificate first. Continue if the address matches."))
                    .font(.callout).foregroundStyle(.secondary)
            }
        }
        if let pin = model.status?.link?.pin {
            LabeledContent(t("PIN")) { Text(pin).font(.title2.monospaced().bold()).textSelection(.enabled) }
                .fixedSize()
        }
        CopyButton(title: link ? t("Copy Link") : t("Copy Code"), text: code)
            .buttonStyle(Pill(look: .soft, small: true))
        let visitors = model.status?.link?.visitors ?? []
        ForEach(visitors) { visitor in
            // The keys answer the first one, and then the next.
            let first = visitor.id == visitors.first?.id
            VStack(spacing: 12) {
                Text(t("{0} opened the link", visitor.name)).font(.headline)
                HStack(spacing: 12) {
                    Button(t("Don’t Allow")) { model.answer(visitor, accept: false) }.buttonStyle(Pill(look: .quiet))
                        .keyboardShortcut(first ? .refuse : nil).help("⌘⌫")
                    Button(t("Allow")) { model.answer(visitor, accept: true) }.buttonStyle(Pill())
                        .keyboardShortcut(first ? .agree : nil).help("⌘↩")
                }
            }
            .padding().frame(maxWidth: .infinity)
            .surface()
        }
        if let incoming = model.status?.link?.incoming {
            VStack(alignment: .leading, spacing: 8) {
                Text(incoming.title).font(.headline).lineLimit(2)
                ProgressView(value: Double(incoming.bytes), total: Double(max(incoming.size, incoming.bytes, 1)))
                Text(t("{0} of {1}", human(incoming.bytes), human(incoming.size))).font(.callout).monospacedDigit().foregroundStyle(.secondary)
            }
            .multilineTextAlignment(.leading)
            .padding().frame(maxWidth: .infinity, alignment: .leading)
            .surface()
        }
        if let inbox, !inbox.isEmpty { arrivals(inbox) }
    }

    /// What browsers sent so far.
    private func arrivals(_ all: [Link.Arrived]) -> some View {
        VStack(alignment: .leading, spacing: 14) {
            Text(t("Received")).font(.headline)
            ForEach(Array(all.enumerated()), id: \.offset) { _, one in
                HStack(spacing: 12) {
                    Image(systemName: one.text == nil ? "checkmark" : "text.alignleft")
                    VStack(alignment: .leading, spacing: 2) {
                        Text(one.text ?? one.title).lineLimit(3).textSelection(.enabled)
                        Text(one.peer).font(.footnote).foregroundStyle(.secondary)
                    }
                    Spacer()
                    if let text = one.text { CopyButton(title: t("Copy"), text: text).labelStyle(.iconOnly).buttonStyle(.borderless) }
                }
                .accessibilityElement(children: .combine)
            }
        }
        .multilineTextAlignment(.leading)
        .padding().frame(maxWidth: .infinity, alignment: .leading)
        .surface()
    }

    /// Each device, when sending to several.
    @ViewBuilder
    private var recipients: some View {
        if !progress.recipients.isEmpty {
            VStack(spacing: 12) {
                ForEach(Array(progress.recipients.enumerated()), id: \.offset) { _, recipient in
                    LabeledContent(recipient.name) { Text(describe(recipient.state)).foregroundStyle(.secondary) }
                }
            }
            .padding().frame(maxWidth: 320)
            .surface()
        }
    }

    private func describe(_ state: Progress.State) -> String {
        switch state {
        case .idle, .preparing, .waiting: t("Waiting")
        case .connecting: t("Connecting")
        case .transferring: t("Sending")
        case .reconnecting: t("Resuming")
        case .done: t("Sent")
        case .failed: t("Not sent")
        }
    }

    @ViewBuilder
    private var ring: some View {
        let fraction = progress.size > 0 ? Double(progress.bytes) / Double(progress.size) : 0
        let me = model.status?.icon ?? "iphone"
        let moving = progress.state == .transferring
        Journey(from: progress.sending ? me : peer, to: progress.sending ? peer : me, fraction: moving ? fraction : nil)
            .overlay {
                if moving {
                    Text(fraction, format: .percent.precision(.fractionLength(0)))
                        .font(.system(size: 34, weight: .semibold)).monospacedDigit()
                        .contentTransition(.numericText(value: fraction)).animation(.default, value: fraction)
                        .offset(y: -14)
                }
            }
            .padding(.bottom, 8)
        VStack(spacing: 6) {
            Text(heading).font(.title2.weight(.semibold))
            if progress.state == .transferring {
                Text(t("{0} of {1}", human(progress.bytes), human(progress.size)) + remaining).monospacedDigit()
            }
            Text(details).foregroundStyle(.secondary)
        }
    }

    private var heading: String {
        switch progress.state {
        case .preparing: t("Reading files")
        case .waiting: t("Waiting for them to accept")
        case .connecting: t("Connecting")
        case .reconnecting: t("Connection lost, resuming")
        default: progress.title
        }
    }

    private var remaining: String {
        guard speed > 0 else { return "" }
        let left = Duration.seconds((progress.size - progress.bytes) / speed + 1)
        let style = Duration.UnitsFormatStyle.units(allowed: [.hours, .minutes, .seconds], width: .abbreviated, maximumUnitCount: 1)
        return ", " + t("{0} left", left.formatted(style.locale(Words.shared.locale)))
    }

    private var details: String {
        var parts: [String] = []
        if !progress.peer.isEmpty { parts.append(t(progress.sending ? "To {0}" : "From {0}", progress.peer)) }
        if progress.state == .transferring {
            if progress.route == "direct" { parts.append(t("direct connection")) }
            if progress.route == "relay" { parts.append(t("through a relay")) }
            if speed > 0 { parts.append(t("{0}/s", human(speed))) }
            if progress.resumed_from > 0 { parts.append(t("resumed from {0}", human(progress.resumed_from))) }
        }
        return parts.joined(separator: " · ")
    }
}

/// What is being sent or received, for the places that don't show it anyway.
struct TransferBar: View {
    let progress: Progress

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: progress.sending ? "arrow.up" : "arrow.down").foregroundStyle(.tint)
            Text(progress.sending ? t("Sending") : t("Receiving")).fontWeight(.medium)
            Spacer()
            if progress.state == .transferring && progress.size > 0 {
                Text(Double(progress.bytes) / Double(progress.size), format: .percent.precision(.fractionLength(0)))
                    .monospacedDigit().foregroundStyle(.secondary)
            } else { ProgressView().controlSize(.small) }
        }
        .padding(.horizontal, 16)
        .contentShape(Rectangle())
    }
}

struct CopyButton: View {
    let title: String
    let text: String
    @State private var copied = false

    var body: some View {
        Button {
            copy(text)
            copied = true
        } label: {
            Label(copied ? t("Copied") : title, systemImage: copied ? "checkmark" : "doc.on.doc")
        }
    }
}

struct QRCode: View {
    let text: String

    var body: some View {
        if let image {
            Image(decorative: image, scale: 1)
                .interpolation(.none).resizable().scaledToFit()
                .padding(18)
                .background { RoundedRectangle(cornerRadius: Theme.corner, style: .continuous).fill(.white).shadow(color: .black.opacity(0.06), radius: 16, y: 6) }
                .frame(maxWidth: 280)
                .accessibilityElement()
                .accessibilityLabel(t("QR code"))
        }
    }

    private var image: CGImage? {
        let filter = CIFilter.qrCodeGenerator()
        filter.message = Data(text.utf8)
        filter.correctionLevel = "L"
        guard let output = filter.outputImage else { return nil }
        return CIContext().createCGImage(output, from: output.extent)
    }
}

func human(_ bytes: Int64) -> String {
    bytes.formatted(.byteCount(style: .file).locale(Words.shared.locale))
}

func count(files: Int) -> String { files == 1 ? t("1 file") : t("{0} files", files)
}
