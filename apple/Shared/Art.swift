import SwiftUI

/// A small drawing of a device, with the logo on its screen.
struct DeviceArt: View {
    /// The symbol that stands for the device elsewhere.
    let icon: String
    var size: CGFloat = 84
    /// Lit while the device can be reached.
    var on = true

    private var body_: Color { Color(paint: (Paint(0x20232F), Paint(0x565C70))) }
    private var screen: Color { on ? Theme.brand : Color(paint: (Paint(0xB9BDCA), Paint(0x343846))) }

    var body: some View {
        VStack(spacing: 0) {
            switch icon {
            case "iphone": panel(0.42, 0.82, corner: 0.105, mark: 0.25)
            case "ipad": panel(0.62, 0.80, corner: 0.07, mark: 0.3)
            case "desktopcomputer", "pc":
                panel(0.98, 0.62, corner: 0.05, mark: 0.32)
                Rectangle().fill(body_.opacity(0.75)).frame(width: size * 0.16, height: size * 0.12)
                Capsule().fill(body_).frame(width: size * 0.4, height: size * 0.045)
            default:
                panel(0.86, 0.58, corner: 0.05, mark: 0.29)
                UnevenRoundedRectangle(bottomLeadingRadius: size * 0.05, bottomTrailingRadius: size * 0.05)
                    .fill(body_.opacity(0.75)).frame(width: size * 1.06, height: size * 0.06)
            }
        }
        .frame(width: size * 1.08, height: size * 0.82, alignment: .bottom)
        .accessibilityHidden(true)
    }

    private func panel(_ width: CGFloat, _ height: CGFloat, corner: CGFloat, mark: CGFloat) -> some View {
        RoundedRectangle(cornerRadius: size * corner, style: .continuous).fill(body_)
            .overlay {
                RoundedRectangle(cornerRadius: size * (corner - 0.025), style: .continuous).fill(screen).padding(size * 0.03)
            }
            .overlay {
                Mark(letter: on ? Theme.onBrand : .white.opacity(0.7), drop: on ? Theme.amber : .white.opacity(0.7)).frame(width: size * mark)
            }
            .frame(width: size * width, height: size * height)
    }
}

/// The logo: an h, whose arch lets a drop fall. The same shape as in brand/.
private struct Mark: View {
    let letter: Color
    let drop: Color

    var body: some View {
        Canvas { context, size in
            context.scaleBy(x: size.width / 624, y: size.width / 624)
            context.translateBy(x: -201, y: -184)
            var path = Path()
            path.move(to: CGPoint(x: 342, y: 240))
            path.addLine(to: CGPoint(x: 342, y: 784))
            path.move(to: CGPoint(x: 342, y: 560))
            path.addArc(center: CGPoint(x: 502, y: 560), radius: 160, startAngle: .degrees(180), endAngle: .degrees(0), clockwise: false)
            context.stroke(path, with: .color(letter), style: StrokeStyle(lineWidth: 112, lineCap: .round))
            context.fill(Path(ellipseIn: CGRect(x: 584, y: 684, width: 156, height: 156)), with: .color(drop))
        }
        .aspectRatio(624 / 656, contentMode: .fit)
    }
}

/// The app's icon, gray while it is off.
private struct LogoTile: View {
    let size: CGFloat
    let on: Bool

    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.2266, style: .continuous)
            .fill(on ? Theme.brand : Color(paint: (Paint(0xB9BDCA), Paint(0x343846))))
            .overlay {
                Mark(letter: on ? Theme.onBrand : .white.opacity(0.8), drop: on ? Theme.amber : .white.opacity(0.8)).frame(width: size * 0.6)
            }
            .frame(width: size, height: size)
    }
}

/// From one device to the other, over the arch. Without a fraction, the dot
/// hops to and fro while something is awaited.
struct Journey: View {
    let from: String
    let to: String
    var fraction: Double?
    var size: CGFloat = 92

    var body: some View {
        VStack(spacing: 14) {
            Group {
                if let fraction { ArchGauge(fraction: fraction) } else {
                    HopLoader(arch: Theme.soft, weight: 0.045).aspectRatio(1.86, contentMode: .fit)
                }
            }
            .frame(width: size * 2.1)
            HStack(spacing: size * 0.95) {
                DeviceArt(icon: from, size: size)
                DeviceArt(icon: to, size: size)
            }
        }
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
    }
}

/// The arch as a gauge, with the dot where the transfer is.
private struct ArchGauge: View {
    let fraction: Double
    private let line: CGFloat = 9

