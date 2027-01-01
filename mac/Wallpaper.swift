import AppKit

@MainActor final class Wallpaper: NSObject {
    private(set) var busy = false
    private(set) var refreshing = false
    private(set) var saved: Recipe?
    private(set) var paused = false
    private(set) var restorable = false
    var message: String?
    private let desktop: Desktop
    private let defaults: UserDefaults
    private var notify: () -> Void = {}

    func start(_ changed: @escaping () -> Void) {
        notify = changed
        let center = NotificationCenter.default
        center.addObserver(self, selector: #selector(tick), name: .NSSystemTimeZoneDidChange, object: nil)
        center.addObserver(self, selector: #selector(tick), name: .NSSystemClockDidChange, object: nil)
        center.addObserver(self, selector: #selector(tick), name: NSApplication.didChangeScreenParametersNotification, object: nil)
        let workspace = NSWorkspace.shared.notificationCenter
        workspace.addObserver(self, selector: #selector(tick), name: NSWorkspace.didWakeNotification, object: nil)
        workspace.addObserver(self, selector: #selector(spaceChanged), name: NSWorkspace.activeSpaceDidChangeNotification, object: nil)
        let timer = Timer.scheduledTimer(timeInterval: 900, target: self, selector: #selector(tick),
                                        userInfo: nil, repeats: true)
        timer.tolerance = 45
        refresh()
    }

    @objc private func tick() {
        refresh()
        notify()
    }

    @objc private func spaceChanged() {
        guard !busy, !refreshing else { return }
        checkDesktop()
        if saved != nil && !paused {
            do {
                if try desktop.syncSpaces() {
                    message = desktop.updateError?.localizedDescription
                } else {
                    refresh()
                }
            } catch { message = error.localizedDescription }
        }
        notify()
    }

    init(desktop: Desktop, defaults: UserDefaults = .standard) {
        self.defaults = defaults
        self.desktop = desktop
        super.init()
        checkDesktop()
    }

    func checkDesktop() {
        // A transient desktop mismatch should suspend updates without erasing the recipe.
        if !desktop.stillOurs() {
            saved = nil
        } else if saved == nil {
            saved = defaults.data(forKey: "painting").flatMap { try? JSONDecoder().decode(Recipe.self, from: $0) }
        }
        paused = saved != nil && defaults.bool(forKey: "paused")
        restorable = desktop.canRestore
    }

    private func clear() {
        saved = nil
        defaults.removeObject(forKey: "painting")
        restorable = false
        pause(false)
    }

    func pause(_ value: Bool) {
        paused = value
        defaults.set(value, forKey: "paused")
    }

    func refresh() {
        guard !busy, !refreshing else { return }
        checkDesktop()
        if let saved, !paused { paint(saved, automatic: true) }
    }

    func apply(_ recipe: Recipe) {
        guard !busy else { return }
        paint(recipe, automatic: false)
    }

    private func paint(_ recipe: Recipe, automatic: Bool) {
        let moment = Moment.local()
        let widest = NSScreen.screens.map { $0.frame.width * $0.backingScaleFactor }.max() ?? 2400
        let width = min(4096, max(2400, Int(widest)))
        if automatic { refreshing = true } else { busy = true }
        Task {
            defer {
                if automatic { refreshing = false } else { busy = false }
                notify()
            }
            do {
                let image = try await Task.detached(priority: automatic ? .utility : .userInitiated) {
                    try Engine.render(recipe, day: Double(moment.day) + moment.hour / 24,
                                      hour: moment.hour, sky: moment.sky, width: width)
                }.value
                if automatic {
                    guard !paused, !busy, saved == recipe else { return }
                    try desktop.refresh(image)
                } else {
                    try desktop.apply(image)
                    saved = recipe
                    defaults.set(try JSONEncoder().encode(recipe), forKey: "painting")
                    pause(false)
                }
                restorable = desktop.canRestore
                message = desktop.updateError?.localizedDescription
            } catch {
                message = error.localizedDescription
                checkDesktop()
            }
        }
    }

    func restore() {
        guard !busy else { return }
        do {
            try desktop.restore()
            clear()
            message = nil
        } catch { message = error.localizedDescription }
    }
}
