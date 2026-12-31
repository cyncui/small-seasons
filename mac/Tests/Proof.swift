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
        var current: URL?
        var writes = 0
        let desktop = Desktop(root: root) {
            Desktop.Display(id: "fake", image: current, options: [:]) { url, _ in
                writes += 1
                current = url
            }
        }
        let model = Wallpaper(desktop: desktop, defaults: prefs)
        precondition(!model.busy && writes == 0)
        model.apply(Recipe(landscape: .pond))
        while model.busy { try await Task.sleep(for: .milliseconds(20)) }
        precondition(writes == 1 && model.saved?.landscape == .pond)
        let relaunched = Wallpaper(desktop: desktop, defaults: prefs)
        precondition(relaunched.saved == model.saved)
        relaunched.pause(true)
        relaunched.refresh()
        precondition(!relaunched.busy)
        relaunched.pause(false)
        relaunched.refresh()
        precondition(!relaunched.busy && relaunched.refreshing)
        while relaunched.refreshing { try await Task.sleep(for: .milliseconds(20)) }
        precondition(writes == 2 && relaunched.saved?.landscape == .pond)
        current = nil
        relaunched.refresh()
        precondition(!relaunched.busy && relaunched.saved == nil)
        print("passed wallpaper isolation, pause, relaunch, refresh and manual replacement")
    }
}
