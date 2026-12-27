import SwiftUI

/// How a button or a symbol is colored.
struct Look {
    /// Nil for only a frame.
    var fill: Color?
    let text: Color

    /// What most people want next.
    static let main = Look(fill: Theme.amber, text: Color(paint: Shades.night))
    static var soft: Look { Look(text: Theme.accent) }
    /// The dot's color, for every second symbol.
    static let warm = Look(text: Theme.warm)
    static let quiet = Look(text: Theme.text)
}

/// A symbol at the start of a row.
struct Chip: View {
    let icon: String
    var look = Look.soft
    @ScaledMetric(relativeTo: .body) private var side = Chip.row

    init(_ icon: String, look: Look = .soft) {
        self.icon = icon
        self.look = look
    }

    #if os(iOS)
    static let row = 28.0
    #else
    static let row = 22.0
    #endif

    var body: some View {
        Image(systemName: icon)
            .font(.system(size: side * 0.72))
            .foregroundStyle(look.text)
            .frame(width: side, height: side)
            .accessibilityHidden(true)
    }
}

struct Heading: View {
    let text: String
    init(_ text: String) { self.text = text }
    var body: some View { Text(text).type(.heading).foregroundStyle(Theme.text).accessibilityAddTraits(.isHeader) }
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

/// A button. The amber one is what most people want next.
struct Pill: ButtonStyle {
    var look = Look.main
    var small = false
    @Environment(\.isEnabled) private var enabled

    func makeBody(configuration: Configuration) -> some View {
        #if os(iOS)
        let height = small ? 44.0 : 56.0
        #else
        let height = small ? 30.0 : 40.0
        #endif
        configuration.label
            .type(small ? .label : .row)
            .foregroundStyle(look.text)
            .multilineTextAlignment(.center)
            .padding(.horizontal, 18)
            .frame(maxWidth: small ? nil : .infinity, minHeight: height)
            .background { if let fill = look.fill { RoundedRectangle(cornerRadius: 6).fill(fill) } else { RoundedRectangle(cornerRadius: 6).strokeBorder(Theme.outline) } }
            .contentShape(Rectangle())
            .opacity(!enabled ? 0.4 : configuration.isPressed ? 0.8 : 1)
            .scaleEffect(configuration.isPressed ? 0.98 : 1)
            .animation(.snappy(duration: 0.2), value: configuration.isPressed)
    }
}

extension View {
    /// An area with a thin frame.
    func card(_ inset: CGFloat = 16) -> some View {
        padding(inset).frame(maxWidth: .infinity, alignment: .leading).surface()
    }

    func surface() -> some View {
        background(Theme.canvas, in: RoundedRectangle(cornerRadius: Theme.corner))
            .overlay { RoundedRectangle(cornerRadius: Theme.corner).strokeBorder(Theme.line).allowsHitTesting(false) }
            .contentShape(RoundedRectangle(cornerRadius: Theme.corner))
    }

    /// Up to the edges of the page.
    func bleed() -> some View { padding(.horizontal, -edge) }

    /// The width that content has at most, in the middle of a page.
    func page() -> some View {
        padding(.horizontal, edge).padding(.top, 8).padding(.bottom, 28).frame(maxWidth: 1000).frame(maxWidth: .infinity)
    }
}

/// How far everything stays from the edges.
#if os(iOS)
@MainActor let edge = UIDevice.current.userInterfaceIdiom == .pad ? 20.0 : 16
#else
let edge = 20.0
#endif

/// Rows between thin lines.
struct Rows<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        VStack(spacing: 0) {
            Line()
            Group(subviews: content) { rows in
                ForEach(rows) { row in
                    row.padding(.vertical, 14)
                    Line()
                }
            }
        }
        .buttonStyle(Press())
    }
}

/// Between rows, and around them.
struct Line: View {
    var body: some View { Rectangle().fill(Theme.line).frame(height: 1).accessibilityHidden(true) }
}

/// The page's name on the Mac, whose title bar has no room for a large one.
struct PageTitle: View {
    let text: String
    init(_ text: String) { self.text = text }

    var body: some View {
        #if os(macOS)
        Text(text).type(.large).foregroundStyle(Theme.text).accessibilityAddTraits(.isHeader)
        #endif
    }
}
