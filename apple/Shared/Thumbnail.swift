import QuickLookThumbnailing
import SwiftUI

/// A small picture of a file, or a symbol while there is none.
struct Thumbnail: View {
    let url: URL?
    let icon: String
    var look = Look.soft
    @Environment(\.displayScale) private var scale
    @State private var image: CGImage?

    var body: some View {
        Group {
            if let image {
                Image(decorative: image, scale: scale).resizable().scaledToFill()
                    .frame(width: Chip.row, height: Chip.row)
                    .clipShape(RoundedRectangle(cornerRadius: Chip.row * 0.3, style: .continuous))
            } else { Chip(icon, look: look) }
        }
        .accessibilityHidden(true)
        .task(id: url) {
            guard let url, !url.hasDirectoryPath else { image = nil; return }
            let open = url.startAccessingSecurityScopedResource()
            defer { if open { url.stopAccessingSecurityScopedResource() } }
            let request = QLThumbnailGenerator.Request(
                fileAt: url, size: CGSize(width: Chip.row, height: Chip.row), scale: scale, representationTypes: .thumbnail)
            image = try? await QLThumbnailGenerator.shared.generateBestRepresentation(for: request).cgImage
        }
    }
}
