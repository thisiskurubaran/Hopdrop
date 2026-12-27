import SwiftUI

// Everything is drawn with points of light, as on the website and on Android. Flat, and nothing is blurred.

/// Points that wait to be drawn, together with others of the same color.
struct Dots {
    private var piles: [(color: Color, path: Path)]
    private let context: GraphicsContext

    init(_ context: GraphicsContext, colors: [Color]) {
        self.context = context
        piles = colors.map { ($0, Path()) }
    }

    /// The color is a place in the list given at first.
    mutating func put(_ x: Double, _ y: Double, _ radius: Double, _ color: Int) {
        piles[color].path.addEllipse(in: CGRect(x: x - radius, y: y - radius, width: radius * 2, height: radius * 2))
    }

    func draw() { for pile in piles { context.fill(pile.path, with: .color(pile.color)) } }
}

/// Draws again and again while something moves. People can turn that off in the app and in the system.
private struct Moving<Content: View>: View {
    /// After these seconds everything is as it was.
    let round: Double
    var on = true
    /// Seconds, or nil while nothing should move.
    @ViewBuilder let content: (Double?) -> Content
    @Environment(\.accessibilityReduceMotion) private var reduced
    @Environment(\.scenePhase) private var phase
    @AppStorage(Appearance.animationsKey) private var animations = true

    var body: some View {
        let moving = on && animations && !reduced
        TimelineView(.animation(minimumInterval: 1 / 30, paused: !moving || phase == .background)) { time in
            content(moving ? time.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: round) : nil)
        }
    }
}

private func ease(_ t: Double) -> Double {
    let t = min(max(t, 0), 1)
    return t * t * (3 - 2 * t)
}

/// The logo's letter and drop as points: x and y, with the ground at 0.
private enum Logo {
    static let scale = 0.0042
    static let dropX = (662.0 - 502) * scale

    static let letter: [CGPoint] = stride(from: 184.0, through: 840, by: 25).flatMap { y in
        stride(from: 286.0, through: 718, by: 25).compactMap { x in
            let (px, py) = (x + 6, y + 3)
            let stem = hypot(px - 342, py - min(max(py, 240), 784))
            let arch = py <= 560 ? abs(hypot(px - 502, py - 560) - 160) : hypot(px - 662, py - 560)
            return min(stem, arch) <= 54 ? CGPoint(x: (px - 502) * scale, y: (840 - py) * scale) : nil
        }
    }
    static let drop: [CGPoint] = (0...3).flatMap { ring in
        let count = ring == 0 ? 1 : ring * 7
        return (0..<count).map { place in
            let angle = Double(place) * 2 * .pi / Double(count)
            return CGPoint(x: cos(angle) * Double(ring) * 24 * scale, y: sin(angle) * Double(ring) * 24 * scale)
        }
    }
}

/// The logo standing on a wide floor of points. A drop falls from its arch and
/// sends a wave across the floor, more often while searching.
struct Space: View {
    var height: CGFloat = 190
    var on = true
    var searching = false
    private let far = 11.0

    var body: some View {
        // Both rhythms and the slow turn fit into this a whole number of times.
        Moving(round: 14.4, on: on) { time in
            Canvas { context, size in draw(context, size, time) }
        }
        .frame(maxWidth: .infinity).frame(height: height)
        .clipped()
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
    }

