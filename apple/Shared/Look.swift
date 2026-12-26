import SwiftUI

/// A flat color and what is written on it.
struct Look {
    let fill: Color
    let text: Color

    static var brand: Look { Look(fill: Theme.brand, text: Theme.onBrand) }
    static var soft: Look { Look(fill: Theme.soft, text: Theme.accent) }
    /// The dot's color, for every second symbol.
    static let warm = Look(fill: Color(paint: (Paint(0xFFF1D0), Paint(0x3A2F16))), text: Color(paint: (Paint(0x8A5A00), Shades.amber)))
    static let quiet = Look(fill: Color(paint: (Paint(0xE9EBF0), Paint(0x2A2D37))), text: Color(paint: (Paint(0x20232F), Paint(0xECEEF4))))
}

/// A symbol on a soft square.
struct Chip: View {
    let icon: String
    var look = Look.soft
    @ScaledMetric private var side: CGFloat

    init(_ icon: String, look: Look = .soft, size: CGFloat = Chip.row) {
        self.icon = icon
        self.look = look
        _side = ScaledMetric(wrappedValue: size, relativeTo: .body)
    }

    #if os(iOS)
    static let row = 42.0
    #else
    static let row = 32.0
    #endif

    var body: some View {
        Image(systemName: icon)
            .font(.system(size: side * 0.42, weight: .semibold))
            .foregroundStyle(look.text)
            .frame(width: side, height: side)
            .background(look.fill, in: RoundedRectangle(cornerRadius: side * 0.3, style: .continuous))
            .accessibilityHidden(true)
    }
}

struct Heading: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View { Text(text).font(.title3.weight(.semibold)).accessibilityAddTraits(.isHeader) }
}

/// Gives way a little under the finger.
struct Press: ButtonStyle {
    @AppStorage(Appearance.animationsKey) private var animations = true

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .scaleEffect(configuration.isPressed && animations ? 0.97 : 1)
            .opacity(configuration.isPressed ? 0.8 : 1)
            .animation(animations ? .snappy(duration: 0.2) : nil, value: configuration.isPressed)
    }
}

/// A big round-ended button.
struct Pill: ButtonStyle {
    var look = Look.brand
    var small = false
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        #if os(iOS)
        let height = small ? 40.0 : 54.0
        #else
        let height = small ? 28.0 : 38.0
        #endif
        configuration.label
            .font(small ? .subheadline.weight(.semibold) : .headline)
            .foregroundStyle(look.text)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 18)
            .frame(maxWidth: small ? nil : .infinity, minHeight: height)
            .background(look.fill, in: Capsule())
            .contentShape(Capsule())
            .opacity(!enabled ? 0.4 : configuration.isPressed ? 0.8 : 1)
            .scaleEffect(configuration.isPressed ? 0.98 : 1)
            .animation(.snappy(duration: 0.2), value: configuration.isPressed)
    }
}

extension View {
    /// A surface that lies on the canvas.
    func card(_ inset: CGFloat = 16) -> some View {
        padding(inset).frame(maxWidth: .infinity, alignment: .leading).surface()
    }

    func surface() -> some View {
        background {
            RoundedRectangle(cornerRadius: Theme.corner, style: .continuous).fill(Theme.card)
                .shadow(color: .black.opacity(0.05), radius: 14, y: 5)
        }
        .contentShape(RoundedRectangle(cornerRadius: Theme.corner))
    }

    /// The width that content has at most, in the middle of a page.
    func page() -> some View {
        padding(.horizontal, 20).padding(.top, 8).padding(.bottom, 28).frame(maxWidth: 1400).frame(maxWidth: .infinity)
    }
}

/// A panel with what belongs to it below, or beside it where there is room.
struct Hero<Picture: View, Words: View>: View {
    @ViewBuilder let picture: Picture
    @ViewBuilder let words: Words

    var body: some View {
        ViewThatFits(in: .horizontal) {
            HStack(spacing: 24) {
                picture.frame(width: 320)
                words.frame(minWidth: 220, idealWidth: 220, maxWidth: .infinity, alignment: .leading).padding(.trailing, 16)
            }
            VStack(spacing: 16) {
                picture
                words.frame(maxWidth: .infinity, alignment: .leading).padding(.horizontal, 10).padding(.bottom, 8)
            }
        }
        .padding(8)
        .surface()
    }
}

/// Between the rows of a card.
struct Line: View {
    var body: some View { Divider().padding(.leading, Chip.row + 12) }
}
