import AppKit

@main @MainActor enum Proof {
    static func main() async throws {
        setbuf(stdout, nil)
        let dest = URL(fileURLWithPath: CommandLine.arguments[1])
        let id = UUID().uuidString
        let prefs = UserDefaults(suiteName: id)!
        defer { prefs.removePersistentDomain(forName: id) }
        let root = dest.appendingPathComponent(id)
        defer { try? FileManager.default.removeItem(at: root) }
        let original = root.appendingPathExtension("jpg")
        try Data([1]).write(to: original)
        defer { try? FileManager.default.removeItem(at: original) }
        var current: URL? = original
        var writes = 0
        let desktop = Desktop(root: root) {
            [Desktop.Display(id: "fake", image: current, options: [:]) { url, _ in
                writes += 1
                current = url
            }]
        }
        let model = Wallpaper(desktop: desktop, defaults: prefs)
        precondition(!model.busy && writes == 0)
        model.apply(Recipe(landscape: .pond))
        while model.busy { try await Task.sleep(for: .milliseconds(20)) }
        precondition(writes == 1 && model.saved?.landscape == .pond)
        let relaunched = Wallpaper(desktop: desktop, defaults: prefs)
        precondition(relaunched.saved == model.saved)
        relaunched.pause(true)
        let pausedFrame = current
        current = nil
        relaunched.refresh()
        current = pausedFrame
        relaunched.refresh()
        precondition(relaunched.paused && !relaunched.refreshing && writes == 1)
        relaunched.pause(false)
        relaunched.refresh()
        precondition(!relaunched.busy && relaunched.refreshing)
        while relaunched.refreshing { try await Task.sleep(for: .milliseconds(20)) }
        precondition(writes == 2 && relaunched.saved?.landscape == .pond)
        let frame = current
        current = nil
        relaunched.refresh()
        precondition(!relaunched.refreshing && relaunched.saved == nil)
        current = original
        let recovered = Wallpaper(desktop: desktop, defaults: prefs)
        recovered.refresh()
        precondition(!recovered.refreshing && recovered.saved == nil && writes == 2)
        current = frame
        recovered.refresh()
        precondition(recovered.refreshing && recovered.saved == model.saved)
        while recovered.refreshing { try await Task.sleep(for: .milliseconds(20)) }
        precondition(writes == 3 && current != frame)
        recovered.restore()
        precondition(current == original && prefs.data(forKey: "painting") == nil)
        print("passed wallpaper isolation, pause, relaunch, refresh, recovery, manual replacement and restore")
    }
}
