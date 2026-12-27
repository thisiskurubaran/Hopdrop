import SwiftUI

/// The main color, and what follows from it. Views that use it are drawn again
/// when it changes.
@Observable
final class Palette {
    static let shared = Palette()
    private static let key = "color"

    /// "blue", "black", or a color such as "#1B7F4B".
    var choice: String {
        didSet {
            UserDefaults.standard.set(choice, forKey: Self.key)
            shades = Shades(choice)
        }
    }
    private(set) var shades: Shades

    private init() {
        choice = UserDefaults.standard.string(forKey: Self.key) ?? "blue"
        shades = Shades(UserDefaults.standard.string(forKey: Self.key) ?? "blue")
    }

    static let presets = [
        ("blue", "Blue"), ("black", "Black"), ("#1B7F4B", "Green"), ("#C62839", "Red"), ("#7A3FC4", "Purple"), ("#C2410C", "Orange"),
    ]
}

/// Every pair is for light and dark. Text always stays readable on its color.
struct Shades {
    typealias Pair = (light: Paint, dark: Paint)
    /// Behind the most important button.
    var brand: Pair
    var onBrand = white
    /// Tinted text and symbols.
    var accent: Pair
    /// A pale version of the main color.
    var soft: Pair { (brand.light.mixed(Self.white, 0.9), brand.dark.mixed(Self.night, 0.7)) }

    static let amber = Paint(0xFFC53D), ink = Paint(0x10163A), white = Paint(0xFFFFFF), night = Paint(0x08090F)

    init(_ choice: String) {
        let own = choice.hasPrefix("#") ? UInt32(choice.dropFirst(), radix: 16) : nil
        if choice == "black" {
            brand = (Paint(0x1C1C1E), Paint(0x48484A))
            accent = (Paint(0x1C1C1E), Paint(0xD1D1D6))
        } else if let own {
            // The system's backgrounds behind lists.
            let color = Paint(own), light = Paint(0xF2F2F7), dark = Paint(0x1C1C1E)
            // A very dark color would not stand out from a dark screen.
            brand = (color, color.contrast(dark) < 1.35 ? color.mixed(Self.white, 0.2) : color)
            onBrand = color.contrast(Self.white) >= 4.5 || color.contrast(Self.white) > color.contrast(Self.ink) ? Self.white : Self.ink
            accent = (color.until(5.5, on: light, toward: Paint(0)), color.until(5, on: dark, toward: Self.white))
        } else {
            brand = (Paint(0x2746E8), Paint(0x3F5CFF))
            accent = (Paint(0x2746E8), Paint(0x8C9CFF))
        }
    }
}

struct Paint: Equatable {
    var red, green, blue: Double

    init(_ hex: UInt32) {
        let part = { (shift: UInt32) in Double(hex >> shift & 0xFF) / 255 }
        (red, green, blue) = (part(16), part(8), part(0))
    }

    /// "#RRGGBB" for a color from the system's picker.
    static func hex(_ color: Color) -> String {
        let parts = color.resolve(in: EnvironmentValues())
        let all = [parts.red, parts.green, parts.blue].map { Int((min(max($0, 0), 1) * 255).rounded()) }
        return "#" + all.map { String(format: "%02X", $0) }.joined()
    }

    func mixed(_ other: Paint, _ part: Double) -> Paint {
        var new = self
        new.red += (other.red - red) * part
        new.green += (other.green - green) * part
        new.blue += (other.blue - blue) * part
        return new
    }

    private var brightness: Double {
        let linear = { (x: Double) in x <= 0.04045 ? x / 12.92 : pow((x + 0.055) / 1.055, 2.4) }
        return 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue)
    }

    /// From 1 to 21. Text needs 4.5.
    func contrast(_ other: Paint) -> Double {
        let (a, b) = (brightness + 0.05, other.brightness + 0.05)
        return max(a, b) / min(a, b)
    }

    func until(_ wanted: Double, on back: Paint, toward end: Paint) -> Paint {
        stride(from: 0, through: 1, by: 0.05).lazy.map { mixed(end, $0) }.first { $0.contrast(back) >= wanted } ?? end
    }
}

extension View {
    /// Controls take the chosen color. Until one is chosen, those on the Mac
    /// keep the accent color from System Settings.
    func colored() -> some View {
        tint(Theme.accent).toggleStyle(Switch())
    }
}

/// On in the main color, which stands out more from the knob than the accent does.
private struct Switch: ToggleStyle {
    func makeBody(configuration: Configuration) -> some View {
        Toggle(configuration).toggleStyle(.switch).tint(Theme.brand)
    }
}

/// Swatches, and the system's picker for every other color.
struct ColorRow: View {
    var body: some View {
        let palette = Palette.shared
        let own = !Palette.presets.contains { $0.0 == palette.choice }
        VStack(alignment: .leading, spacing: 12) {
            Text(t("Color"))
            HStack(spacing: 0) {
                ForEach(Palette.presets, id: \.0) { id, name in
                    Button { palette.choice = id } label: { swatch(Color(paint: Shades(id).brand), chosen: palette.choice == id) }
                        .buttonStyle(.plain)
                        .accessibilityLabel(t(name))
                        .accessibilityAddTraits(palette.choice == id ? .isSelected : [])
                        .help(t(name))
                    Spacer(minLength: 4)
                }
                ColorPicker(t("Any color"), selection: Binding(
                    get: { Color(paint: palette.shades.brand) }, set: { palette.choice = Paint.hex($0) }), supportsOpacity: false)
                    .labelsHidden()
                    .padding(4)
                    .overlay { if own { Capsule().strokeBorder(Theme.accent, lineWidth: 2).padding(-1) } }
                    .help(t("Any color"))
            }
        }
        .padding(.vertical, 4)
    }

    private func swatch(_ color: Color, chosen: Bool) -> some View {
        Circle().fill(color).frame(width: 28, height: 28)
            .padding(4)
            .overlay { if chosen { Circle().strokeBorder(color, lineWidth: 2) } }
            .contentShape(Circle())
    }
}