    private func draw(_ context: GraphicsContext, _ size: CGSize, _ time: Double?) {
        let (bright, brand, amber, near, dim) = (0, 1, 2, 3, 4)
        var dots = Dots(context, colors: [
            Theme.dim, Theme.near, on ? Theme.brand : Theme.off, on ? Theme.text : Theme.off, on ? Theme.amber : Theme.off,
        ])
        // The later ones lie on top.
        let order = [3, 2, 4, 1, 0]
        let now = time ?? 1.35
        let round = searching ? 2.4 : 3.6
        let part = now.truncatingRemainder(dividingBy: round)
        let yaw = sin(now / 14.4 * 2 * .pi) * 0.42
        let (sy, cy, sp, cp) = (sin(yaw), cos(yaw), sin(0.26), cos(0.26))
        let unit = min(size.width / 5.2, size.height / 3.75)
        let middle = CGPoint(x: size.width / 2, y: size.height * 0.82)

        func put(_ x: Double, _ y: Double, _ z: Double, _ color: Int, _ radius: Double) {
            let z1 = z * cy - x * sy
            let away = far - (z1 * cp + y * sp)
            guard away >= 1 else { return }
            let scale = unit * far / away
            let at = CGPoint(x: middle.x + (x * cy + z * sy) * scale, y: middle.y - (y * cp - z1 * sp) * scale)
            guard at.x >= 0, at.x <= size.width, at.y <= size.height else { return }
            dots.put(at.x, at.y, max(0.55, radius * scale), order[color])
        }

        // The drop grows at the arch, falls, lies there as in the logo, and sinks in.
        let grown = time == nil ? 1 : ease(part / 0.45) * (1 - ease((part - round + 0.3) / 0.3))
        let fallen = time == nil ? 1 : pow(min(max((part - 0.5) / 0.32, 0), 1), 2)
        let age = part - 0.82
        let life = min(2.4, round - 0.82)

        let wide = Int(size.width / unit * 0.75 / 0.4) + 3
        for row in -20...7 {
            for column in -wide...wide {
                let (x, z) = (Double(column) * 0.4, Double(row) * 0.4)
                var lift = 0.0
                if on && age > 0 && age < life {
                    let off = hypot(x - Logo.dropX, z) - age * 3.6
                    lift = exp(-off * off * 2.6) * 0.36 * (1 - age / life)
                }
                put(x, lift, z, lift > 0.17 ? amber : lift > 0.04 ? brand : row < -8 ? dim : near, 0.012 + lift * 0.06)
            }
        }
        for spot in Logo.letter {
            put(spot.x, spot.y, -0.13, brand, 0.019)
            put(spot.x, spot.y, 0.13, bright, 0.024)
        }
        let center = (840 - (560 + 202 * fallen)) * Logo.scale
        for spot in Logo.drop { put(Logo.dropX + spot.x * grown, center + spot.y * grown, 0.13, amber, 0.026) }
        dots.draw()
    }
}

/// A symbol made of points, from lines on a field of 24 by 24. The same ones as on Android.
struct DotIcon: View {
    let kind: Kind
    var warm = false
    @ScaledMetric(relativeTo: .body) private var side = 44.0

    var body: some View {
        Canvas { context, size in
            var dots = Dots(context, colors: [warm ? Theme.warmDots : Theme.text])
            for spot in kind.spots { dots.put(spot.x * size.width, spot.y * size.height, size.width / 24 * 0.36, 0) }
            dots.draw()
        }
        .frame(width: side, height: side)
        .accessibilityHidden(true)
    }
}

private extension Kind {
    private static let all = Dictionary(uniqueKeysWithValues: allCases.map { ($0, rasterize($0.lines)) })
    var spots: [CGPoint] { Self.all[self] ?? [] }

    private var lines: [[(Double, Double)]] {
        switch self {
        case .files: [[(6, 3), (14, 3), (19, 8), (19, 21), (6, 21), (6, 3)], [(14, 3), (14, 8), (19, 8)]]
        case .text: [[(4, 6), (20, 6)], [(4, 12), (20, 12)], [(4, 18), (13, 18)]]
        case .paste: [[(8, 5), (5, 5), (5, 21), (19, 21), (19, 5), (16, 5)], [(8, 3), (16, 3), (16, 7), (8, 7), (8, 3)]]
        #if os(iOS)
        case .photos: [[(4, 5), (20, 5), (20, 19), (4, 19), (4, 5)], [(4, 16), (9, 11), (13, 15), (15, 13), (20, 18)], [(15, 9), (15.01, 9)]]
        #endif
        }
    }

    /// The cells whose middle lies on a line that is 2 wide.
    private static func rasterize(_ lines: [[(Double, Double)]]) -> [CGPoint] {
        (0..<24).flatMap { y in (0..<24).compactMap { x in
            let (px, py) = (Double(x) + 0.5, Double(y) + 0.5)
            let on = lines.contains { line in
                zip(line, line.dropFirst()).contains { a, b in
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1)
                    let along = min(max(((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy), 0), 1)
                    return hypot(px - a.0 - along * dx, py - a.1 - along * dy) < 0.95
                }
            }
            return on ? CGPoint(x: px / 24, y: py / 24) : nil
        } }
    }
}

