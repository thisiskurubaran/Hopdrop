import SwiftUI

/// The app's own letters, large and light. Those that the font lacks come from the system's.
enum TextType {
    case display, large, title, heading, row, body, detail, note, label

    #if os(iOS)
    private var size: CGFloat {
        switch self {
        case .display: 58
        case .large: 38
        case .title: 26
        case .heading: 24
        case .row, .body: 17
        case .detail, .label: 15
        case .note: 13
        }
    }
    #else
    private var size: CGFloat {
        switch self {
        case .display: 56
        case .large: 34
        case .title: 23
        case .heading: 21
        case .row: 14
        case .body, .label: 13.5
        case .detail: 12.5
        case .note: 11.5
        }
    }
    #endif

    private var weight: String {
        switch self {
        case .display, .large, .title, .heading: "Light"
        case .row, .label: "Medium"
        case .body, .detail, .note: "Regular"
        }
    }

    private var style: Font.TextStyle {
        switch self {
        case .display, .large: .largeTitle
        case .title: .title
        case .heading: .title2
        case .row: .headline
        case .body: .body
        case .detail, .label: .subheadline
        case .note: .footnote
        }
    }

    var font: Font { .custom("HankenGrotesk-" + weight, size: size, relativeTo: style) }

    /// Joined or stacked scripts must not be squeezed.
    var tracking: CGFloat {
        guard t("Settings").unicodeScalars.allSatisfy({ $0.value < 0x530 }) else { return 0 }
        switch self {
        case .display: return -0.05 * size
        case .large: return -0.045 * size
        case .title, .heading: return -0.03 * size
        case .row: return -0.01 * size
        case .body, .detail, .note, .label: return 0
        }
    }
}

extension View {
    func type(_ type: TextType) -> some View { font(type.font).tracking(type.tracking) }
}

#if os(iOS)
/// The titles of the pages belong to the system, which takes only its own kind of font.
@MainActor
enum TitleFonts {
    static func apply() {
        let font = { (weight: String, size: CGFloat, style: UIFont.TextStyle) in
            UIFont(name: "HankenGrotesk-" + weight, size: size).map { UIFontMetrics(forTextStyle: style).scaledFont(for: $0) } ?? .preferredFont(forTextStyle: style)
        }
        let bar = UINavigationBar.appearance()
        bar.largeTitleTextAttributes = [
            .font: font("Light", 38, .largeTitle), .foregroundColor: UIColor(Theme.text), .kern: TextType.large.tracking,
        ]
        bar.titleTextAttributes = [.font: font("Medium", 17, .headline), .foregroundColor: UIColor(Theme.text)]
    }
}
#endif
