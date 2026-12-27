import Cocoa
import FinderSync
import UniformTypeIdentifiers
import os

/// Shows the menu chosen in Rightsmith when right-clicking in Finder.
@objc(FinderSync)
final class FinderSync: FIFinderSync {
    private let log = Logger(subsystem: "local.rightsmith", category: "finder")
    /// Finder hands back a copy of the clicked item that keeps only its tag: an index into this.
    private var shown: [Menu.Item] = []
    /// Finder can still report an older selection after a click on empty space.
    private var clickedBackground = false

    override init() {
        super.init()
        watchVolumes()
        let center = NSWorkspace.shared.notificationCenter
        for name in [NSWorkspace.didMountNotification, NSWorkspace.didUnmountNotification] {
            center.addObserver(self, selector: #selector(watchVolumes), name: name, object: nil)
        }
    }

    @objc private func watchVolumes() {
        let volumes = FileManager.default.mountedVolumeURLs(
            includingResourceValuesForKeys: nil, options: [.skipHiddenVolumes]) ?? []
        FIFinderSyncController.default().directoryURLs = Set(volumes + [URL(fileURLWithPath: "/")])
    }

    // MARK: - Building the menu

    override func menu(for menuKind: FIMenuKind) -> NSMenu? {
        let saved: Menu?
        do {
            saved = try Menu.load()
        } catch {
            log.error("Couldn't read the menu: \(error.localizedDescription, privacy: .public)")
            return nil
        }
        guard let saved, saved.enabled else { return nil }

        switch menuKind {
        case .contextualMenuForContainer:
            clickedBackground = true
            shown = saved.items.filter { $0.contexts.background }
        case .contextualMenuForItems:
            let targets = FIFinderSyncController.default().selectedItemURLs() ?? []
            guard !targets.isEmpty else { return nil }
            clickedBackground = false
            let kinds = targets.map(Kind.init)
            shown = saved.items.filter { item in kinds.allSatisfy { $0.shows(item) } }
        default:
            return nil
        }
        guard !shown.isEmpty else { return nil }

        let items = NSMenu(title: "")
        for (index, item) in shown.enumerated() {
            let entry = NSMenuItem(title: item.label, action: #selector(choose(_:)), keyEquivalent: "")
            entry.tag = index
            if saved.showIcons { entry.image = icon(for: item) }
            items.addItem(entry)
        }
        guard saved.grouped else { return items }

        let group = NSMenuItem(title: "My Actions", action: nil, keyEquivalent: "")
        group.submenu = items
        let menu = NSMenu(title: "")
        menu.addItem(group)
        return menu
    }

    private func icon(for item: Menu.Item) -> NSImage? {
        switch item.action {
        case .openApp:
            guard let app = application(for: item) else { return nil }
            let icon = NSWorkspace.shared.icon(forFile: app.path)
            icon.size = NSSize(width: 16, height: 16)
            return icon
        case .newFile: return NSImage(systemSymbolName: "doc.badge.plus", accessibilityDescription: nil)
        case .copyPath: return NSImage(systemSymbolName: "link", accessibilityDescription: nil)
        case .copyName: return NSImage(systemSymbolName: "character.cursor.ibeam", accessibilityDescription: nil)
        }
    }

    // MARK: - Running a choice

    @objc func choose(_ sender: NSMenuItem) {
        guard shown.indices.contains(sender.tag) else { return }
        let item = shown[sender.tag]
        let finder = FIFinderSyncController.default()
        let targets = clickedBackground
            ? [finder.targetedURL()].compactMap { $0 }
            : finder.selectedItemURLs() ?? []
        guard !targets.isEmpty else {
            log.error("Finder gave no target")
            return
        }
        switch item.action {
        case .openApp: open(targets, with: item)
        case .newFile: createFile(named: item.fileName ?? "untitled.txt", in: targets[0])
        case .copyPath: copy(targets.map(\.path))
        case .copyName: copy(targets.map(\.lastPathComponent))
        }
    }

    private func application(for item: Menu.Item) -> URL? {
        if let path = item.path, FileManager.default.fileExists(atPath: path) {
            return URL(fileURLWithPath: path)
        }
        return item.bundleId.flatMap { NSWorkspace.shared.urlForApplication(withBundleIdentifier: $0) }
    }

    private func open(_ targets: [URL], with item: Menu.Item) {
        guard let app = application(for: item) else {
            log.error("App not found")
            NSSound.beep()
            return
        }
        // Terminals run some files as scripts, so they only ever get real folders.
        let urls = item.terminal ? targets.filter { Kind($0) == .folder } : targets
        guard !urls.isEmpty else { return }
        let options = NSWorkspace.OpenConfiguration()
        options.activates = true
        NSWorkspace.shared.open(urls, withApplicationAt: app, configuration: options) { [log] _, error in
            if let error {
                log.error("Open failed: \(error.localizedDescription, privacy: .public)")
            } else {
                log.notice("Opened \(urls.count) item(s)")
            }
        }
    }

    private func createFile(named name: String, in folder: URL) {
        let base = (name as NSString).deletingPathExtension
        let ext = (name as NSString).pathExtension
        for number in 1...999 {
            let candidate = (number == 1 ? base : "\(base) \(number)") + (ext.isEmpty ? "" : ".\(ext)")
            let url = folder.appendingPathComponent(candidate)
            // O_EXCL: fail instead of touching a file that is already there.
            let descriptor = Darwin.open(url.path, O_CREAT | O_EXCL | O_WRONLY, 0o644)
            if descriptor >= 0 {
                close(descriptor)
                NSWorkspace.shared.activateFileViewerSelecting([url])
                log.notice("Created a file")
                return
            }
            guard errno == EEXIST else { break }
        }
        log.error("Couldn't create a file: \(String(cString: strerror(errno)), privacy: .public)")
        NSSound.beep()
    }

    private func copy(_ lines: [String]) {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(lines.joined(separator: "\n"), forType: .string)
    }
}

/// What was right-clicked. Bundles such as apps count as files, as they do in Finder.
enum Kind: Equatable {
    case folder
    case file(type: UTType?, ext: String)

    init(_ url: URL) {
        let values = try? url.resourceValues(forKeys: [.isDirectoryKey, .isPackageKey, .contentTypeKey])
        if values?.isDirectory == true, values?.isPackage != true {
            self = .folder
        } else {
            let ext = url.pathExtension.lowercased()
            self = .file(type: values?.contentType ?? UTType(filenameExtension: ext), ext: ext)
        }
    }

    /// `opens_extension` in `macos.rs` makes the same decision for the preview.
    func shows(_ item: Menu.Item) -> Bool {
        switch self {
        case .folder:
            return item.contexts.folders
        case let .file(type, ext):
            guard item.contexts.files, !item.terminal else { return false }
            guard item.onlyMatching else { return true }
            return item.extensions.contains(ext)
                || item.types.contains { id in UTType(id).map { type?.conforms(to: $0) == true } ?? false }
        }
    }
}
