import SwiftUI

/// What follows from the user's main color, which is the logo's blue at first.
/// Everything else is the same as on Android and the website. See `Shades`.
enum Theme {
    private static var shades: Shades { Palette.shared.shades }
    static var brand: Color { Color(paint: shades.brand) }
    /// Text on the brand color.
    static var onBrand: Color { Color(paint: shades.onBrand) }
    static var accent: Color { Color(paint: shades.accent) }
    static let amber = Color(paint: Shades.amber)
    static var soft: Color { Color(paint: shades.soft) }
    /// Behind everything, and what lies on it.
    static let canvas = Color(paint: (Paint(0xF4F6FD), Shades.night))
    static let card = Color(paint: (Paint(0xFFFFFF), Paint(0x10142A)))
    static let text = Color(paint: (Shades.ink, Paint(0xF2F4FF)))
    static let second = Color(paint: (Paint(0x56608A), Paint(0x97A2CF)))
    /// Around and between things.
    static let line = Color(paint: (Paint(0xCBD2EA), Paint(0x262E55)))
    static let outline = Color(paint: (Paint(0x7480AB), Paint(0x6D78A8)))
    /// What is switched off, or cannot be reached.
    static let off = Color(paint: (Paint(0xA9B1CE), Paint(0x4A5480)))
    /// Points on the floor, close and far away.
    static let near = Color(paint: (Paint(0xA3AEDB), Paint(0x38458A)))
    static let dim = Color(paint: (Paint(0xCDD4EC), Paint(0x222B57)))
    /// Every second symbol. Points may be brighter than text.
    static let warm = Color(paint: (Paint(0x8A5A00), Shades.amber))
    static let warmDots = Color(paint: (Paint(0xD08A00), Shades.amber))
    static let corner = 8.0
}

/// How the user wants the app to look.
@MainActor
enum Appearance {
    static let themeKey = "theme"
    static let animationsKey = "animations"
    static let standard = "dark"

    /// "light", "dark", or anything else for the system's.
    static func apply() {
        let theme = UserDefaults.standard.string(forKey: themeKey) ?? standard
        #if os(iOS)
        TitleFonts.apply()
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
