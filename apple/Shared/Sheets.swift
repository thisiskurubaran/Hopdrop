import SwiftUI

#if os(iOS)
import AVFoundation
#endif

struct TextSheet: View {
    let done: (String) -> Void
    @Environment(\.dismiss) private var dismiss
    @FocusState private var focused: Bool
    @State private var text = ""

    var body: some View {
        NavigationStack {
            TextEditor(text: $text)
                .type(.body)
                .focused($focused)
                .scrollContentBackground(.hidden)
                .padding(12)
                .background(Theme.canvas, ignoresSafeAreaEdges: .all)
                .accessibilityLabel(t("Text to send"))
                .navigationTitle(t("Send Text"))
                .smallTitle()
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) { CancelButton { dismiss() } }
                    ToolbarItem(placement: .confirmationAction) {
                        Button(t("Next")) { dismiss(); done(text) }.disabled(text.isEmpty)
                    }
                }
        }
        .onAppear { focused = true }
        #if os(macOS)
        .frame(width: 400, height: 260)
        #endif
    }
}

#if os(iOS)
/// Receive by scanning or pasting a code, or by asking the last paired device.
struct ScanView: View {
    /// The camera is on only while this is.
    let shown: Bool

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Group { if shown { ScannerView { getFiles($0) } } else { Color.clear } }
                    .frame(maxWidth: .infinity).frame(height: 380)
                    .background(Theme.canvas)
                    .clipShape(RoundedRectangle(cornerRadius: Theme.corner))
                    .overlay { RoundedRectangle(cornerRadius: Theme.corner).strokeBorder(Theme.line) }
                    .overlay { Corners().stroke(Theme.amber, style: StrokeStyle(lineWidth: 3, lineCap: .round)).padding(44).allowsHitTesting(false) }
                Text(t("Point the camera at the code on the other device.")).type(.body).foregroundStyle(Theme.second)
                CodeRows()
            }
            .page()
        }
        .background(Theme.canvas, ignoresSafeAreaEdges: .all)
        .navigationTitle(t("Scan"))
    }
}

/// Where to hold the code.
private struct Corners: Shape {
    func path(in rect: CGRect) -> Path {
        let (long, r) = (36.0, 8.0)
        var path = Path()
        for (corner, x, y) in [(CGPoint(x: rect.minX, y: rect.minY), 1.0, 1.0), (CGPoint(x: rect.maxX, y: rect.minY), -1, 1),
                               (CGPoint(x: rect.maxX, y: rect.maxY), -1, -1), (CGPoint(x: rect.minX, y: rect.maxY), 1, -1)] {
            path.move(to: CGPoint(x: corner.x, y: corner.y + y * long))
            path.addLine(to: CGPoint(x: corner.x, y: corner.y + y * r))
            path.addQuadCurve(to: CGPoint(x: corner.x + x * r, y: corner.y), control: corner)
            path.addLine(to: CGPoint(x: corner.x + x * long, y: corner.y))
        }
        return path
    }
}
#else
struct ReceiveSheet: View {
    @Environment(\.dismiss) private var dismiss
    @State private var linking = false

    var body: some View {
        if linking { LinkSheet(receiving: true) } else { choices }
    }

    private var choices: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 12) {
                CodeRows { dismiss() }
                Divider()
                Button { linking = true } label: { Label(t("Receive Through a Link…"), systemImage: "globe") }.buttonStyle(.borderless).type(.row)
                Text(t("For devices without Hopdrop. They send from a browser.")).type(.detail).foregroundStyle(Theme.second)
            }
            .padding(20).frame(maxHeight: .infinity, alignment: .top)
            .background(Theme.canvas)
            .navigationTitle(t("Receive"))
            .toolbar { ToolbarItem(placement: .cancellationAction) { CancelButton { dismiss() } } }
        }
        .frame(width: 400, height: 340)
    }
}
#endif

@MainActor private func getFiles(_ code: String) {
    Model.shared.closeResult()
    Model.shared.receive(code: code)
}

/// The ways to receive with a code that need no camera.
private struct CodeRows: View {
    @ObservedObject var model = Model.shared
    var done: () -> Void = {}
    @State private var code = ""

