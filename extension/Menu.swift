import Foundation

/// The menu saved by the app. Mirrors `src-tauri/src/config.rs`.
struct Menu: Decodable {
    var enabled: Bool
    var grouped: Bool
    var showIcons: Bool
    var items: [Item]

    struct Item: Decodable {
        var action: Action
        var label: String
        var contexts: Contexts
        var bundleId: String?
        var path: String?
        var terminal: Bool
        var onlyMatching: Bool
        var types: [String]
        var extensions: [String]
        var fileName: String?
    }

    struct Contexts: Decodable {
        var background: Bool
        var folders: Bool
        var files: Bool
    }

    enum Action: String, Decodable {
        case openApp, newFile, copyPath, copyName
    }

    /// The sandbox points `~` at the extension's own container, so ask for the real home folder.
    static var file: URL? {
        guard let home = getpwuid(getuid())?.pointee.pw_dir else { return nil }
        return URL(fileURLWithPath: String(cString: home))
            .appendingPathComponent("Library/Application Support/local.rightsmith/menu.json")
    }

    static func load() throws -> Menu? {
        guard let file, FileManager.default.fileExists(atPath: file.path) else { return nil }
        return try JSONDecoder().decode(Menu.self, from: Data(contentsOf: file))
    }
}
