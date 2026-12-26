import SwiftUI

/// What follows from the user's main color, which is the logo's blue at first.
/// Everything else has the system's colors. See `Shades`.
enum Theme {
    private static var shades: Shades { Palette.shared.shades }
    static var brand: Color { Color(paint: shades.brand) }
    /// Text on the brand color.
    static var onBrand: Color { Color(paint: shades.onBrand) }
    static var accent: Color { Color(paint: shades.accent) }
    static let amber = Color(paint: Shades.amber)
    static var soft: Color { Color(paint: shades.soft) }
    /// Behind everything, and what lies on it.
    static let canvas = Color(paint: (Paint(0xF4F5F8), Paint(0x0C0D11)))
    static let card = Color(paint: (Paint(0xFFFFFF), Paint(0x191B22)))
    static let corner = 24.0
}

/// How the user wants the app to look.
@MainActor
enum Appearance {
    static let themeKey = "theme"
    static let animationsKey = "animations"

    /// "light", "dark", or anything else for the system's.
    static func apply() {
        let theme = UserDefaults.standard.string(forKey: themeKey)
        #if os(iOS)
        let style: UIUserInterfaceStyle = theme == "light" ? .light : theme == "dark" ? .dark : .unspecified
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            scene.windows.forEach { $0.overrideUserInterfaceStyle = style }
        }
        #else
        NSApp.appearance = theme == "light" ? NSAppearance(named: .aqua) : theme == "dark" ? NSAppearance(named: .darkAqua) : nil
        #endif
    }
}

#if os(iOS)
private typealias SystemColor = UIColor
#else
private typealias SystemColor = NSColor
#endif

extension Color {
    init(paint: Paint) { self.init(.sRGB, red: paint.red, green: paint.green, blue: paint.blue) }

    init(paint: Shades.Pair) {
        let (light, dark) = (SystemColor(Color(paint: paint.light)), SystemColor(Color(paint: paint.dark)))
        #if os(iOS)
        self.init(uiColor: UIColor { $0.userInterfaceStyle == .dark ? dark : light })
        #else
        self.init(nsColor: NSColor(name: nil) { $0.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light })
        #endif
    }
}

/// The logo's dot, hopping along the logo's arch, while something is awaited.
struct HopLoader: View {
    var arch = Theme.accent
    var dot = Theme.amber
    /// Of the line, as a part of the width.
    var weight = 0.1
    @Environment(\.accessibilityReduceMotion) private var reduced
    @AppStorage(Appearance.animationsKey) private var animations = true
    private var still: Bool { reduced || !animations }

    var body: some View {
        TimelineView(.animation(minimumInterval: 1 / 30, paused: still)) { time in
            Canvas { context, size in
                let line = size.width * weight
                let ball = max(line, size.width * 0.055)
                let radius = (size.width - ball * 2) / 2
                let center = CGPoint(x: size.width / 2, y: size.height - ball)
                var path = Path()
                path.addArc(center: center, radius: radius, startAngle: .degrees(180), endAngle: .degrees(0), clockwise: false)
                context.stroke(path, with: .color(arch), style: StrokeStyle(lineWidth: line, lineCap: .round))
                // There and back, slowing down at both ends.
                let turn = time.date.timeIntervalSinceReferenceDate.truncatingRemainder(dividingBy: 2.4) / 2.4
                let angle = still ? -Double.pi / 4 : -.pi * (1 + cos(turn * 2 * .pi)) / 2
                let place = CGPoint(x: center.x + cos(angle) * radius, y: center.y + sin(angle) * radius)
                context.fill(Path(ellipseIn: CGRect(x: place.x - ball, y: place.y - ball, width: ball * 2, height: ball * 2)), with: .color(dot))
            }
        }
        .aspectRatio(5 / 3, contentMode: .fit)
        .accessibilityHidden(true)
    }
}

/// The symbol for what a device says it is.
private func symbol(_ kind: String) -> String? {
    ["phone": "iphone", "tablet": "ipad", "laptop": "laptopcomputer", "desktop": "desktopcomputer", "terminal": "terminal"][kind]
}

extension Status {
    /// Of this device.
    var icon: String { symbol(kind) ?? "laptopcomputer.and.iphone" }
}

extension Device {
    /// If the device doesn't say what it is, its name often tells.
    var icon: String {
        if let known = symbol(kind) { return known }
        let name = self.name.lowercased()
        let hints = [
            ("ipad", "ipad"), ("iphone", "iphone"), ("macbook", "laptopcomputer"), ("imac", "desktopcomputer"),
            ("mac", "laptopcomputer"), ("pixel", "iphone"), ("galaxy", "iphone"), ("phone", "iphone"),
            ("desktop", "pc"), ("laptop", "laptopcomputer"),
        ]
        return hints.first { name.contains($0.0) }?.1 ?? "laptopcomputer.and.iphone"
    }
}
