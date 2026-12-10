import Foundation

/// Something shared from another app, which becomes a task in the Inbox.
struct SharedItem: Codable, Equatable {
    var title: String
    var notes: String

    /// Makes a task of what an app shares: its title, pieces of text and links.
    static func make(title: String?, texts: [String], links: [String]) -> SharedItem {
        func trimmed(_ text: String) -> String { text.trimmingCharacters(in: .whitespacesAndNewlines) }
        var lines = texts.flatMap { trimmed($0).components(separatedBy: .newlines) }
        var links = links
        var name = trimmed(title ?? "")
        // An app may give the title as the text, or the link as the text.
        if name.isEmpty { name = lines.first.map(trimmed) ?? "" }
        if name.isEmpty, !links.isEmpty { name = links.removeFirst() }
        if lines.first.map(trimmed) == name { lines.removeFirst() }
        let text = trimmed(lines.joined(separator: "\n"))
        let missing = links.filter { $0 != name && !text.contains($0) }
        return SharedItem(title: name, notes: ([text] + missing).filter { !$0.isEmpty }.joined(separator: "\n"))
    }
}

/// What the Share Extension leaves for the app, as files in the App Group. Only the app
/// changes the workspace: the two may run at the same time.
struct SharedInbox {
    let folder: URL

    init(folder: URL) { self.folder = folder }

    /// Nil when the build has no App Group.
    init?(appGroup: String = "group.org.mlocraft.ios") {
        guard let group = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: appGroup) else { return nil }
        folder = group.appendingPathComponent("SharedInbox", isDirectory: true)
    }

    func add(_ item: SharedItem, at date: Date = .now) throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        // The names sort by time.
        let name = String(format: "%015.0f-%@.json", date.timeIntervalSince1970 * 1000, UUID().uuidString)
        try JSONEncoder().encode(item).write(to: folder.appendingPathComponent(name), options: .atomic)
    }

    /// Hands over the items, oldest first. An item stays for the next time unless `save` returns true.
    func takeAll(_ save: (SharedItem) -> Bool) {
        let files = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
        for file in files.sorted(by: { $0.lastPathComponent < $1.lastPathComponent }) where file.pathExtension == "json" {
            guard let data = try? Data(contentsOf: file),
                  let item = try? JSONDecoder().decode(SharedItem.self, from: data) else { continue }
            if save(item) { try? FileManager.default.removeItem(at: file) }
        }
    }
}