    var body: some View {
        GeometryReader { space in
            let r = (space.size.width - line * 2.4) / 2
            let center = CGPoint(x: space.size.width / 2, y: space.size.height - line)
            Arch(center: center, radius: r).stroke(Theme.soft, style: StrokeStyle(lineWidth: line, lineCap: .round))
            Arch(center: center, radius: r).trim(from: 0, to: fraction)
                .stroke(Theme.brand, style: StrokeStyle(lineWidth: line, lineCap: .round))
            Circle().fill(Theme.amber).frame(width: line * 2.4, height: line * 2.4)
                .modifier(OnArch(center: center, radius: r, fraction: fraction))
        }
        .aspectRatio(1.86, contentMode: .fit)
        .animation(.smooth(duration: 0.4), value: fraction)
    }

    private struct Arch: Shape {
        let center: CGPoint
        let radius: CGFloat
        func path(in rect: CGRect) -> Path {
            Path { $0.addArc(center: center, radius: radius, startAngle: .degrees(180), endAngle: .degrees(0), clockwise: false) }
        }
    }

    /// Moves along the arch, not straight to the next place.
    private struct OnArch: ViewModifier, Animatable {
        let center: CGPoint
        let radius: CGFloat
        var fraction: Double
        nonisolated var animatableData: Double { get { fraction } set { fraction = newValue } }

        func body(content: Content) -> some View {
            let angle = Double.pi * (1 + fraction)
            content.position(x: center.x + cos(angle) * radius, y: center.y + sin(angle) * radius)
        }
    }
}

/// The logo in front of its own arch, which goes out in even bands, while the drop
/// hops along the outer one. All of them fit into the panel.
struct Beacon: View {
    var on = true
    /// Looking for others: the bands light up outwards. Otherwise inwards.
    var searching = false
    static let height = 172.0
    @Environment(\.accessibilityReduceMotion) private var reduced
    @AppStorage(Appearance.animationsKey) private var animations = true

    var body: some View {
        let moving = on && animations && !reduced
        ZStack(alignment: .bottom) {
            TimelineView(.animation(minimumInterval: 1 / 30, paused: !moving)) { time in
                Canvas { context, size in
                    let now = moving ? time.date.timeIntervalSinceReferenceDate : 0
                    let middle = CGPoint(x: size.width / 2, y: size.height)
                    let outer = min(size.height - 20, size.width / 2 - 16)
                    for band in 0..<3 {
                        let r = outer * (1 - 0.24 * Double(band))
                        // One after the other. Band 0 is the outer one.
                        let late = Double(searching ? band : -band) * 0.16
                        let wave = moving ? 0.5 + 0.5 * cos((now / 2.8 + late) * 2 * .pi) : 0
                        context.fill(
                            Path(ellipseIn: CGRect(x: middle.x - r, y: middle.y - r, width: 2 * r, height: 2 * r)),
                            with: .color((on ? Theme.accent : .gray).opacity(0.07 + 0.08 * wave)))
                    }
                    guard on else { return }
                    // There and back, slowing down at both ends.
                    let turn = moving ? (1 - cos(now / 3.6 * 2 * .pi)) / 2 : 0.72
                    let angle = -.pi * (0.94 - 0.88 * turn)
                    let at = CGPoint(x: middle.x + cos(angle) * outer, y: middle.y + sin(angle) * outer)
                    context.fill(Path(ellipseIn: CGRect(x: at.x - 8, y: at.y - 8, width: 16, height: 16)), with: .color(Theme.amber))
                }
            }
            LogoTile(size: 52, on: on).padding(.bottom, 16)
        }
        .frame(maxWidth: .infinity).frame(height: Self.height)
        .background(on ? Theme.soft.opacity(0.55) : Look.quiet.fill.opacity(0.6))
        .clipShape(RoundedRectangle(cornerRadius: Theme.corner - 8, style: .continuous))
        .accessibilityHidden(true)
    }
}

/// The name others see. A tap changes it.
struct OwnName: View {
    @ObservedObject var model = Model.shared
    let status: Status
    @State private var editing = false
    @State private var draft = ""

    var body: some View {
        Button { draft = status.device; editing = true } label: {
            HStack(spacing: 6) {
                Text(status.device).font(.title3.weight(.semibold)).foregroundStyle(Color.primary).multilineTextAlignment(.leading)
                Image(systemName: "pencil").font(.footnote.weight(.bold)).foregroundStyle(Theme.accent)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(Press())
        .accessibilityLabel(status.device)
        .accessibilityHint(t("Rename"))
        .help(t("Rename"))
        .disabled(model.busy)
        .alert(t("Name"), isPresented: $editing) {
            TextField(t("Name"), text: $draft).autocorrectionDisabled()
            Button(t("Cancel"), role: .cancel) {}
            Button(t("Save")) { model.set("name", draft) }
        } message: { Text(t("Leave it empty for the usual name.")) }
    }
}
