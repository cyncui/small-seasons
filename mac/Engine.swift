import Accelerate
import CoreGraphics
import Foundation
import ImageIO

enum Landscape: String, CaseIterable, Codable {
    case cedar, pond
}

enum Sky: String, CaseIterable, Codable {
    case clear, mist, rain
}

struct Recipe: Codable, Equatable {
    var landscape: Landscape = .cedar
    var pigment = 0.5
    var paper = 0.5
    var wetness = 0.5
    var brushwork = 0.5
    var softness = 0.5
    var warmth = 0.5
}

enum Engine {
    enum Failure: LocalizedError {
        case invalidInput, unavailableArt, drawing
        var errorDescription: String? {
            switch self {
            case .invalidInput: return "The painting settings are out of range."
            case .unavailableArt: return "A seasonal painting is missing or unreadable."
            case .drawing: return "Couldn’t finish the painting."
            }
        }
    }

    // Each plate is at full strength in the middle of its kō. The extra
    // November and January knots keep both colour and slope continuous at New Year.
    private static let seasons: [(day: Double, ko: Int)] = [
        (-32, 59), (2.5, 66), (87, 11), (127, 19), (180, 29),
        (232, 39), (298, 52), (308, 54), (333, 59), (367.5, 66)
    ]

    private static func ease(_ t: Double) -> Double {
        let x = min(1, max(0, t))
        return x * x * (3 - 2 * x)
    }

    // Two adjacent seasonal plates are reused for every step of a time or paint drag.
    private static let previews: NSCache<NSString, CGImage> = {
        let cache = NSCache<NSString, CGImage>()
        cache.totalCostLimit = 10 * 1024 * 1024
        cache.countLimit = 6
        return cache
    }()

