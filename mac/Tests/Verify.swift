import AppKit

@MainActor
private final class Fake {
    var id = "display-one"
    var url: URL?
    var options: Desktop.Options = [:]
    var onRead: (() -> Void)?
    var present = true
    var reject = false
    var writes = 0
    func target() -> Desktop.Display? {
        guard present else { return nil }
        onRead?()
        return Desktop.Display(id: id, image: url, options: options) { [self] path, settings in
            guard !reject else { throw CocoaError(.fileWriteUnknown) }
            writes += 1
            url = path
            options = settings
        }
    }
}

@main struct Verify {
    @MainActor static func main() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let original = root.appendingPathComponent("first photo.jpg")
        let replacement = root.appendingPathComponent("new photo.jpg")
        try Data([1,2,3]).write(to: original)
        try Data([7,8,9]).write(to: replacement)
        let ctx = CGContext(data: nil, width: 512, height: 384, bitsPerComponent: 8, bytesPerRow: 0,
                            space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue)!
        let frame = ctx.makeImage()!
        let fake = Fake()
        let external = Fake()
        external.id = "display-two"
        external.present = false
        func screens() -> [Desktop.Display] { [fake.target(), external.target()].compactMap { $0 } }
        let controller = Desktop(root: root, displays: screens)
        fake.url = original
        fake.options = [.imageScaling: NSImageScaling.scaleNone.rawValue, .allowClipping: false, .fillColor: NSColor.cyan]
        precondition(!controller.stillOurs() && !controller.canRestore)
        try controller.apply(frame)
        precondition(controller.stillOurs() && controller.canRestore)
        let first = fake.url!
        precondition(first != original && fake.options[.allowClipping] as? Bool == true)
        let newSession = Desktop(root: root, displays: screens)
        for _ in 1...6 { try newSession.refresh(frame) }
        let active = fake.url
        precondition(first != active)
        let jpgs = try FileManager.default.contentsOfDirectory(atPath: first.deletingLastPathComponent().path)
            .filter { $0.hasSuffix(".jpg") }
        precondition(jpgs.count <= 2)
        fake.reject = true
        do { try newSession.refresh(frame); fatalError() } catch is CocoaError {}
        precondition(newSession.stillOurs() && fake.url == active)
        do { try newSession.restore(); fatalError() } catch is CocoaError {}
        precondition(newSession.canRestore)
        fake.reject = false
        fake.id = "display-two"
        precondition(!controller.stillOurs())
        do { try controller.restore(); fatalError() } catch Desktop.Failure.changed {}
        fake.id = "display-one"
        try controller.restore()
        precondition(fake.url == original && !controller.stillOurs())
        precondition(fake.options[.allowClipping] as? Bool == false)
        precondition(fake.options[.imageScaling] as? UInt == NSImageScaling.scaleNone.rawValue)
        precondition(fake.options[.fillColor] as? NSColor == .cyan)
        try controller.apply(frame)
        let stale = fake.url
        external.url = replacement
        external.present = true
        try controller.refresh(frame)
        precondition(fake.url == external.url && external.writes == 1)
        let refreshed = fake.url
        let countBeforeSwitch = fake.writes
        external.url = stale
        let synced = try controller.syncSpaces()
        precondition(synced && external.url == refreshed && fake.writes == countBeforeSwitch)
        fake.present = false
        try controller.refresh(frame)
        fake.present = true
        try newSession.refresh(frame)
        precondition(fake.url == external.url && fake.url != refreshed)
        fake.url = original
        try newSession.refresh(frame)
        precondition(fake.url == original && external.url != original)
        try controller.apply(frame)
        precondition(fake.url == external.url)
        fake.reject = true
        let beforeFailure = fake.url
        try controller.refresh(frame)
        precondition(controller.updateError is CocoaError)
        precondition(fake.url == beforeFailure && external.url != beforeFailure)
        fake.reject = false
        _ = try controller.syncSpaces()
        precondition(fake.url == external.url && controller.updateError == nil)
        try newSession.restore()
        precondition(fake.url == original && external.url == replacement)
        external.present = false
        try controller.apply(frame)
        let count = fake.writes
        var reads = 0
        fake.onRead = {
            reads += 1
            if reads == 2 { fake.url = replacement }
        }
        do { try controller.refresh(frame); fatalError() } catch Desktop.Failure.changed {}
        fake.onRead = nil
        do { try controller.refresh(frame); fatalError() } catch Desktop.Failure.changed {}
        do { try controller.restore(); fatalError() } catch Desktop.Failure.changed {}
        precondition(fake.writes == count && fake.url == replacement && !controller.canRestore)
        try controller.apply(frame)
        try FileManager.default.removeItem(at: replacement)
        precondition(!controller.canRestore)
        do { try controller.restore(); fatalError() } catch Desktop.Failure.missingOriginal {}
        fake.present = false
        precondition(!controller.stillOurs())
        do { try controller.apply(frame); fatalError() } catch Desktop.Failure.noDisplay {}
        fake.present = true
        fake.url = nil
        try controller.apply(frame)
        try controller.refresh(frame)
        precondition(controller.stillOurs() && !controller.canRestore)
        do { try controller.restore(); fatalError() } catch Desktop.Failure.missingOriginal {}
        print("pass — fake display only, original/options, relaunch, repeated apply and refresh, bounded cache, missing display/image, OS rejection, monitor changes, stale Spaces, independent restore and manual wallpaper races")
    }
}
