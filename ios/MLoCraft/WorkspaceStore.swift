import Foundation
import CryptoKit
import UserNotifications
import UIKit

@MainActor
final class WorkspaceStore: ObservableObject {
    @Published private(set) var snapshot = WorkspaceSnapshot.empty
    @Published var errorMessage: String?
    @Published var clipboard: ClipboardTask?
    @Published private(set) var syncStatus = "Not connected"
    @Published private(set) var syncLastRun: Date?
    @Published private(set) var syncPendingCount = 0
    /// Changes of this device that the server refused at the last synchronization.
    @Published private(set) var syncRejectedChanges: [SyncChange] = []
    /// Creates the HTTP transport for sync requests; tests substitute a mock session.
    var makeSyncTransport: (URL) throws -> SyncTransport = { try SyncTransport($0) }
    @Published private(set) var syncDevices: [SyncDevice] = []
    @Published private(set) var syncIsRunning = false
    private var handle: OpaquePointer?
    private var workspaceURL: URL?
    private var diskDigest: Data?
    var isReady: Bool { handle != nil }
    var syncConnected: Bool { SyncCredentials.serverURL != nil && SyncCredentials.token != nil }
    var syncServerAddress: String { SyncCredentials.serverURL?.absoluteString ?? "" }

    init() {
        TaskNotificationManager.shared.requestAuthorization()
        do {
            let legacyFolder = try FileManager.default.url(for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
            let folder: URL
            if ProcessInfo.processInfo.arguments.contains("-ui-testing") {
                folder = legacyFolder
            } else if let sharedFolder = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: WidgetDataManager.appGroupID) {
                folder = sharedFolder
                let oldFile = legacyFolder.appendingPathComponent("workspace.json")
                let sharedFile = folder.appendingPathComponent("workspace.json")
                if FileManager.default.fileExists(atPath: oldFile.path),
                   !FileManager.default.fileExists(atPath: sharedFile.path) {
                    try FileManager.default.copyItem(at: oldFile, to: sharedFile)
                    let oldBackup = URL(fileURLWithPath: oldFile.path + ".bak")
                    if FileManager.default.fileExists(atPath: oldBackup.path) {
                        try FileManager.default.copyItem(at: oldBackup, to: URL(fileURLWithPath: sharedFile.path + ".bak"))
                    }
                }
            } else {
                folder = legacyFolder
            }
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            let url: URL
            if ProcessInfo.processInfo.arguments.contains("-ui-testing") {
                let testing = folder.appendingPathComponent("UITests", isDirectory: true)
                try FileManager.default.createDirectory(at: testing, withIntermediateDirectories: true)
                url = testing.appendingPathComponent("workspace.json")
                if ProcessInfo.processInfo.arguments.contains("-ui-testing-reset") {
                    try? FileManager.default.removeItem(at: url)
                    try? FileManager.default.removeItem(atPath: url.path + ".bak")
                }
            } else {
                url = folder.appendingPathComponent("workspace.json")
            }
            workspaceURL = url
            var rawError: UnsafeMutablePointer<CChar>?
            handle = url.path.withCString { mlocraft_open($0, &rawError) }
            guard handle != nil else { throw bridgeError(rawError) }
            WidgetDataManager.shared.registerStore(self)
            try refresh()
        } catch { errorMessage = error.localizedDescription }
    }

