import Foundation
import WidgetKit

struct WidgetTaskItem: Codable, Identifiable, Equatable {
    let id: UInt64
    let title: String
    let notes: String
    let due: String?
    let isOverdue: Bool
    let starred: Bool
    let flagColor: String?
    let flagName: String?
    let contextNames: [String]
    let isCompleted: Bool
    let importance: UInt8?
    let urgency: UInt8?
}

struct WidgetData: Codable, Equatable {
    let todayTasks: [WidgetTaskItem]
    let inboxTasks: [WidgetTaskItem]
    let todayCount: Int
    let inboxCount: Int
    let overdueCount: Int
    let completedCount: Int
    let lastUpdated: Date

    static let placeholder = WidgetData(
        todayTasks: [
            WidgetTaskItem(
                id: 1,
                title: "Review project milestones",
                notes: "Check deliverables and critical path",
                due: "Today",
                isOverdue: false,
                starred: true,
                flagColor: "blue",
                flagName: "Priority",
                contextNames: ["@Work"],
                isCompleted: false,
                importance: 85,
                urgency: 80
            ),
            WidgetTaskItem(
                id: 2,
                title: "Update team documentation",
                notes: "",
                due: "16:00",
                isOverdue: false,
                starred: false,
                flagColor: nil,
                flagName: nil,
                contextNames: ["@Office"],
                isCompleted: false,
                importance: 50,
                urgency: 45
            )
        ],
        inboxTasks: [
            WidgetTaskItem(
                id: 3,
                title: "Prepare sprint review",
                notes: "",
                due: nil,
                isOverdue: false,
                starred: false,
                flagColor: nil,
                flagName: nil,
                contextNames: [],
                isCompleted: false,
                importance: 60,
                urgency: 50
            )
        ],
        todayCount: 2,
        inboxCount: 1,
        overdueCount: 0,
        completedCount: 4,
        lastUpdated: Date()
    )
}

final class WidgetDataManager {
    static let shared = WidgetDataManager()
    static let appGroupID = "group.org.mlocraft.ios"
    static let fileName = "widget_data.json"
    static let dataKey = "mlocraft_widget_data_cache"

    weak var activeStore: WorkspaceStore?

    private var gregorianCalendar: Calendar {
        var cal = Calendar(identifier: .gregorian)
        cal.timeZone = .current
        return cal
    }