    var body: some View {
        HStack(spacing: 10) {
            TextField(t("Code"), text: $code, prompt: Text(t("Paste a code")))
                .textFieldStyle(.plain).type(.body)
                .accessibilityLabel(t("Code"))
                .autocorrectionDisabled()
                .onSubmit { if !code.isEmpty { receive(code) } }
                .padding(.leading, 10)
            Button(t("Receive")) { receive(code) }.buttonStyle(Pill(small: true)).disabled(code.isEmpty)
        }
        .padding(8)
        .surface()
        Text(t("On the other device, choose what to send, then Show a Code and Copy Code."))
            .type(.detail).foregroundStyle(Theme.second)
        if let last = model.status?.paired.first {
            Button { receive("") } label: { Label(t("Get Files from {0}", last.name), systemImage: "arrow.down") }
                .buttonStyle(Pill(look: .soft)).padding(.top, 8)
            Text(t("Works while that device is showing a code.")).type(.detail).foregroundStyle(Theme.second)
        }
    }

    private func receive(_ code: String) {
        done()
        self.code = ""
        getFiles(code)
    }
}

#if os(iOS)
/// Camera view that reports the first QR code it sees.
private struct ScannerView: View {
    let found: (String) -> Void
    @State private var allowed: Bool?

    var body: some View {
        Group {
            if allowed == false || AVCaptureDevice.default(for: .video) == nil {
                ContentUnavailableView(t("No Camera"), systemImage: "camera",
                    description: Text(t("Allow the camera in Settings, or paste the code below.")))
            } else if allowed == true {
                CameraView(found: found)
            } else {
                Color.clear
            }
        }
        .task { allowed = await AVCaptureDevice.requestAccess(for: .video) }
    }
}

private struct CameraView: UIViewRepresentable {
    let found: (String) -> Void

    func makeCoordinator() -> Coordinator { Coordinator(found: found) }

    func makeUIView(context: Context) -> Preview {
        let view = Preview()
        let session = context.coordinator.session
        guard let camera = AVCaptureDevice.default(for: .video),
              let input = try? AVCaptureDeviceInput(device: camera), session.canAddInput(input)
        else { return view }
        session.addInput(input)
        let output = AVCaptureMetadataOutput()
        session.addOutput(output)
        output.setMetadataObjectsDelegate(context.coordinator, queue: .main)
        output.metadataObjectTypes = [.qr]
        view.preview.session = session
        view.preview.videoGravity = .resizeAspectFill
        view.follow(camera)
        context.coordinator.queue.async { session.startRunning() }
        return view
    }

    func updateUIView(_ view: Preview, context: Context) {}

    static func dismantleUIView(_ view: Preview, coordinator: Coordinator) {
        coordinator.queue.async { [session = coordinator.session] in session.stopRunning() }
    }

    final class Preview: UIView {
        override class var layerClass: AnyClass { AVCaptureVideoPreviewLayer.self }
        var preview: AVCaptureVideoPreviewLayer { layer as! AVCaptureVideoPreviewLayer }
        private var rotation: AVCaptureDevice.RotationCoordinator?
        private var watching: NSKeyValueObservation?

        /// Keep the picture upright, however the device is held.
        func follow(_ camera: AVCaptureDevice) {
            let rotation = AVCaptureDevice.RotationCoordinator(device: camera, previewLayer: preview)
            self.rotation = rotation
            watching = rotation.observe(\.videoRotationAngleForHorizonLevelPreview, options: [.initial, .new]) { [weak self] _, _ in
                Task { @MainActor in self?.turn() }
            }
        }

        private func turn() {
            guard let angle = rotation?.videoRotationAngleForHorizonLevelPreview,
                  let connection = preview.connection, connection.isVideoRotationAngleSupported(angle) else { return }
            connection.videoRotationAngle = angle
        }
    }

    final class Coordinator: NSObject, AVCaptureMetadataOutputObjectsDelegate {
        let session = AVCaptureSession()
        let queue = DispatchQueue(label: "hopdrop.camera")
        private var found: ((String) -> Void)?

        init(found: @escaping (String) -> Void) { self.found = found }

        func metadataOutput(
            _ output: AVCaptureMetadataOutput, didOutput objects: [AVMetadataObject],
            from connection: AVCaptureConnection
        ) {
            guard let code = (objects.first as? AVMetadataMachineReadableCodeObject)?.stringValue else { return }
            found?(code)
            found = nil
        }
    }
}
#endif