/// An arch of points that light up as far as a transfer is. Without a fraction,
/// the drop goes to and fro while something is awaited.
struct DotArch: View {
    var fraction: Double?
    var pitch: CGFloat = 5

    var body: some View {
        Moving(round: 4.8) { time in
            Frame(head: fraction ?? 0.5, known: fraction != nil, time: time, pitch: pitch)
                .animation(time == nil ? nil : .smooth(duration: 0.4), value: fraction)
        }
        .aspectRatio(1.92, contentMode: .fit)
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
    }

    private struct Frame: View, Animatable {
        var head: Double
        let known: Bool
        let time: Double?
        let pitch: CGFloat
        nonisolated var animatableData: Double { get { head } set { head = newValue } }

        var body: some View {
            Canvas { context, size in
                var dots = Dots(context, colors: [Theme.near, Theme.brand, Theme.text])
                let ball = pitch * 1.5
                let outer = min(size.width / 2, size.height) - ball
                let center = CGPoint(x: size.width / 2, y: size.height - ball)
                let head = known ? min(max(self.head, 0), 1) : time.map { (1 - cos($0 / 4.8 * 2 * .pi)) / 2 } ?? 0.5
                for row in 0...3 {
                    let radius = outer - Double(row) * pitch
                    let count = max(1, Int((radius * .pi / pitch).rounded()))
                    for place in 0...count {
                        let part = Double(place) / Double(count)
                        let angle = Double.pi * (1 + part)
                        // A light that runs along what has arrived, or a short tail behind the drop.
                        var glow = 0.0
                        if !known { glow = exp(-pow(part - head, 2) * 90) }
                        else if let time, part <= head {
                            glow = exp(-pow(part - (time / 2.4).truncatingRemainder(dividingBy: 1) * max(head, 0.05), 2) * 260)
                        }
                        let on = known ? part <= head : glow > 0.25
                        dots.put(center.x + cos(angle) * radius, center.y + sin(angle) * radius,
                                 pitch * (0.2 + 0.16 * glow + (on ? 0.06 : 0)), glow > 0.6 && known ? 2 : on ? 1 : 0)
                    }
                }
                dots.draw()
                let angle = Double.pi * (1 + head)
                let at = CGPoint(x: center.x + cos(angle) * (outer - 1.5 * pitch), y: center.y + sin(angle) * (outer - 1.5 * pitch))
                context.fill(Path(ellipseIn: CGRect(x: at.x - ball, y: at.y - ball, width: ball * 2, height: ball * 2)), with: .color(Theme.amber))
            }
        }
    }
}

/// A device drawn with points, with the logo on its screen. Lit while it can be reached.
struct DeviceArt: View {
    /// The symbol that stands for the device elsewhere.
    let icon: String
    var size: CGFloat = 84
    var on = true

    private var wide: CGFloat {
        switch icon { case "iphone": 0.46; case "ipad": 0.66; case "desktopcomputer", "pc": 1.02; default: 1.06 }
    }

    var body: some View {
        Canvas { context, space in
            var dots = Dots(context, colors: [on ? Theme.text : Theme.off, on ? Theme.accent : Theme.off])
            let (radius, step) = (0.85, 3.1)
            let floor = space.height - radius, middle = space.width / 2

            func panel(_ width: Double, _ height: Double, _ corner: Double, _ mark: Double, above: Double = 0) {
                let top = floor - size * (above + height)
                let rect = CGRect(x: middle - size * width / 2, y: top, width: size * width, height: size * height)
                Self.frame(rect, corner: size * corner, step: step) { dots.put($0, $1, radius, 0) }
                Mark.draw(context, middle: CGPoint(x: middle, y: rect.midY), width: size * mark,
                          letter: on ? Theme.text : Theme.off, drop: on ? Theme.amber : Theme.off)
            }
            func line(_ width: Double, _ y: Double) {
                let count = Int((size * width / step).rounded())
                for place in 0...count { dots.put(middle + size * width * (Double(place) / Double(count) - 0.5), y, radius, 1) }
            }
            switch icon {
            case "iphone": panel(0.42, 0.79, 0.1, 0.2)
            case "ipad": panel(0.62, 0.78, 0.07, 0.25)
            case "desktopcomputer", "pc":
                panel(0.98, 0.6, 0.05, 0.26, above: 0.18)
                line(0.12, floor - step * 1.4)
                line(0.42, floor)
            default:
                panel(0.82, 0.55, 0.05, 0.24, above: 0.13)
                line(0.92, floor - step)
                line(1.02, floor)
            }
            dots.draw()
        }
        .frame(width: size * wide + 2, height: size * 0.82)
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
    }

