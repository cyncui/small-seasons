import AppKit
import ImageIO
import UniformTypeIdentifiers

@MainActor
final class Desktop {
    typealias Options = [NSWorkspace.DesktopImageOptionKey: Any]

    struct Display {
        let id: String
        let image: URL?
        let options: Options
        let set: (URL, Options) throws -> Void

        @MainActor static func primary() -> Display? {
            // NSScreen.main follows keyboard focus, which may be on another monitor.
            guard let screen = NSScreen.screens.first,
                  let number = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber,
                  let uuid = CGDisplayCreateUUIDFromDisplayID(number.uint32Value)?.takeRetainedValue()
            else { return nil }
            let workspace = NSWorkspace.shared
            return Display(
                id: CFUUIDCreateString(nil, uuid) as String,
                image: workspace.desktopImageURL(for: screen),
                options: workspace.desktopImageOptions(for: screen) ?? [:],
                set: { try workspace.setDesktopImageURL($0, for: screen, options: $1) }
            )
        }
    }

    enum Failure: LocalizedError {
        case noDisplay, changed, missingOriginal, invalidImage
        var errorDescription: String? {
            switch self {
            case .noDisplay: return "the primary display isn’t available."
            case .changed: return "the desktop changed. automatic updates have stopped."
            case .missingOriginal: return "the previous picture is unavailable. choose a wallpaper in System Settings."
            case .invalidImage: return "the new painting couldn’t be saved. your desktop is unchanged."
            }
        }
    }

    private struct Original: Codable {
        let url: URL
        let scaling: UInt?
        let clipping: Bool?
        let fill: Data?

        init?(_ screen: Display) {
            guard let image = screen.image, image.isFileURL else { return nil }
            url = image
            scaling = (screen.options[.imageScaling] as? NSNumber)?.uintValue
            clipping = (screen.options[.allowClipping] as? NSNumber)?.boolValue
            fill = (screen.options[.fillColor] as? NSColor).flatMap {
                try? NSKeyedArchiver.archivedData(withRootObject: $0, requiringSecureCoding: true)
            }
        }

        var available: Bool {
            url.isFileURL && FileManager.default.isReadableFile(atPath: url.path)
                && (try? url.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true
        }

        var options: Options {
            var result = Options()
            if let scaling { result[.imageScaling] = NSNumber(value: scaling) }
            if let clipping { result[.allowClipping] = NSNumber(value: clipping) }
            if let fill, let color = try? NSKeyedUnarchiver.unarchivedObject(ofClass: NSColor.self, from: fill) {
                result[.fillColor] = color
            }
            return result
        }
    }

    private struct Record: Codable {
        let id: UUID
        let original: Original?
    }

    private let root: URL
    private let display: () -> Display?
    private let files = FileManager.default

    convenience init() {
        let folder = URL.applicationSupportDirectory
            .appendingPathComponent(Bundle.main.bundleIdentifier ?? "Woodland")
            .appendingPathComponent("Wallpaper")
        self.init(root: folder, display: Display.primary)
    }

    init(root: URL, display: @escaping () -> Display?) {
        self.root = root
        self.display = display
    }

    private func folder(_ screen: Display) -> URL {
        root.appendingPathComponent(screen.id, isDirectory: true)
    }

    private func records(_ screen: Display) -> URL {
        folder(screen).appendingPathComponent("desktop.json")
    }

    private func picture(_ id: UUID, on screen: Display) -> URL {
        folder(screen).appendingPathComponent(id.uuidString + ".jpg")
    }

    private func active(_ screen: Display) -> Record? {
        guard let current = screen.image, current.isFileURL,
              let data = try? Data(contentsOf: records(screen)),
              let saved = try? JSONDecoder().decode([Record].self, from: data)
        else { return nil }
        return saved.first { picture($0.id, on: screen).standardizedFileURL == current.standardizedFileURL }
    }

    func stillOurs() -> Bool {
        guard let screen = display() else { return false }
        return active(screen) != nil
    }

    var canRestore: Bool {
        guard let screen = display() else { return false }
        return active(screen)?.original?.available == true
    }

    func restore() throws {
        guard let screen = display() else { throw Failure.noDisplay }
        guard let record = active(screen) else { throw Failure.changed }
        guard let previous = record.original, previous.available else { throw Failure.missingOriginal }
        try screen.set(previous.url, previous.options)
        try? files.removeItem(at: records(screen))
    }

    func apply(_ image: CGImage) throws {
        try install(image, automatic: false)
    }

    func refresh(_ image: CGImage) throws {
        try install(image, automatic: true)
    }

    private func install(_ image: CGImage, automatic: Bool) throws {
        guard let screen = display() else { throw Failure.noDisplay }
        let old = active(screen)
        if automatic && old == nil { throw Failure.changed }
        let previous = old == nil ? Original(screen) : old?.original
        let next = Record(id: UUID(), original: previous)
        let url = picture(next.id, on: screen)
        try files.createDirectory(at: folder(screen), withIntermediateDirectories: true)
        // Keep the active frame while preparing its successor. A fresh URL also
        // keeps the system from reusing a cached image from another hour.
        let keep = [screen.image, previous?.url].compactMap { $0?.standardizedFileURL }
        for entry in try files.contentsOfDirectory(at: folder(screen), includingPropertiesForKeys: nil)
            where entry.pathExtension == "jpg" && UUID(uuidString: entry.deletingPathExtension().lastPathComponent) != nil
                && !keep.contains(entry.standardizedFileURL) {
            try? files.removeItem(at: entry)
        }
        try save(image, to: url)
        // Journal both candidates across the non-atomic AppKit handoff. On
        // relaunch the display URL determines which one actually took effect.
        let candidates = [old, next].compactMap { $0 }
        try JSONEncoder().encode(candidates).write(to: records(screen), options: .atomic)
        guard let now = display(), now.id == screen.id, now.image == screen.image else { throw Failure.changed }
        try now.set(url, [.imageScaling: NSImageScaling.scaleProportionallyUpOrDown.rawValue,
                          .allowClipping: true])
        try? JSONEncoder().encode([next]).write(to: records(screen), options: .atomic)
    }

    private func save(_ image: CGImage, to url: URL) throws {
        let data = NSMutableData()
        guard let writer = CGImageDestinationCreateWithData(data, UTType.jpeg.identifier as CFString, 1, nil)
        else { throw Failure.invalidImage }
        CGImageDestinationAddImage(writer, image, [kCGImageDestinationLossyCompressionQuality: 0.96] as CFDictionary)
        guard CGImageDestinationFinalize(writer) else { throw Failure.invalidImage }
        try (data as Data).write(to: url, options: .atomic)
        guard let source = CGImageSourceCreateWithURL(url as CFURL, nil),
              let decoded = CGImageSourceCreateImageAtIndex(source, 0, [kCGImageSourceShouldCacheImmediately: true] as CFDictionary),
              CGImageSourceGetStatus(source) == .statusComplete,
              decoded.width == image.width, decoded.height == image.height
        else { throw Failure.invalidImage }
    }
}
