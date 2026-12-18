import AppKit

final class Launcher: NSObject, NSApplicationDelegate {
    private var opened = false
    private func launch(_ args: [String]) {
        let task = Process()
        task.executableURL = Bundle.main.bundleURL.appendingPathComponent("Contents/Helpers/iva-view")
        task.arguments = args
        do { try task.run() } catch { NSApp.presentError(error) }
    }
    func application(_ application: NSApplication, open urls: [URL]) {
        for url in urls where url.isFileURL {
            opened = true
            launch([url.path])
        }
    }
    func applicationDidFinishLaunching(_ notification: Notification) {
        if !opened { launch(Array(CommandLine.arguments.dropFirst())) }
        NSApp.terminate(nil)
    }
}
let launcher = Launcher()
let app = NSApplication.shared
app.delegate = launcher
app.run()
