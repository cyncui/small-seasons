import AppKit

let directory = URL(fileURLWithPath: CommandLine.arguments[1])
try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
let plate = NSImage(contentsOfFile: CommandLine.arguments[2])!
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let edge = points * scale
        let pixels = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: edge, pixelsHigh: edge,
                                       bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                                       colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: pixels)
        let context = NSGraphicsContext.current!.cgContext
        context.scaleBy(x: CGFloat(edge)/1024, y: CGFloat(edge)/1024)
        let tile = NSBezierPath(roundedRect: NSRect(x: 96, y: 96, width: 832, height: 832),
                                xRadius: 192, yRadius: 192)
        context.saveGState()
        context.setShadow(offset: CGSize(width: 0, height: -15), blur: 27, color: NSColor.black.withAlphaComponent(0.32).cgColor)
        NSColor.darkGray.setFill()
        tile.fill()
        context.restoreGState()
        tile.addClip()
        plate.draw(in: NSRect(x: -110, y: 96, width: 1287, height: 832))
        NSColor(calibratedRed: 0.04, green: 0.11, blue: 0.17, alpha: 0.32).setFill()
        tile.fill()
        NSColor.white.withAlphaComponent(0.35).setStroke()
        tile.lineWidth = 14
        tile.stroke()
        context.setShadow(offset: CGSize(width: 1, height: -8), blur: 22, color: NSColor.black.withAlphaComponent(0.5).cgColor)
        let leaf = NSBezierPath()
        leaf.move(to: NSPoint(x: 305, y: 356))
        leaf.curve(to: NSPoint(x: 750, y: 742), controlPoint1: NSPoint(x: 205, y: 676), controlPoint2: NSPoint(x: 580, y: 615))
        leaf.curve(to: NSPoint(x: 380, y: 294), controlPoint1: NSPoint(x: 770, y: 500), controlPoint2: NSPoint(x: 665, y: 194))
        leaf.curve(to: NSPoint(x: 602, y: 544), controlPoint1: NSPoint(x: 418, y: 394), controlPoint2: NSPoint(x: 537, y: 462))
        leaf.curve(to: NSPoint(x: 305, y: 356), controlPoint1: NSPoint(x: 510, y: 472), controlPoint2: NSPoint(x: 385, y: 455))
        NSColor(calibratedWhite: 1, alpha: 0.96).setFill()
        leaf.fill()
        NSBezierPath(ovalIn: NSRect(x: 246, y: 614, width: 138, height: 138)).fill()
        NSGraphicsContext.restoreGraphicsState()
        let suffix = scale == 1 ? "" : "@2x"
        let url = directory.appendingPathComponent("icon_\(points)x\(points)\(suffix).png")
        try pixels.representation(using: .png, properties: [:])!.write(to: url)
    }
}
