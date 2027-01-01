import Accelerate
import AppKit

// Coffee 0.1.2 places the system menu material beside its Metal host.
@MainActor @_cdecl("ss_menu_radius")
public func menuRadius(_ host: NSView, _ radius: Double) {
  host.layer?.cornerRadius = radius
  for view in host.superview?.subviews ?? [] where view !== host {
    if #available(macOS 26, *), let glass = view as? NSGlassEffectView {
      glass.cornerRadius = radius
    } else if view is NSVisualEffectView {
      view.layer?.cornerRadius = radius
    }
  }
}

@MainActor @_cdecl("ss_menu_fade")
public func menuFade(_ host: NSView, _ open: Bool) {
  guard let panel = host.window, !reduceMotion() else { return }
  if open { panel.alphaValue = 0 }
  // Coffee releases a dismissed system menu after its 150 ms fade.
  NSAnimationContext.runAnimationGroup { context in
    context.duration = open ? 0.2 : 0.15
    context.timingFunction = CAMediaTimingFunction(name: .easeInEaseOut)
    panel.animator().alphaValue = open ? 1 : 0
  }
}

@MainActor @_cdecl("ss_reduce_motion")
public func reduceMotion() -> Bool {
  NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
}

@_cdecl("ss_render")
public func render(
  _ pond: Int32, _ day: Int32, _ minute: Int32, _ sky: Int32,
  _ knobs: UnsafePointer<Double>, _ width: Int32, _ height: Int32, _ out: UnsafeMutablePointer<UInt8>
) -> Int32 {
  return autoreleasepool {
    let recipe = recipeFor(pond, knobs)
    let hour = Double(minute) / 60
    guard
      let art = try? Engine.render(
        recipe, day: Double(day) + hour / 24, hour: hour,
        sky: sky == 1 ? .mist : sky == 2 ? .rain : .clear, width: Int(width)),
      art.width == width, art.height == height, let data = art.dataProvider?.data,
      let bytes = CFDataGetBytePtr(data)
    else { return 0 }
    var a = vImage_Buffer(
      data: UnsafeMutableRawPointer(mutating: bytes), height: vImagePixelCount(height), width: vImagePixelCount(width),
      rowBytes: art.bytesPerRow)
    var b = vImage_Buffer(data: out, height: vImagePixelCount(height), width: vImagePixelCount(width), rowBytes: Int(width) * 4)
    let result = vImagePermuteChannels_ARGB8888(&a, &b, [2, 1, 0, 3], 0)
    return result == kvImageNoError ? 1 : 0
  }
}

@_cdecl("ss_caption")
public func caption(
  _ day: Int32, _ minute: Int32, _ step: Int32, _ dst: UnsafeMutablePointer<CChar>
) -> Int32 {
  var m = Moment(day: Int(day), minute: Int(minute))
  if step != 0 { m.step(Int(step)) }
  let text = [m.season.title, m.date, String(m.season.number), m.time].joined(separator: "|")
  text.withCString { _ = strlcpy(dst, $0, 256) }
  return Int32(m.day)
}

private func recipeFor(_ pond: Int32, _ knobs: UnsafePointer<Double>) -> Recipe {
  Recipe(landscape: pond == 1 ? .pond : .cedar, pigment: knobs[0], paper: knobs[1],
         wetness: knobs[2], brushwork: knobs[3], softness: knobs[4], warmth: knobs[5])
}

@MainActor private let wallpaper = Wallpaper(desktop: Desktop())

@MainActor @_cdecl("ss_start")
public func start(_ changed: @escaping @convention(c) () -> Void) {
  wallpaper.start(changed)
}

@_cdecl("ss_now")
public func now(_ day: UnsafeMutablePointer<Int32>, _ minute: UnsafeMutablePointer<Int32>) {
  let time = Moment.local()
  day.pointee = Int32(time.day)
  minute.pointee = Int32(time.minute)
}

@MainActor @_cdecl("ss_status")
public func status(_ knobs: UnsafeMutablePointer<Double>, _ error: UnsafeMutablePointer<CChar>) -> Int32 {
  if !wallpaper.busy && !wallpaper.refreshing { wallpaper.checkDesktop() }
  var flags: Int32 = 0
  if let saved = wallpaper.saved {
    flags |= 1
    if saved.landscape == .pond { flags |= 2 }
    let values = [saved.pigment, saved.paper, saved.wetness, saved.brushwork, saved.softness, saved.warmth]
    for (i, value) in values.enumerated() { knobs[i] = value }
  }
  if wallpaper.paused { flags |= 4 }
  if wallpaper.restorable { flags |= 8 }
  if wallpaper.busy { flags |= 16 }
  (wallpaper.message ?? "").withCString { _ = strlcpy(error, $0, 256) }
  return flags
}

@MainActor @_cdecl("ss_apply")
public func apply(_ pond: Int32, _ knobs: UnsafePointer<Double>) {
  wallpaper.apply(recipeFor(pond, knobs))
}

@MainActor @_cdecl("ss_pause")
public func pause(_ paused: Int32) {
  wallpaper.pause(paused != 0)
  if paused == 0 { wallpaper.refresh() }
}

@MainActor @_cdecl("ss_restore")
public func restore() { wallpaper.restore() }

@MainActor @_cdecl("ss_dismiss")
public func dismiss() { wallpaper.message = nil }