    var containerFolderURL: URL {
        if let groupURL = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: Self.appGroupID) {
            return groupURL
        }
        let folder = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first!
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return folder
    }

    var widgetDataFileURL: URL {
        containerFolderURL.appendingPathComponent(Self.fileName)
    }

    private var defaults: UserDefaults {
        UserDefaults(suiteName: Self.appGroupID) ?? .standard
    }

    func registerStore(_ store: WorkspaceStore) {
        activeStore = store
    }

    func unregisterStore() {
        activeStore = nil
    }

    func update(from snapshot: WorkspaceSnapshot) {
        let calendar = gregorianCalendar
        let startOfToday = calendar.startOfDay(for: .now)

        let contextMap = Dictionary(uniqueKeysWithValues: snapshot.contexts.map { ($0.id, $0.name) })
        let flagMap = Dictionary(uniqueKeysWithValues: snapshot.flags.map { ($0.id, $0) })

        func makeWidgetTask(_ task: TaskItem) -> WidgetTaskItem {
            let isOverdue: Bool
            if let dueDate = task.dueDate {
                isOverdue = calendar.startOfDay(for: dueDate) < startOfToday
            } else {
                isOverdue = false
            }

            let flag = task.flag.flatMap { flagMap[$0] }
            let contextNames = task.contexts.compactMap { contextMap[$0] }

            return WidgetTaskItem(
                id: task.id,
                title: task.title,
                notes: task.notes,
                due: task.due,
                isOverdue: isOverdue,
                starred: task.starred,
                flagColor: flag?.color,
                flagName: flag?.name,
                contextNames: contextNames,
                isCompleted: task.status == .completed,
                importance: task.importance,
                urgency: task.urgency
            )
        }

        let map = snapshot.byID
        let todayItems: [WidgetTaskItem] = snapshot.activeActions
            .compactMap { map[$0] }
            .filter { !$0.deleted && $0.status == .active }
            .prefix(20)
            .map { makeWidgetTask($0) }

        let inboxItems: [WidgetTaskItem] = snapshot.inboxTasks
            .compactMap { map[$0] }
            .filter { !$0.deleted && $0.status == .active }
            .prefix(20)
            .map { makeWidgetTask($0) }

        let data = WidgetData(
            todayTasks: todayItems,
            inboxTasks: inboxItems,
            todayCount: snapshot.todayCount,
            inboxCount: snapshot.inboxCount,
            overdueCount: snapshot.overdueCount,
            completedCount: snapshot.completedCount,
            lastUpdated: Date()
        )

        saveWidgetData(data)
    }

    func saveWidgetData(_ data: WidgetData) {
        do {
            let encoded = try JSONEncoder().encode(data)
            try encoded.write(to: widgetDataFileURL, options: .atomic)
            defaults.set(encoded, forKey: Self.dataKey)
        } catch {
            // Silently persist fallback
            if let encoded = try? JSONEncoder().encode(data) {
                defaults.set(encoded, forKey: Self.dataKey)
            }
        }
        reloadWidgets()
    }

    func loadWidgetData() -> WidgetData {
        if let fileBytes = try? Data(contentsOf: widgetDataFileURL),
           let decoded = try? JSONDecoder().decode(WidgetData.self, from: fileBytes) {
            return decoded
        }
        if let prefBytes = defaults.data(forKey: Self.dataKey),
           let decoded = try? JSONDecoder().decode(WidgetData.self, from: prefBytes) {
            return decoded
        }
        return .placeholder
    }

    func reloadWidgets() {
        #if canImport(WidgetKit)
        WidgetCenter.shared.reloadAllTimelines()
        #endif
    }

    @MainActor
    @discardableResult
    func completeTask(id: UInt64) -> Bool {
        if let store = activeStore {
            do { try store.reloadFromDiskIfChanged() }
            catch {
                store.errorMessage = error.localizedDescription
                return false
            }
            guard let task = store.snapshot.byID[id] else { return false }
            return store.complete(task)
        }

        let primaryURL = containerFolderURL.appendingPathComponent("workspace.json")
        guard FileManager.default.fileExists(atPath: primaryURL.path) else { return false }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let handle = primaryURL.path.withCString({ mlocraft_open($0, &rawError) }) else {
            if let rawError { mlocraft_string_free(rawError) }
            return false
        }
        defer { mlocraft_close(handle) }
        let parts = gregorianCalendar.dateComponents([.year, .month, .day], from: .now)
        let success = mlocraft_complete(handle, id, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &rawError)
        if let rawError { mlocraft_string_free(rawError) }
        guard success else { return false }

        var snapshotError: UnsafeMutablePointer<CChar>?
        if let pointer = mlocraft_snapshot(handle, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &snapshotError) {
            defer { mlocraft_string_free(pointer) }
            if let snapshot = try? JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(String(cString: pointer).utf8)) {
                update(from: snapshot)
            }
        }
        if let snapshotError { mlocraft_string_free(snapshotError) }

        return true
    }

    @MainActor
    @discardableResult
    func createTask(title: String, notes: String? = nil, due: Date? = nil, starred: Bool = false, reminder: Date? = nil) -> Bool {
        if let store = activeStore {
            var rawText = title
            if let notes, !notes.isEmpty { rawText += "\n" + notes }
            return store.createCapture(raw: rawText, title: title, parent: nil, start: nil,
                                       due: due, starred: starred, reminder: reminder)
        }

        // Standalone background execution
        let primaryURL = containerFolderURL.appendingPathComponent("workspace.json")
        var rawError: UnsafeMutablePointer<CChar>?
        guard let handle = primaryURL.path.withCString({ mlocraft_open($0, &rawError) }) else {
            if let rawError { mlocraft_string_free(rawError) }
            return false
        }
        defer { mlocraft_close(handle) }

        let dueStr: String? = due.map {
            let p = gregorianCalendar.dateComponents([.year, .month, .day], from: $0)
            return String(format: "%04d-%02d-%02d", p.year!, p.month!, p.day!)
        }
        let reminderStr: String? = reminder.map {
            let p = gregorianCalendar.dateComponents([.year, .month, .day, .hour, .minute, .second], from: $0)
            return String(format: "%04d-%02d-%02dT%02d:%02d:%02d", p.year!, p.month!, p.day!, p.hour!, p.minute!, p.second ?? 0)
        }

        struct Command: Encodable {
            let raw: String
            let title: String
            let parent: UInt64?
            let start: String?
            let due: String?
            let starred: Bool
            let reminder_at: String?
        }

        let cmd = Command(
            raw: title,
            title: title,
            parent: nil,
            start: nil,
            due: dueStr,
            starred: starred,
            reminder_at: reminderStr
        )

        guard let jsonBytes = try? JSONEncoder().encode(cmd),
              let jsonStr = String(data: jsonBytes, encoding: .utf8) else {
            return false
        }

        let created = jsonStr.withCString { mlocraft_capture_create(handle, $0, &rawError) }
        guard created else {
            if let rawError { mlocraft_string_free(rawError) }
            return false
        }

        // Refresh snapshot & widget data
        let parts = gregorianCalendar.dateComponents([.year, .month, .day], from: .now)
        if let pointer = mlocraft_snapshot(handle, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &rawError) {
            defer { mlocraft_string_free(pointer) }
            if let snap = try? JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(String(cString: pointer).utf8)) {
                update(from: snap)
            }
        }

        return true
    }
}