    /// An even row of points along a rounded rectangle.
    private static func frame(_ rect: CGRect, corner: Double, step: Double, put: (Double, Double) -> Void) {
        let bend = corner * .pi / 2
        let (across, down) = (rect.width - 2 * corner, rect.height - 2 * corner)
        let all = 2 * (across + down) + 4 * bend
        let count = Int((all / step).rounded())
        let sides = [across, bend, down, bend, across, bend, down, bend]
        for place in 0..<count {
            var at = Double(place) * all / Double(count)
            var side = 0
            while side < 7 && at > sides[side] { at -= sides[side]; side += 1 }
            func curve(_ x: Double, _ y: Double, _ from: Double) {
                let angle = from + at / corner
                put(x + cos(angle) * corner, y + sin(angle) * corner)
            }
            switch side {
            case 0: put(rect.minX + corner + at, rect.minY)
            case 1: curve(rect.maxX - corner, rect.minY + corner, -.pi / 2)
            case 2: put(rect.maxX, rect.minY + corner + at)
            case 3: curve(rect.maxX - corner, rect.maxY - corner, 0)
            case 4: put(rect.maxX - corner - at, rect.maxY)
            case 5: curve(rect.minX + corner, rect.maxY - corner, .pi / 2)
            case 6: put(rect.minX, rect.maxY - corner - at)
            default: curve(rect.minX + corner, rect.minY + corner, .pi)
            }
        }
    }
}

/// The logo: an h, whose arch lets a drop fall. The same shape as in brand/.
private enum Mark {
    static func draw(_ context: GraphicsContext, middle: CGPoint, width: Double, letter: Color, drop: Color) {
        var context = context
        context.translateBy(x: middle.x, y: middle.y)
        context.scaleBy(x: width / 624, y: width / 624)
        context.translateBy(x: -513, y: -512)
        var path = Path()
        path.move(to: CGPoint(x: 342, y: 240))
        path.addLine(to: CGPoint(x: 342, y: 784))
        path.move(to: CGPoint(x: 342, y: 560))
        path.addArc(center: CGPoint(x: 502, y: 560), radius: 160, startAngle: .degrees(180), endAngle: .degrees(0), clockwise: false)
        context.stroke(path, with: .color(letter), style: StrokeStyle(lineWidth: 112, lineCap: .round))
        context.fill(Path(ellipseIn: CGRect(x: 584, y: 684, width: 156, height: 156)), with: .color(drop))
    }
}

/// From one device to the other, over an arch of points.
struct Journey: View {
    let from: String
    let to: String
    var fraction: Double?
    var size: CGFloat = 84

    var body: some View {
        let arch = size * 2.75
        VStack(spacing: 14) {
            DotArch(fraction: fraction, pitch: arch / 48).frame(width: arch)
                .overlay(alignment: .bottom) {
                    if let fraction {
                        Text(fraction, format: .percent.precision(.fractionLength(0)))
                            .type(.display).monospacedDigit().foregroundStyle(Theme.text)
                    }
                }
            // Each stands under its end of the arch.
            HStack(spacing: arch - size * 1.2) {
                DeviceArt(icon: from, size: size).frame(width: size * 1.08)
                DeviceArt(icon: to, size: size).frame(width: size * 1.08)
            }
        }
        .environment(\.layoutDirection, .leftToRight)
        .accessibilityHidden(true)
    }
}
