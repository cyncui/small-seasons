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

        @MainActor static func connected() -> [Display] {
            NSScreen.screens.compactMap(snapshot)
        }

        @MainActor private static func snapshot(_ screen: NSScreen) -> Display? {
            guard let number = screen.deviceDescription[NSDeviceDescriptionKey("NSScreenNumber")] as? NSNumber,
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
            case .noDisplay: return "No display is available."
            case .changed: return "The desktop changed. Its wallpaper was left alone."
            case .missingOriginal: return "The previous picture is unavailable. Choose a wallpaper in System Settings."
            case .invalidImage: return "The new painting couldn’t be saved. Your desktop is unchanged."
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
    private let displays: () -> [Display]
    private let files = FileManager.default
    private var frames: URL { root.appendingPathComponent("Frames", isDirectory: true) }
    private var latest: UUID?
    private(set) var updateError: Error?

    private func picture(_ id: UUID) -> URL {
        frames.appendingPathComponent(id.uuidString + ".jpg")
    }

    convenience init() {
        let folder = URL.applicationSupportDirectory
            .appendingPathComponent(Bundle.main.bundleIdentifier ?? "Woodland")
            .appendingPathComponent("Wallpaper")
        self.init(root: folder, displays: Display.connected)
    }

    init(root: URL, displays: @escaping () -> [Display]) {
        self.root = root
        self.displays = displays
    }

    private func records(_ id: String) -> URL {
        root.appendingPathComponent(id, isDirectory: true).appendingPathComponent("desktop.json")
    }

    private func record(_ id: String) -> Record? {
        guard let data = try? Data(contentsOf: records(id)) else { return nil }
        return (try? JSONDecoder().decode([Record].self, from: data))?.last
    }

    // A different Space can still point at an older frame or one inherited
    // from another monitor. Earlier builds used the display UUID as the folder.
    private func isFrame(_ image: URL?) -> Bool {
        guard let url = image?.standardizedFileURL, url.isFileURL, url.pathExtension == "jpg",
              UUID(uuidString: url.deletingPathExtension().lastPathComponent) != nil else { return false }
        let folder = url.deletingLastPathComponent()
        return folder == frames.standardizedFileURL ||
            (folder.deletingLastPathComponent().path == root.standardizedFileURL.path &&
             UUID(uuidString: folder.lastPathComponent) != nil)
    }

    private func original(_ screen: Display) -> Original? {
        guard isFrame(screen.image) else { return Original(screen) }
        let saved = record(screen.id)?.original
        if let url = saved?.url, isFrame(url) {
            return record(url.deletingLastPathComponent().lastPathComponent)?.original
        }
        return saved
    }

    private func managed(_ screen: Display) -> Bool {
        isFrame(screen.image) && record(screen.id) != nil
    }

    func stillOurs() -> Bool {
        displays().contains(where: managed)
    }

    var canRestore: Bool {
        displays().contains { isFrame($0.image) && original($0)?.available == true }
    }

    func restore() throws {
        let screens = displays()
        guard !screens.isEmpty else { throw Failure.noDisplay }
        let managed = screens.filter(self.managed)
        guard !managed.isEmpty else { throw Failure.changed }
        let targets = managed.compactMap { screen -> (Display, Original)? in
            guard let previous = original(screen), previous.available else { return nil }
            return (screen, previous)
        }
        guard !targets.isEmpty else { throw Failure.missingOriginal }
        for (screen, previous) in targets {
            try current(screen, allowing: previous.url).set(previous.url, previous.options)
            try? files.removeItem(at: records(screen.id))
        }
        latest = nil
    }

    func apply(_ image: CGImage) throws {
        try install(image, automatic: false)
    }

    func refresh(_ image: CGImage) throws {
        try install(image, automatic: true)
    }

    private func current(_ screen: Display, allowing target: URL) throws -> Display {
        guard let now = displays().first(where: { $0.id == screen.id }),
              now.image == screen.image || now.image == target else { throw Failure.changed }
        return now
    }

    private func install(_ image: CGImage, automatic: Bool) throws {
        let screens = displays()
        guard !screens.isEmpty else { throw Failure.noDisplay }
        if automatic && !screens.contains(where: managed) {
            throw Failure.changed
        }
        try files.createDirectory(at: frames, withIntermediateDirectories: true)
        let keep = screens.compactMap { $0.image?.standardizedFileURL }
        for entry in try files.contentsOfDirectory(at: frames, includingPropertiesForKeys: nil)
            where isFrame(entry) && !keep.contains(entry.standardizedFileURL) {
            try? files.removeItem(at: entry)
        }
        let id = UUID()
        try save(image, to: picture(id))
        try distribute(id, to: screens, automatic: automatic)
    }

    func syncSpaces() throws -> Bool {
        guard let latest, files.isReadableFile(atPath: picture(latest).path) else { return false }
        try distribute(latest, to: displays(), automatic: true)
        return true
    }

    private func distribute(_ id: UUID, to screens: [Display], automatic: Bool) throws {
        let url = picture(id)
        updateError = nil
        for screen in screens {
            if automatic && record(screen.id) != nil && (screen.image == url || !isFrame(screen.image)) { continue }
            do {
                try install(Record(id: id, original: original(screen)), on: screen)
                latest = id
            } catch { updateError = error }
        }
        if latest != id { throw updateError ?? Failure.changed }
    }

    private func install(_ next: Record, on screen: Display) throws {
        let url = picture(next.id)
        let journal = records(screen.id)
        try files.createDirectory(at: journal.deletingLastPathComponent(), withIntermediateDirectories: true)
        let previous = try? Data(contentsOf: journal)
        try JSONEncoder().encode([next]).write(to: journal, options: .atomic)
        do {
            let now = try current(screen, allowing: url)
            // macOS may have propagated the first screen's change to this one.
            if now.image != url {
                try now.set(url, [.imageScaling: NSImageScaling.scaleProportionallyUpOrDown.rawValue,
                                  .allowClipping: true])
            }
        } catch {
            if let previous { try? previous.write(to: journal, options: .atomic) }
            else { try? files.removeItem(at: journal) }
            throw error
        }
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