    init(fileURL: URL) {
        workspaceURL = fileURL
        do {
            var rawError: UnsafeMutablePointer<CChar>?
            handle = fileURL.path.withCString { mlocraft_open($0, &rawError) }
            guard handle != nil else { throw bridgeError(rawError) }
            WidgetDataManager.shared.registerStore(self)
            try refresh()
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    deinit {
        WidgetDataManager.shared.unregisterStore()
        if let handle { mlocraft_close(handle) }
    }

    private func bridgeError(_ pointer: UnsafeMutablePointer<CChar>?) -> NSError {
        let message = pointer.map { String(cString: $0) } ?? "Unknown core error"
        if let pointer { mlocraft_string_free(pointer) }
        return NSError(domain: "MLoCraft", code: 1, userInfo: [NSLocalizedDescriptionKey: message])
    }

    private var gregorianCalendar: Calendar {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = .current
        return calendar
    }
    private var today: DateComponents { gregorianCalendar.dateComponents([.year, .month, .day], from: .now) }

    /// What an edit does with the time of a start or due date.
    enum TimeEdit {
        case keep, clear
        case set(Date)

        init(_ date: Date, isOn: Bool) { self = isOn ? .set(date) : .clear }
    }

    private func timeOption(_ edit: TimeEdit) -> String?? {
        switch edit {
        case .keep: return nil
        case .clear: return .some(nil)
        case .set(let date):
            let parts = gregorianCalendar.dateComponents([.hour, .minute], from: date)
            return .some(String(format: "%02d:%02d:00", parts.hour ?? 0, parts.minute ?? 0))
        }
    }

    func dateString(_ value: Date?) -> String? {
        guard let value else { return nil }
        let parts = gregorianCalendar.dateComponents([.year, .month, .day], from: value)
        guard let year = parts.year, let month = parts.month, let day = parts.day else { return nil }
        return String(format: "%04d-%02d-%02d", year, month, day)
    }

    var hasBackup: Bool {
        guard let workspaceURL else { return false }
        return FileManager.default.fileExists(atPath: workspaceURL.path + ".bak")
    }

    private func directory(_ name: String, in base: URL) throws -> URL {
        let url = base.appendingPathComponent(name, isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    func previewFile(_ url: URL) throws -> WorkspaceFileSummary {
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = url.path.withCString({ mlocraft_preview_file($0, &rawError) }) else {
            throw bridgeError(rawError)
        }
        defer { mlocraft_string_free(pointer) }
        return try JSONDecoder().decode(WorkspaceFileSummary.self, from: Data(String(cString: pointer).utf8))
    }

    func prepareImport(from source: URL) throws -> ImportPreview {
        guard let workspaceURL else { throw NSError(domain: "MLoCraft", code: 2, userInfo: [NSLocalizedDescriptionKey: "Workspace is unavailable"]) }
        let staging = try directory("ImportStaging", in: workspaceURL.deletingLastPathComponent())
        let destination = staging.appendingPathComponent(UUID().uuidString + ".json")
        let scoped = source.startAccessingSecurityScopedResource()
        defer { if scoped { source.stopAccessingSecurityScopedResource() } }
        try FileManager.default.copyItem(at: source, to: destination)
        do {
            return ImportPreview(stagedURL: destination, summary: try previewFile(destination))
        } catch {
            try? FileManager.default.removeItem(at: destination)
            throw error
        }
    }

    func discardImport(_ preview: ImportPreview) {
        try? FileManager.default.removeItem(at: preview.stagedURL)
    }

    func importWorkspace(_ preview: ImportPreview) {
        guard let workspaceURL else {
            errorMessage = "Recover the current workspace before importing another file."
            return
        }
        do {
            try reloadFromDiskIfChanged()
            guard let handle else { throw NSError(domain: "MLoCraft", code: 2, userInfo: [NSLocalizedDescriptionKey: "Workspace is unavailable"]) }
            let folder = workspaceURL.deletingLastPathComponent()
            let original = try directory("ImportedOriginals", in: folder)
                .appendingPathComponent(UUID().uuidString + ".json")
            try FileManager.default.moveItem(at: preview.stagedURL, to: original)
            if FileManager.default.fileExists(atPath: workspaceURL.path) {
                let previous = try directory("PreImportSnapshots", in: folder)
                    .appendingPathComponent(UUID().uuidString + ".json")
                try FileManager.default.copyItem(at: workspaceURL, to: previous)
            }
            var rawError: UnsafeMutablePointer<CChar>?
            guard original.path.withCString({ mlocraft_import_file(handle, $0, &rawError) }) else {
                throw bridgeError(rawError)
            }
            try refresh()
        } catch {
            try? refresh()
            errorMessage = error.localizedDescription
        }
    }

    func exportWorkspace() throws -> URL {
        try reloadFromDiskIfChanged()
        guard let handle else { throw NSError(domain: "MLoCraft", code: 2, userInfo: [NSLocalizedDescriptionKey: "Workspace is unavailable"]) }
        let cache = try FileManager.default.url(for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        let exports = try directory("Exports", in: cache)
        let destination = exports.appendingPathComponent("MLoCraft-\(UUID().uuidString).json")
        var rawError: UnsafeMutablePointer<CChar>?
        guard destination.path.withCString({ mlocraft_export_file(handle, $0, &rawError) }) else {
            throw bridgeError(rawError)
        }
        return destination
    }

    func backupSummary() throws -> WorkspaceFileSummary {
        guard let workspaceURL else { throw NSError(domain: "MLoCraft", code: 2, userInfo: [NSLocalizedDescriptionKey: "Workspace is unavailable"]) }
        return try previewFile(URL(fileURLWithPath: workspaceURL.path + ".bak"))
    }

    func restoreBackup() {
        guard let workspaceURL else { return }
        do {
            if FileManager.default.fileExists(atPath: workspaceURL.path) {
                let previous = try directory("PreRecoverySnapshots", in: workspaceURL.deletingLastPathComponent())
                    .appendingPathComponent(UUID().uuidString + ".json")
                try FileManager.default.copyItem(at: workspaceURL, to: previous)
            }
            var rawError: UnsafeMutablePointer<CChar>?
            guard let restored = workspaceURL.path.withCString({ mlocraft_restore_backup($0, &rawError) }) else {
                throw bridgeError(rawError)
            }
            if let handle { mlocraft_close(handle) }
            handle = restored
            try refresh()
            errorMessage = nil
        } catch {
            var rawError: UnsafeMutablePointer<CChar>?
            if let reopened = workspaceURL.path.withCString({ mlocraft_open($0, &rawError) }) {
                if let handle { mlocraft_close(handle) }
                handle = reopened
                try? refresh()
            } else if let rawError {
                mlocraft_string_free(rawError)
            }
            errorMessage = error.localizedDescription
        }
    }

    func refresh() throws {
        guard let handle else { return }
        let parts = today
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_snapshot(handle, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &rawError) else {
            throw bridgeError(rawError)
        }
        defer { mlocraft_string_free(pointer) }
        snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(String(cString: pointer).utf8))
        syncPendingCount = (try? readSyncInfo().pending_operations_count) ?? 0
        syncNotifications()
        WidgetDataManager.shared.update(from: snapshot)
        diskDigest = try currentDiskDigest()
    }

    private func currentDiskDigest() throws -> Data? {
        guard let workspaceURL else { return nil }
        guard FileManager.default.fileExists(atPath: workspaceURL.path) else { return nil }
        return Data(SHA256.hash(data: try Data(contentsOf: workspaceURL)))
    }

    func reloadFromDiskIfChanged() throws {
        let current = try currentDiskDigest()
        guard current != diskDigest, let workspaceURL else { return }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let reopened = workspaceURL.path.withCString({ mlocraft_open($0, &rawError) }) else {
            throw bridgeError(rawError)
        }
        if let handle { mlocraft_close(handle) }
        handle = reopened
        try refresh()
    }

    func syncNotifications() {
        for task in snapshot.tasks {
            if task.deleted || task.status != .active {
                TaskNotificationManager.shared.cancelNotification(for: task.id)
            } else if let rem = task.reminderAt, let dt = TaskItem.calendarDateTime(rem), dt > .now {
                TaskNotificationManager.shared.scheduleNotification(for: task)
            } else {
                TaskNotificationManager.shared.cancelNotification(for: task.id)
            }
        }
    }

    @discardableResult
    private func perform(_ operation: (OpaquePointer, UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>) -> Bool) -> Bool {
        do {
            try reloadFromDiskIfChanged()
            guard let handle else { return false }
            var rawError: UnsafeMutablePointer<CChar>?
            guard operation(handle, &rawError) else { throw bridgeError(rawError) }
            try refresh()
            return true
        } catch {
            try? refresh()
            errorMessage = error.localizedDescription
            return false
        }
    }

    @discardableResult
    func createTask(title: String, kind: TaskKind = .task, parent: UInt64? = nil, afterID: UInt64? = nil) -> UInt64? {
        var newID: UInt64 = 0
        let success = perform { handle, error in
            title.withCString {
                mlocraft_create_task(handle, parent ?? 0, kind.bridgeValue, $0, afterID ?? 0, &newID, error)
            }
        }
        return success ? newID : nil
    }

    /// Adds what other apps shared to the Inbox.
    func addSharedItems(from inbox: SharedInbox? = nil) {
        guard let inbox = inbox ?? SharedInbox() else { return }
        inbox.takeAll { item in
            guard let id = createTask(title: item.title, parent: snapshot.inbox) else { return false }
            if !item.notes.isEmpty, let task = snapshot.byID[id] {
                update(task, title: task.title, notes: item.notes, start: task.startDate, due: task.dueDate,
                       contexts: Set(task.contexts), flag: task.flag)
            }
            return true
        }
    }

    /// Adds reminders to the Inbox and returns the IDs of those it added.
    func importReminders(_ reminders: [ImportedReminder]) -> [String] {
        var added: [String] = []
        for reminder in reminders {
            let title = reminder.title.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !title.isEmpty, let id = createTask(title: title, parent: snapshot.inbox) else { continue }
            added.append(reminder.id)
            let alarm = reminder.alarm.flatMap { $0 > .now ? $0 : nil }
            guard !reminder.notes.isEmpty || reminder.due != nil || alarm != nil, let task = snapshot.byID[id] else { continue }
            update(task, title: title, notes: reminder.notes, start: nil, due: reminder.due,
                   dueTime: reminder.due.map { .init($0, isOn: reminder.dueHasTime) } ?? .keep,
                   contexts: Set(task.contexts), flag: task.flag, reminder: alarm)
        }
        return added
    }

    @discardableResult
    func create(title: String, kind: TaskKind = .task, parent: UInt64 = 0) -> Bool {
        createTask(title: title, kind: kind, parent: parent == 0 ? nil : parent) != nil
    }

    func previewCapture(_ raw: String) -> CapturePreview? {
        do { try reloadFromDiskIfChanged() } catch {
            errorMessage = error.localizedDescription
            return nil
        }
        guard let handle else { return nil }
        let parts = gregorianCalendar.dateComponents([.year, .month, .day, .hour, .minute, .second], from: .now)
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = raw.withCString({
            mlocraft_capture_preview_at(
                handle,
                $0,
                Int32(parts.year ?? 0),
                UInt32(parts.month ?? 0),
                UInt32(parts.day ?? 0),
                UInt32(parts.hour ?? 0),
                UInt32(parts.minute ?? 0),
                UInt32(parts.second ?? 0),
                &rawError
            )
        }) else {
            errorMessage = bridgeError(rawError).localizedDescription
            return nil
        }
        defer { mlocraft_string_free(pointer) }
        do {
            return try JSONDecoder().decode(CapturePreview.self, from: Data(String(cString: pointer).utf8))
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    @discardableResult
    func createCapture(raw: String, title: String, parent: UInt64?, start: Date?, due: Date?, starred: Bool, reminder: Date?) -> Bool {
        let reminderAt: String? = reminder.map {
            let parts = gregorianCalendar.dateComponents([.year, .month, .day, .hour, .minute, .second], from: $0)
            return String(format: "%04d-%02d-%02dT%02d:%02d:%02d",
                          parts.year!, parts.month!, parts.day!, parts.hour!, parts.minute!, parts.second ?? 0)
        }
        let command = CaptureCommand(raw: raw, title: title, parent: parent, start: dateString(start),
                                     due: dateString(due), starred: starred, reminderAt: reminderAt)
        do {
            let json = String(decoding: try JSONEncoder().encode(command), as: UTF8.self)
            let success = perform { handle, error in json.withCString { mlocraft_capture_create(handle, $0, error) } }
            if success {
                syncNotifications()
            }
            return success
        } catch {
            errorMessage = error.localizedDescription
            return false
        }
    }
    @discardableResult
    func edit(_ task: TaskItem, title: String, notes: String, due: Date?) -> Bool {
        let parts = due.map { gregorianCalendar.dateComponents([.year, .month, .day], from: $0) }
        return perform { handle, error in
            title.withCString { titlePointer in
                notes.withCString { notesPointer in
                    mlocraft_edit_details(handle, task.id, titlePointer, notesPointer,
                                          due != nil, Int32(parts?.year ?? 0), UInt32(parts?.month ?? 0), UInt32(parts?.day ?? 0), error)
                }
            }
        }
    }

    @discardableResult
    func renameTask(_ id: UInt64, title: String) -> Bool {
        guard let task = snapshot.byID[id], task.title != title else { return false }
        return perform { handle, error in
            title.withCString { titlePointer in
                task.notes.withCString { notesPointer in
                    mlocraft_edit(handle, id, titlePointer, notesPointer, error)
                }
            }
        }
    }
    @discardableResult
    func update(
        _ task: TaskItem,
        title: String,
        notes: String,
        start: Date?,
        due: Date?,
        startTime: TimeEdit = .keep,
        dueTime: TimeEdit = .keep,
        inheritDates: Bool? = nil,
        contexts: Set<UInt64>,
        flag: UInt64?,
        reminder: Date? = nil,
        clearReminder: Bool = false,
        importance: UInt8? = nil,
        urgency: UInt8? = nil,
        starred: Bool? = nil,
        effortPoints: UInt32? = nil,
        clearEffort: Bool = false,
        projectMode: String? = nil,
        recurrence: RecurrenceRuleItem? = nil,
        clearRecurrence: Bool = false,
        dependencies: [UInt64]? = nil,
        dependencyMode: String? = nil,
        dependencyDelayDays: UInt32? = nil,
        goal: String? = nil,
        hideInActions: Bool? = nil,
        textTags: [String]? = nil,
        timeRequiredMinutes: UInt32? = nil,
        clearTimeRequired: Bool = false,
        reviewDate: Date? = nil,
        clearReviewDate: Bool = false,
        reviewIntervalDays: UInt32? = nil,
        clearReviewInterval: Bool = false,
        kind: TaskKind? = nil
    ) -> Bool {
        let reminderString: String??
        if clearReminder {
            reminderString = .some(nil)
        } else if let reminder {
            let parts = gregorianCalendar.dateComponents([.year, .month, .day, .hour, .minute, .second], from: reminder)
            reminderString = .some(String(format: "%04d-%02d-%02dT%02d:%02d:%02d",
                                          parts.year!, parts.month!, parts.day!, parts.hour!, parts.minute!, parts.second ?? 0))
        } else {
            reminderString = nil
        }

        let effortOption: UInt32??
        if clearEffort {
            effortOption = .some(nil)
        } else if let effortPoints {
            effortOption = .some(effortPoints)
        } else {
            effortOption = nil
        }

        let recurrenceOption: RecurrenceRuleItem??
        if clearRecurrence {
            recurrenceOption = .some(nil)
        } else if let recurrence {
            recurrenceOption = .some(recurrence)
        } else {
            recurrenceOption = nil
        }

        let timeRequiredOption: UInt32??
        if clearTimeRequired {
            timeRequiredOption = .some(nil)
        } else if let timeRequiredMinutes {
            timeRequiredOption = .some(timeRequiredMinutes)
        } else {
            timeRequiredOption = nil
        }

        let reviewDateOption: String??
        if clearReviewDate {
            reviewDateOption = .some(nil)
        } else if let reviewDate {
            reviewDateOption = .some(dateString(reviewDate))
        } else {
            reviewDateOption = nil
        }

        let reviewIntervalOption: UInt32??
        if clearReviewInterval {
            reviewIntervalOption = .some(nil)
        } else if let reviewIntervalDays {
            reviewIntervalOption = .some(reviewIntervalDays)
        } else {
            reviewIntervalOption = nil
        }

        let command = TaskEditCommand(
            title: title,
            notes: notes,
            start: dateString(start),
            due: dateString(due),
            start_time: timeOption(startTime),
            due_time: timeOption(dueTime),
            inherit_dates: inheritDates,
            contexts: contexts.sorted(),
            flag: flag,
            reminder_at: reminderString,
            importance: importance,
            urgency: urgency,
            starred: starred,
            effort_points: effortOption,
            project_mode: projectMode,
            recurrence: recurrenceOption,
            dependencies: dependencies,
            dependency_mode: dependencyMode,
            dependency_delay_days: dependencyDelayDays,
            goal: goal,
            hide_in_actions: hideInActions,
            text_tags: textTags,
            time_required_minutes: timeRequiredOption,
            review_date: reviewDateOption,
            review_interval_days: reviewIntervalOption,
            kind: kind
        )
        do {
            let json = String(decoding: try JSONEncoder().encode(command), as: UTF8.self)
            let success = perform { handle, error in
                json.withCString { mlocraft_update_task(handle, task.id, $0, error) }
            }
            if success {
                if clearReminder {
                    TaskNotificationManager.shared.cancelNotification(for: task.id)
                }
            }
            return success
        } catch {
            errorMessage = error.localizedDescription
            return false
        }
    }

    @discardableResult
    func saveView(id: UInt64?, name: String, onlyNextActions: Bool, group: String? = nil, order: Int32? = nil, filter: ViewFilter? = nil) -> UInt64? {
        struct ViewEditCommand: Encodable {
            let id: UInt64?
            let name: String
            let only_next_actions: Bool
            let group: String?
            let order: Int32?
            let filter: ViewFilter?
        }
        let command = ViewEditCommand(id: id, name: name, only_next_actions: onlyNextActions, group: group, order: order, filter: filter)
        do {
            let json = String(decoding: try JSONEncoder().encode(command), as: UTF8.self)
            var outID: UInt64 = 0
            let success = perform { handle, error in
                json.withCString { mlocraft_save_view(handle, $0, &outID, error) }
            }
            return success ? outID : nil
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    @discardableResult
    func deleteView(id: UInt64) -> Bool {
        perform { mlocraft_delete_saved_view($0, id, $1) }
    }

    /// Saves all the formatting rules in their order.
    @discardableResult
    func saveFormattingRules(_ rules: [FormattingRule]) -> Bool {
        do {
            let json = String(decoding: try JSONEncoder().encode(rules), as: UTF8.self)
            return perform { handle, error in
                json.withCString { mlocraft_set_formatting_rules(handle, $0, error) }
            }
        } catch {
            errorMessage = error.localizedDescription
            return false
        }
    }

    @discardableResult
    func saveDashboard(_ dashboard: Dashboard) -> UInt64? {
        var edited = dashboard
        for index in edited.panes.indices { edited.panes[index].taskIDs = nil }
        do {
            let json = String(decoding: try JSONEncoder().encode(edited), as: UTF8.self)
            var id: UInt64 = 0
            let success = perform { handle, error in
                json.withCString { mlocraft_save_dashboard(handle, $0, &id, error) }
            }
            return success ? id : nil
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    @discardableResult
    func deleteDashboard(id: UInt64) -> Bool {
        perform { mlocraft_delete_dashboard($0, id, $1) }
    }

    @discardableResult
    func moveTask(_ id: UInt64, toPane pane: Int, of dashboard: UInt64) -> Bool {
        perform { mlocraft_move_task_to_pane($0, id, dashboard, pane, $1) }
    }

    /// Saves all the automations.
    @discardableResult
    func saveAutomations(_ rules: [AutomationRule]) -> Bool {
        do {
            let json = String(decoding: try JSONEncoder().encode(rules), as: UTF8.self)
            return perform { handle, error in
                json.withCString { mlocraft_set_automations(handle, $0, error) }
            }
        } catch {
            errorMessage = error.localizedDescription
            return false
        }
    }

    @discardableResult
    func emptyTrash() -> UInt64 {
        var count: UInt64 = 0
        let success = perform { mlocraft_empty_trash($0, &count, $1) }
        return success ? count : 0
    }

    @discardableResult
    func archiveCompleted() -> UInt64 {
        var count: UInt64 = 0
        let success = perform { mlocraft_archive_completed($0, &count, $1) }
        return success ? count : 0
    }

    private func archiveOptionsJSON(olderThanDays: Int?, requireAllSubtasksCompleted: Bool) throws -> String {
        struct Options: Encodable {
            let completed_before: String?
            let require_all_subtasks_completed: Bool
            let purge_permanently = true
        }
        let cutoff = olderThanDays.flatMap { days in
            days > 0 ? gregorianCalendar.date(byAdding: .day, value: -days, to: Date()) : nil
        }
        let options = Options(completed_before: dateString(cutoff), require_all_subtasks_completed: requireAllSubtasksCompleted)
        return String(decoding: try JSONEncoder().encode(options), as: UTF8.self)
    }

    func archivePreview(olderThanDays: Int?, requireAllSubtasksCompleted: Bool) throws -> UInt64 {
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        let json = try archiveOptionsJSON(olderThanDays: olderThanDays, requireAllSubtasksCompleted: requireAllSubtasksCompleted)
        var count: UInt64 = 0
        var rawError: UnsafeMutablePointer<CChar>?
        guard json.withCString({ mlocraft_archive_preview(handle, $0, &count, &rawError) }) else {
            throw bridgeError(rawError)
        }
        return count
    }

    @discardableResult
    func archiveCompleted(olderThanDays: Int?, requireAllSubtasksCompleted: Bool) -> UInt64? {
        do {
            let json = try archiveOptionsJSON(olderThanDays: olderThanDays, requireAllSubtasksCompleted: requireAllSubtasksCompleted)
            var count: UInt64 = 0
            let success = perform { handle, error in
                json.withCString { mlocraft_archive_with_options(handle, $0, &count, error) }
            }
            return success ? count : nil
        } catch {
            errorMessage = error.localizedDescription
            return nil
        }
    }

    @discardableResult
    func move(_ task: TaskItem, to parent: UInt64?) -> Bool {
        perform { mlocraft_move_task($0, task.id, parent ?? 0, $1) }
    }

    @discardableResult
    func moveTasks(_ ids: [UInt64], to parent: UInt64?) -> Bool {
        guard !ids.isEmpty else { return true }
        return perform { handle, error in
            ids.withUnsafeBufferPointer { buffer in
                mlocraft_move_tasks(handle, buffer.baseAddress, buffer.count, parent ?? 0, error)
            }
        }
    }

    @discardableResult
    func duplicate(_ task: TaskItem) -> UInt64? {
        var newID: UInt64 = 0
        let success = perform { mlocraft_duplicate_task($0, task.id, &newID, $1) }
        return success ? newID : nil
    }

    /// Copies a branch and moves its dates with the anchor, which gets the given date.
    func cloneFromTemplate(_ task: TaskItem, anchor: TemplateAnchor, date: Date) -> UInt64? {
        var newID: UInt64 = 0
        let parts = gregorianCalendar.dateComponents([.year, .month, .day], from: date)
        let success = perform {
            mlocraft_clone_from_template($0, task.id, anchor.rawValue, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &newID, $1)
        }
        return success ? newID : nil
    }

    @discardableResult
    private func duplicate(_ taskID: UInt64, at targetID: UInt64, asChild: Bool) -> UInt64? {
        var newID: UInt64 = 0
        let success = perform { mlocraft_duplicate_task_at($0, taskID, targetID, asChild, &newID, $1) }
        return success ? newID : nil
    }

    func copyToClipboard(_ task: TaskItem) {
        copyToClipboard([task.id])
    }

    func cutToClipboard(_ task: TaskItem) {
        cutToClipboard([task.id])
    }

    func copyToClipboard(_ ids: [UInt64]) {
        clipboard = ClipboardTask(taskIDs: clipboardRoots(ids), mode: .copy)
    }

    func cutToClipboard(_ ids: [UInt64]) {
        clipboard = ClipboardTask(taskIDs: clipboardRoots(ids), mode: .cut)
    }

    private func clipboardRoots(_ ids: [UInt64]) -> [UInt64] {
        let selected = Set(ids)
        return ids.filter { id in
            guard snapshot.byID[id] != nil else { return false }
            var parent = snapshot.byID[id]?.parent
            while let ancestor = parent {
                if selected.contains(ancestor) { return false }
                parent = snapshot.byID[ancestor]?.parent
            }
            return true
        }
    }

    func clearClipboard() {
        clipboard = nil
    }

    @discardableResult
    func pasteAsSibling(of target: TaskItem) -> Bool {
        guard let clip = clipboard, !clip.taskIDs.isEmpty else { return false }
        if clip.mode == .copy {
            var anchor = target.id
            for id in clip.taskIDs {
                guard let newID = duplicate(id, at: anchor, asChild: false) else { return false }
                anchor = newID
            }
            return true
        } else {
            let success = moveTasks(clip.taskIDs, to: target.parent)
            if success {
                clipboard = nil
            }
            return success
        }
    }

    @discardableResult
    func pasteAsChild(of target: TaskItem) -> Bool {
        guard let clip = clipboard, !clip.taskIDs.isEmpty else { return false }
        if clip.mode == .copy {
            for id in clip.taskIDs {
                guard duplicate(id, at: target.id, asChild: true) != nil else { return false }
            }
            return true
        } else {
            let success = moveTasks(clip.taskIDs, to: target.id)
            if success {
                clipboard = nil
            }
            return success
        }
    }

    @discardableResult
    func reorder(_ id: UInt64, relativeTo target: UInt64, before: Bool) -> Bool {
        perform { mlocraft_reorder_task($0, id, target, before, $1) }
    }

    func createContext(name: String) -> UInt64? {
        var id: UInt64 = 0
        let saved = perform { handle, error in
            name.withCString { mlocraft_create_context(handle, $0, &id, error) }
        }
        return saved ? id : nil
    }

    /// Nil removes the place.
    @discardableResult
    func setPlace(_ place: ContextPlace?, ofContext id: UInt64) -> Bool {
        perform {
            mlocraft_set_context_place($0, id, place?.point.latitude ?? 0, place?.point.longitude ?? 0, place?.radius ?? 0, $1)
        }
    }

    /// The actions that can be done at a point, most important first.
    func nearbyActions(at point: MapPoint) -> [UInt64] {
        guard let handle else { return [] }
        let parts = today
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_nearby_actions(handle, point.latitude, point.longitude, Int32(parts.year!),
                                                    UInt32(parts.month!), UInt32(parts.day!), &rawError) else {
            mlocraft_string_free(rawError)
            return []
        }
        defer { mlocraft_string_free(pointer) }
        return (try? JSONDecoder().decode([UInt64].self, from: Data(String(cString: pointer).utf8))) ?? []
    }

    func addDefaultFlags() {
        perform { mlocraft_add_default_flags($0, $1) }
    }
    @discardableResult
    func complete(_ task: TaskItem) -> Bool {
        let parts = today
        TaskNotificationManager.shared.cancelNotification(for: task.id)
        var rawActions: UnsafeMutablePointer<CChar>?
        defer { mlocraft_string_free(rawActions) }
        let success = perform { mlocraft_complete_with_actions($0, task.id, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), &rawActions, $1) }
        if success, let rawActions,
           let actions = try? JSONDecoder().decode([ExecutedAutomationAction].self, from: Data(String(cString: rawActions).utf8)) {
            TaskNotificationManager.shared.carryOut(actions)
        }
        return success
    }
    func star(_ task: TaskItem) { perform { mlocraft_star($0, task.id, !task.starred, $1) } }
    func trash(_ task: TaskItem) {
        let parts = today
        TaskNotificationManager.shared.cancelNotification(for: task.id)
        perform { mlocraft_trash($0, task.id, Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), $1) }
    }

    @discardableResult
    func trash(_ ids: [UInt64]) -> Bool {
        guard !ids.isEmpty else { return false }
        let parts = today
        let success = ids.withUnsafeBufferPointer { buffer in
            perform { handle, error in
                mlocraft_trash_many(handle, buffer.baseAddress, buffer.count,
                                    Int32(parts.year!), UInt32(parts.month!), UInt32(parts.day!), error)
            }
        }
        if success {
            ids.forEach { TaskNotificationManager.shared.cancelNotification(for: $0) }
        }
        return success
    }

    @discardableResult
    func undo() -> Bool { perform { mlocraft_undo($0, $1) } }

    @discardableResult
    func redo() -> Bool { perform { mlocraft_redo($0, $1) } }

    var canUndo: Bool {
        guard let handle else { return false }
        return mlocraft_can_undo(handle)
    }

    var canRedo: Bool {
        guard let handle else { return false }
        return mlocraft_can_redo(handle)
    }

    private func readSyncInfo() throws -> SyncInfo {
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_sync_info(handle, &rawError) else { throw bridgeError(rawError) }
        defer { mlocraft_string_free(pointer) }
        return try JSONDecoder().decode(SyncInfo.self, from: Data(String(cString: pointer).utf8))
    }

    private func readPendingOperations() throws -> [[String: Any]] {
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_pending_operations(handle, &rawError) else { throw bridgeError(rawError) }
        defer { mlocraft_string_free(pointer) }
        guard let operations = try JSONSerialization.jsonObject(with: Data(String(cString: pointer).utf8)) as? [[String: Any]] else {
            throw SyncFailure.invalidResponse
        }
        return operations
    }

    private func readPendingChanges() throws -> [SyncChange] {
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_pending_changes(handle, &rawError) else { throw bridgeError(rawError) }
        defer { mlocraft_string_free(pointer) }
        return try JSONDecoder().decode([SyncChange].self, from: Data(String(cString: pointer).utf8))
    }

    /// Takes the server's workspace instead of the changes it refused. Other changes stay queued.
    func discardRejectedChanges() async {
        guard !syncIsRunning, !syncRejectedChanges.isEmpty,
              let url = SyncCredentials.serverURL, let token = SyncCredentials.token else { return }
        syncIsRunning = true
        defer { syncIsRunning = false }
        do {
            try reloadFromDiskIfChanged()
            let info = try readSyncInfo()
            let path = "/api/v1/workspaces/\(info.workspace_id.uuidString.lowercased())/snapshot"
            let response = try syncDictionary(await makeSyncTransport(url).request(path, token: token))
            guard let remote = response["workspace"] as? [String: Any],
                  let cursor = response["server_cursor"] as? NSNumber else { throw SyncFailure.invalidResponse }
            // Only now that the replacement has arrived.
            try acknowledgeSyncOperations(syncRejectedChanges.map(\.op_id), cursor: info.server_cursor)
            try replaceSyncSnapshot(remote, cursor: cursor.uint64Value)
            syncRejectedChanges = []
            syncStatus = "Up to date"
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    private func exportSyncSnapshot() throws -> [String: Any] {
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        var rawError: UnsafeMutablePointer<CChar>?
        guard let pointer = mlocraft_export_snapshot(handle, &rawError) else { throw bridgeError(rawError) }
        defer { mlocraft_string_free(pointer) }
        guard let value = try JSONSerialization.jsonObject(with: Data(String(cString: pointer).utf8)) as? [String: Any] else {
            throw SyncFailure.invalidResponse
        }
        return value
    }

    private func syncDictionary(_ value: Any) throws -> [String: Any] {
        guard let dictionary = value as? [String: Any] else { throw SyncFailure.invalidResponse }
        return dictionary
    }

    /// Changes that are still queued are applied on top of the snapshot.
    private func replaceSyncSnapshot(_ value: [String: Any], cursor: UInt64) throws {
        try reloadFromDiskIfChanged()
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        let data = try JSONSerialization.data(withJSONObject: value)
        let json = String(decoding: data, as: UTF8.self)
        var rawError: UnsafeMutablePointer<CChar>?
        guard json.withCString({ mlocraft_replace_snapshot(handle, $0, cursor, &rawError) }) else {
            throw bridgeError(rawError)
        }
        try refresh()
    }

    private func acknowledgeSyncOperations(_ ids: [String], cursor: UInt64) throws {
        try reloadFromDiskIfChanged()
        guard let handle else { throw SyncFailure.server("Workspace is unavailable.") }
        let data = try JSONSerialization.data(withJSONObject: ids)
        let json = String(decoding: data, as: UTF8.self)
        var rawError: UnsafeMutablePointer<CChar>?
        guard json.withCString({ mlocraft_acknowledge_operations(handle, $0, cursor, &rawError) }) else {
            throw bridgeError(rawError)
        }
        syncPendingCount = try readSyncInfo().pending_operations_count
    }

    func connectSync(serverAddress: String, username: String, password: String, register: Bool) async {
        guard !syncIsRunning else { return }
        syncIsRunning = true
        syncStatus = "Connecting…"
        do {
            try reloadFromDiskIfChanged()
            guard let url = URL(string: serverAddress.trimmingCharacters(in: .whitespacesAndNewlines)) else {
                throw SyncFailure.invalidURL
            }
            let transport = try makeSyncTransport(url)
            let info = try readSyncInfo()
            let authPath = register ? "/api/v1/auth/register" : "/api/v1/auth/login"
            // Signing in with the device ID returns this device's own token, so no
            // separate session device is left behind on the server.
            let auth = try syncDictionary(await transport.request(authPath, method: "POST", body: [
                "username": username, "password": password,
                "device_id": info.device_id.uuidString.lowercased(),
                "device_name": UIDevice.current.name
            ]))
            guard let deviceToken = auth["token"] as? String else { throw SyncFailure.invalidResponse }

            guard let workspaces = try await transport.request("/api/v1/workspaces", token: deviceToken) as? [[String: Any]] else {
                throw SyncFailure.invalidResponse
            }
            if workspaces.isEmpty {
                // Take the snapshot and the IDs of the operations it contains together,
                // before the upload suspends. Edits made while the request is in flight are
                // not in the snapshot; they must stay queued and be pushed afterwards.
                let initialWorkspace = try exportSyncSnapshot()
                let uploadedOperationIDs = try readPendingOperations().compactMap { $0["op_id"] as? String }
                _ = try await transport.request("/api/v1/workspaces", method: "POST", token: deviceToken, body: [
                    "name": "My Workspace", "initial_workspace": initialWorkspace
                ])
                try acknowledgeSyncOperations(uploadedOperationIDs, cursor: info.server_cursor)
            } else {
                let matching = workspaces.first { ($0["workspace_id"] as? String)?.lowercased() == info.workspace_id.uuidString.lowercased() }
                if matching == nil {
                    guard snapshot.totalTasksCount == 0 else {
                        throw SyncFailure.server("This account has another workspace. Export or clear this device's data before joining it.")
                    }
                    guard try readPendingOperations().isEmpty else {
                        throw SyncFailure.server("Local changes are waiting to sync. Sync them before replacing this workspace snapshot.")
                    }
                    guard let remoteID = workspaces.first.flatMap({ $0["workspace_id"] as? String }) else { throw SyncFailure.invalidResponse }
                    let response = try syncDictionary(await transport.request("/api/v1/workspaces/\(remoteID)/snapshot", token: deviceToken))
                    guard let remote = response["workspace"] as? [String: Any],
                          let cursor = response["server_cursor"] as? NSNumber else { throw SyncFailure.invalidResponse }
                    try replaceSyncSnapshot(remote, cursor: cursor.uint64Value)
                }
            }
            try SyncCredentials.save(url: url, token: deviceToken)
            syncStatus = "Connected"
            syncIsRunning = false
            await syncNow()
        } catch {
            syncIsRunning = false
            syncStatus = "Connection failed"
            errorMessage = error.localizedDescription
        }
    }

    func syncNow() async {
        guard !syncIsRunning else { return }
        guard let url = SyncCredentials.serverURL, let token = SyncCredentials.token else {
            syncStatus = "Not connected"
            return
        }
        syncIsRunning = true
        syncStatus = "Syncing…"
        defer { syncIsRunning = false }
        var rejectedIDs: Set<String> = []
        var skippedCount: UInt64 = 0
        do {
            try reloadFromDiskIfChanged()
            let transport = try makeSyncTransport(url)
            var info = try readSyncInfo()
            let prefix = "/api/v1/workspaces/\(info.workspace_id.uuidString.lowercased())"
            let pending = try readPendingOperations()
            if !pending.isEmpty {
                let response = try syncDictionary(await transport.request("\(prefix)/push", method: "POST", token: token, body: [
                    "device_id": info.device_id.uuidString.lowercased(),
                    "base_cursor": info.server_cursor,
                    "operations": pending
                ]))
                let applied = response["applied_op_ids"] as? [String] ?? []
                try acknowledgeSyncOperations(applied, cursor: info.server_cursor)
                // Rejected changes stay queued, but must not stop this device from
                // receiving the changes of other devices: pull anyway and report them.
                rejectedIDs = Set((response["rejected_op_ids"] as? [String] ?? []).map { $0.lowercased() })
            }
            info = try readSyncInfo()
            var cursor = info.server_cursor
            while true {
                let response = try syncDictionary(await transport.request("\(prefix)/pull?cursor=\(cursor)&limit=500", token: token))
                if response["requires_snapshot"] as? Bool == true {
                    let snap = try syncDictionary(await transport.request("\(prefix)/snapshot", token: token))
                    guard let remote = snap["workspace"] as? [String: Any],
                          let value = snap["server_cursor"] as? NSNumber else { throw SyncFailure.invalidResponse }
                    try replaceSyncSnapshot(remote, cursor: value.uint64Value)
                    break
                }
                guard let operations = response["operations"] as? [[String: Any]],
                      let serverCursor = response["server_cursor"] as? NSNumber else { throw SyncFailure.invalidResponse }
                let hasMore = response["has_more"] as? Bool ?? false
                let nextCursor = hasMore ? cursor + UInt64(operations.count) : serverCursor.uint64Value
                guard !hasMore || !operations.isEmpty else { throw SyncFailure.invalidResponse }
                let json = String(decoding: try JSONSerialization.data(withJSONObject: operations), as: UTF8.self)
                var rawError: UnsafeMutablePointer<CChar>?
                var skipped: UInt64 = 0
                try reloadFromDiskIfChanged()
                guard let handle, json.withCString({ mlocraft_apply_remote_operations(handle, $0, nextCursor, !hasMore, &skipped, &rawError) }) else {
                    throw bridgeError(rawError)
                }
                skippedCount += skipped
                cursor = nextCursor
                if !hasMore { break }
            }
            try refresh()
            syncRejectedChanges = rejectedIDs.isEmpty ? [] : try readPendingChanges().filter { rejectedIDs.contains($0.op_id.lowercased()) }
            syncLastRun = .now
            syncStatus = "Up to date"
            if let warning = Self.syncWarning(rejected: rejectedIDs.count, skipped: skippedCount) {
                syncStatus = "Synced with warnings"
                errorMessage = warning
            }
            await loadSyncDevices()
        } catch {
            syncStatus = "Sync failed"
            errorMessage = error.localizedDescription
        }
    }

    /// Describes changes a sync could not exchange, or nil when there were none.
    nonisolated static func syncWarning(rejected: Int, skipped: UInt64) -> String? {
        var parts: [String] = []
        if rejected > 0 {
            parts.append(rejected == 1
                ? "The server rejected 1 local change. It remains queued on this device."
                : "The server rejected \(rejected) local changes. They remain queued on this device.")
        }
        if skipped > 0 {
            parts.append(skipped == 1
                ? "1 change from another device could not be applied here and was skipped."
                : "\(skipped) changes from other devices could not be applied here and were skipped.")
        }
        return parts.isEmpty ? nil : parts.joined(separator: " ")
    }

    func loadSyncDevices() async {
        guard let url = SyncCredentials.serverURL, let token = SyncCredentials.token else { return }
        do {
            let response = try await makeSyncTransport(url).request("/api/v1/devices", token: token)
            let data = try JSONSerialization.data(withJSONObject: response)
            syncDevices = try JSONDecoder().decode([SyncDevice].self, from: data)
        } catch {
            errorMessage = error.localizedDescription
        }
    }

    func disconnectSync() {
        SyncCredentials.clear()
        syncDevices = []
        syncRejectedChanges = []
        syncStatus = "Not connected"
    }
}
