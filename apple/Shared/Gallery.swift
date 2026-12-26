#if os(iOS)
import Photos
import UniformTypeIdentifiers

/// Moves received pictures and videos into Photos.
enum Gallery {
    static func takes(_ url: URL) -> Bool { kind(url) != nil && FileManager.default.fileExists(atPath: url.path) }

    private static func kind(_ url: URL) -> PHAssetResourceType? {
        guard !url.hasDirectoryPath, let type = UTType(filenameExtension: url.pathExtension) else { return nil }
        // Photos has no use for drawings.
        if type.conforms(to: .image) { return type.conforms(to: .svg) || type.conforms(to: .pdf) ? nil : .photo }
        return type.conforms(to: .movie) ? .video : nil
    }

    /// Whether it worked. If not, the file stays where it is.
    static func move(_ url: URL) async -> Bool {
        guard let kind = kind(url),
              await PHPhotoLibrary.requestAuthorization(for: .addOnly) == .authorized else { return false }
        do {
            try await PHPhotoLibrary.shared().performChanges {
                let options = PHAssetResourceCreationOptions()
                options.shouldMoveFile = true
                PHAssetCreationRequest.forAsset().addResource(with: kind, fileURL: url, options: options)
            }
            // Moving is only a hint, so make sure there is no second copy.
            try? FileManager.default.removeItem(at: url)
            return true
        } catch { return false }
    }
}
#endif