    private static func plate(_ scene: Landscape, ko: Int, width: Int) throws -> CGImage {
        let key = "\(scene.rawValue)/\(ko)/\(width)" as NSString
        let cache = width <= 840 ? previews : nil
        if let hit = cache?.object(forKey: key) { return hit }
        let url = Bundle.main.url(forResource: String(ko), withExtension: "jpg",
                                  subdirectory: "Art/" + scene.rawValue)
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceThumbnailMaxPixelSize: width,
            kCGImageSourceShouldCacheImmediately: true
        ]
        guard let url, let source = CGImageSourceCreateWithURL(url as CFURL, nil),
              let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
        else { throw Failure.unavailableArt }
        cache?.setObject(image, forKey: key, cost: image.bytesPerRow * image.height)
        return image
    }

    // Box averages are used only to separate wash colour and brush detail.
    // The unadjusted painting passes through without filtering.
    private static func average(_ base: vImage_Buffer, radius: Int) throws -> vImage_Buffer {
        var input = base
        var output = try vImage_Buffer(width: Int(base.width), height: Int(base.height), bitsPerPixel: 32)
        let kernel = UInt32(radius * 2 + 1)
        guard vImageBoxConvolve_ARGB8888(&input, &output, nil, 0, 0, kernel, kernel, nil,
                                         vImage_Flags(kvImageEdgeExtend)) == kvImageNoError else {
            output.free()
            throw Failure.drawing
        }
        return output
    }

    static func render(_ recipe: Recipe, day: Double, hour: Double, sky: Sky, width: Int) throws -> CGImage {
        let levels = [recipe.pigment, recipe.paper, recipe.wetness, recipe.brushwork, recipe.softness, recipe.warmth]
        guard (1...8192).contains(width), day.isFinite, hour.isFinite,
              levels.allSatisfy({ (0...1).contains($0) }) else { throw Failure.invalidInput }
        let year = day.truncatingRemainder(dividingBy: 365)
        let date = year < 1 ? year + 365 : year
        let next = seasons.firstIndex { $0.day > date }!
        let a = seasons[next - 1], b = seasons[next]
        let blend = ease((date - a.day) / (b.day - a.day))
        let height = max(1, Int((Double(width) * 1552 / 2400).rounded()))
        let rect = CGRect(x: 0, y: 0, width: width, height: height)
        let bitmap = CGImageAlphaInfo.premultipliedLast.rawValue | CGBitmapInfo.byteOrder32Big.rawValue
        guard let space = CGColorSpace(name: CGColorSpace.sRGB),
              let canvas = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
                                     bytesPerRow: 0, space: space, bitmapInfo: bitmap),
              let data = canvas.data else { throw Failure.drawing }
        canvas.interpolationQuality = .high
        canvas.draw(try plate(recipe.landscape, ko: a.ko, width: width), in: rect)
        if blend > 0 {
            canvas.setAlpha(blend)
            canvas.draw(try plate(recipe.landscape, ko: b.ko, width: width), in: rect)
        }
        canvas.flush()
        let input = vImage_Buffer(data: data, height: vImagePixelCount(height),
                                  width: vImagePixelCount(width), rowBytes: canvas.bytesPerRow)
        try finish(input, recipe, date, hour, sky)
        guard let result = canvas.makeImage() else { throw Failure.drawing }
        return result
    }

    private typealias Ink = SIMD3<Float>

    // Neighbouring kō share the same plates. Tint the reflected light so their
    // colours remain distinct even when the underlying paint barely changes.
    private static func wash(_ ko: Int) -> Ink {
        switch ko {
        case 1, 14, 31, 40, 45, 57: return Ink(20, 9, -3)
        case 2, 6, 16, 19, 21, 25, 30, 43, 64, 67, 70: return Ink(-9, 12, -4)
        case 3, 13, 29, 33, 41, 49, 68: return Ink(-13, 2, 14)
        case 4, 12, 20, 36, 46, 53, 59: return Ink(-16, -12, 1)
        case 5, 22, 39, 44: return Ink(11, 15, 17)
        case 7, 24, 27, 35, 42, 47, 51, 54, 60, 69: return Ink(23, 6, -18)
        case 8, 11, 18, 23, 32, 38, 50, 55, 63, 72: return Ink(19, -6, 6)
        case 9, 26: return Ink(10, 16, -12)
        case 10, 48, 62: return Ink(4, -9, -16)
        case 15, 28, 34, 58: return Ink(7, -7, 18)
        case 17, 37, 52, 56, 61, 66, 71: return Ink(7, 19, 29)
        default: return .zero
        }
    }

    private static func finish(_ base: vImage_Buffer, _ recipe: Recipe, _ date: Double,
                               _ hour: Double, _ sky: Sky) throws {
        let width = Int(base.width), height = Int(base.height)
        let scale = Double(width) / 2400
        let wet = Float(recipe.wetness - 0.5)
        let brush = Float(recipe.brushwork - 0.5)
        let soft = Float(recipe.softness - 0.5)
        let tooth = Float(recipe.paper - 0.5)
        let warm = Float(recipe.warmth - 0.5)
        let medium = (wet != 0 || brush != 0) ? try average(base, radius: max(2, Int(10 * scale))) : nil
        defer { medium?.free() }
        let fine = (soft != 0 || tooth < 0) ? try average(base, radius: max(1, Int(3 * scale))) : nil
        defer { fine?.free() }

        // A clock-based northern seasonal approximation. Twilight is continuous
        // at midnight and remains available without location or connectivity.
        let phase = hour.truncatingRemainder(dividingBy: 24)
        let time = phase < 0 ? phase + 24 : phase
        let evening = time > 12
        let offset = abs(time - 12) - 6 - 1.23 * cos((date - 172) * 2 * .pi / 365)
        let night = Float(ease((offset + 1.8) / 3.3))
        let glow = Float(ease((offset + 3.4) / 3.0) * (1 - ease((offset + 0.4) / 1.7)))
        let season = Moment(day: Int(date), minute: 0).season
        let prior = wash(season.number == 1 ? 72 : season.number - 1)
        let light = prior + (wash(season.number) - prior) * Float(ease(date - Double(season.start)))
        let sun = evening ? Ink(1, 0.39, -0.35) : Ink(1, 0.28, 0.03)
        let rain: Float = sky == .rain ? 1 : 0
        let mist: Float = sky == .mist ? 1 : 0
        let saturation = Float(0.45 + 1.1 * recipe.pigment) * (1 - 0.17 * mist - 0.09 * rain - 0.32 * night)
        let gain = (1 - Ink(0.79, 0.72, 0.57) * night) * (1 - Ink(0.25, 0.19, 0.14) * rain)
        let angle = Float(sin((time - 12) * .pi / 12)) * (1 - night) * (1 - 0.55 * rain)
        let daylight = Ink(14, 1, -14) * angle + sun * (glow * 35 * (1 - 0.55 * rain))
        let warmth = Ink(25, 3, -31) * warm + daylight
        let air = Ink(223, 232, 230) * gain + Ink(7, 11, 21) * night
        let tint = light * (1 - 0.22 * night)
        let paper = Ink(0.28, 0.60, 0.12)
        func grey(_ v: Ink) -> Float { (v * paper).sum() }
        func rgb(_ p: UnsafeMutablePointer<UInt8>, _ i: Int) -> Ink {
            Ink(Float(p[i]), Float(p[i + 1]), Float(p[i + 2]))
        }
        for y in 0..<height {
            let row = (base.data + y * base.rowBytes).assumingMemoryBound(to: UInt8.self)
            let wide = medium.map { ($0.data + y * $0.rowBytes).assumingMemoryBound(to: UInt8.self) }
            let near = fine.map { ($0.data + y * $0.rowBytes).assumingMemoryBound(to: UInt8.self) }
            let elevation = 1 - Float(y) / Float(height)
            let haze = (mist * 0.47 + rain * 0.19) * (0.17 + 0.83 * elevation)
            for x in 0..<width {
                let i = x * 4
                let original = rgb(row, i)
                let brightness = grey(original)
                var colour = brightness + (original - brightness) * saturation
                if let wide {
                    let stroke = original - rgb(wide, i)
                    let value = grey(stroke)
                    colour += 0.9 * brush * stroke
                    colour -= (stroke - value) * (1.4 * wet)
                }
                if let near {
                    colour -= (original - rgb(near, i)) * (soft * 1.55)
                }
                if tooth > 0 {
                    var h = UInt32(truncatingIfNeeded: y * width + x) &* 2654435761
                    h = (h ^ (h >> 16)) &* 2246822519
                    colour += (Float(h >> 24) - 127) * (0.16 * tooth)
                } else if tooth < 0, let near {
                    colour += grey(original - rgb(near, i)) * tooth
                }
                let reflected = (0.14 + brightness / 290) * (0.68 + 0.32 * elevation)
                let beam = 1 + angle * (Float(x) / Float(width) - 0.5) * 0.17
                colour = (colour + warmth * reflected) * (gain * beam) + Ink(4, 7, 19) * night
                colour += tint * reflected
                colour += (air - colour) * haze
                let clipped = colour.clamped(lowerBound: .zero, upperBound: Ink(repeating: 255))
                row[i] = UInt8(clipped.x + 0.5)
                row[i+1] = UInt8(clipped.y + 0.5)
                row[i+2] = UInt8(clipped.z + 0.5)
            }
        }
    }
}
