import Foundation

enum TaskKind: String, Codable, CaseIterable {
    case task, project, folder
    var title: String {
        switch self {
        case .task: String(localized: "Task")
        case .project: String(localized: "Project")
        case .folder: String(localized: "Folder")
        }
    }
    var bridgeValue: UInt32 {
        switch self { case .task: 0; case .project: 1; case .folder: 2 }
    }
}

enum TaskStatus: String, Decodable { case active, completed, canceled }

struct RecurrenceRuleItem: Codable, Equatable {
    var frequency: String // "daily", "weekly", "monthly", "yearly", "after_completion"
    var every: UInt32
    var endType: String // "none", "occurrences", "until_date"
    var endOccurrences: UInt32?
    var endDate: String?
    var subtaskResetMode: String? // "none", "reset_all", "reset_if_all_completed"
    var trigger: String? // "on_parent_completion", "on_any_subtask_completed", "on_all_subtasks_completed"
    var createCompletedCopy: Bool?

    enum CodingKeys: String, CodingKey {
        case frequency, every
        case endType = "end_type"
        case endOccurrences = "end_occurrences"
        case endDate = "end_date"
        case subtaskResetMode = "subtask_reset_mode"
        case trigger
        case createCompletedCopy = "create_completed_copy"
    }

    var summary: String {
        let freqStr: String
        switch frequency {
        case "weekly": freqStr = every == 1 ? String(localized: "Weekly") : String(localized: "Every \(every) weeks")
        case "monthly": freqStr = every == 1 ? String(localized: "Monthly") : String(localized: "Every \(every) months")
        case "yearly": freqStr = every == 1 ? String(localized: "Yearly") : String(localized: "Every \(every) years")
        case "after_completion": freqStr = every == 1 ? String(localized: "1 day after completion") : String(localized: "\(every) days after completion")
        default: freqStr = every == 1 ? String(localized: "Daily") : String(localized: "Every \(every) days")
        }
        return freqStr
    }
}

struct CapturePreview: Decodable {
    let title: String
    let kind: TaskKind
    let contexts: [String]
    let start: String?
    let due: String?
    let starred: Bool
    let importance: UInt8
    let urgency: UInt8
    let reminderAt: String?
    enum CodingKeys: String, CodingKey {
        case title, kind, contexts, start, due, starred, importance, urgency
        case reminderAt = "reminder_at"
    }
}

struct TaskItem: Decodable, Identifiable {
    let id: UInt64
    let title: String
    let notes: String
    let parent: UInt64?
    let children: [UInt64]
    let kind: TaskKind
    let status: TaskStatus
    let start: String?
    let due: String?
    let contexts: [UInt64]
    let flag: UInt64?
    let starred: Bool
    let deleted: Bool
    let importance: UInt8?
    let urgency: UInt8?
    let reminderAt: String?
    let createdAt: String?
    let modifiedAt: String?
    let progress: Double?
    let recurrence: RecurrenceRuleItem?
    let dependencies: [UInt64]
    let dependencyMode: String
    let dependencyDelayDays: UInt32
    let projectMode: String
    let effortPoints: UInt32?
    let goal: String
    let hideInActions: Bool
    let textTags: [String]
    let timeRequiredMinutes: UInt32?
    let reviewDate: String?
    let reviewIntervalDays: UInt32?
    let actionBlockers: [String]?

    enum CodingKeys: String, CodingKey {
        case id, title, notes, parent, children, kind, status, start, due, contexts, flag, starred, deleted
        case importance, urgency, progress
        case reminderAt = "reminder_at"
        case createdAt = "created_at"
        case modifiedAt = "modified_at"
        case recurrence, dependencies
        case dependencyMode = "dependency_mode"
        case dependencyDelayDays = "dependency_delay_days"
        case projectMode = "project_mode"
        case effortPoints = "effort_points"
        case goal
        case hideInActions = "hide_in_actions"
        case textTags = "text_tags"
        case timeRequiredMinutes = "time_required_minutes"
        case reviewDate = "review_date"
        case reviewIntervalDays = "review_interval_days"
        case actionBlockers = "action_blockers"
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        id = try container.decode(UInt64.self, forKey: .id)
        title = try container.decode(String.self, forKey: .title)
        notes = try container.decodeIfPresent(String.self, forKey: .notes) ?? ""
        parent = try container.decodeIfPresent(UInt64.self, forKey: .parent)
        children = try container.decodeIfPresent([UInt64].self, forKey: .children) ?? []
        kind = try container.decodeIfPresent(TaskKind.self, forKey: .kind) ?? .task
        status = try container.decodeIfPresent(TaskStatus.self, forKey: .status) ?? .active
        start = try container.decodeIfPresent(String.self, forKey: .start)
        due = try container.decodeIfPresent(String.self, forKey: .due)
        contexts = try container.decodeIfPresent([UInt64].self, forKey: .contexts) ?? []
        flag = try container.decodeIfPresent(UInt64.self, forKey: .flag)
        starred = try container.decodeIfPresent(Bool.self, forKey: .starred) ?? false
        deleted = try container.decodeIfPresent(Bool.self, forKey: .deleted) ?? false
        importance = try container.decodeIfPresent(UInt8.self, forKey: .importance)
        urgency = try container.decodeIfPresent(UInt8.self, forKey: .urgency)
        reminderAt = try container.decodeIfPresent(String.self, forKey: .reminderAt)
        createdAt = try container.decodeIfPresent(String.self, forKey: .createdAt)
        modifiedAt = try container.decodeIfPresent(String.self, forKey: .modifiedAt)
        progress = try container.decodeIfPresent(Double.self, forKey: .progress)
        recurrence = try container.decodeIfPresent(RecurrenceRuleItem.self, forKey: .recurrence)
        dependencies = try container.decodeIfPresent([UInt64].self, forKey: .dependencies) ?? []
        dependencyMode = try container.decodeIfPresent(String.self, forKey: .dependencyMode) ?? "all"
        dependencyDelayDays = try container.decodeIfPresent(UInt32.self, forKey: .dependencyDelayDays) ?? 0
        projectMode = try container.decodeIfPresent(String.self, forKey: .projectMode) ?? "parallel"
        effortPoints = try container.decodeIfPresent(UInt32.self, forKey: .effortPoints)
        goal = try container.decodeIfPresent(String.self, forKey: .goal) ?? "none"
        hideInActions = try container.decodeIfPresent(Bool.self, forKey: .hideInActions) ?? false
        textTags = try container.decodeIfPresent([String].self, forKey: .textTags) ?? []
        timeRequiredMinutes = try container.decodeIfPresent(UInt32.self, forKey: .timeRequiredMinutes)
        reviewDate = try container.decodeIfPresent(String.self, forKey: .reviewDate)
        reviewIntervalDays = try container.decodeIfPresent(UInt32.self, forKey: .reviewIntervalDays)
        actionBlockers = try container.decodeIfPresent([String].self, forKey: .actionBlockers)
    }

    var nextReviewDate: Date? {
        Self.calendarDate(reviewDate)
    }

    static func calendarDate(_ value: String?) -> Date? {
        guard let value else { return nil }
        let components = value.split(separator: "-").compactMap { Int($0) }
        guard components.count == 3 else { return nil }
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = .current
        return calendar.date(from: DateComponents(year: components[0], month: components[1], day: components[2], hour: 12))
    }

    static func calendarDateTime(_ value: String?) -> Date? {
        guard let value else { return nil }
        let clean = value.replacingOccurrences(of: "T", with: " ")
        let parts = clean.split(separator: " ")
        guard let datePart = parts.first else { return nil }
        let dateComps = datePart.split(separator: "-").compactMap { Int($0) }
        guard dateComps.count == 3 else { return nil }
        var hour = 9, minute = 0, second = 0
        if parts.count > 1 {
            let timeComps = parts[1].split(separator: ":").compactMap { Int($0) }
            if timeComps.count >= 2 {
                hour = timeComps[0]
                minute = timeComps[1]
                if timeComps.count >= 3 { second = timeComps[2] }
            }
        }
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = .current
        return calendar.date(from: DateComponents(year: dateComps[0], month: dateComps[1], day: dateComps[2], hour: hour, minute: minute, second: second))
    }

    var startDate: Date? { Self.calendarDate(start) }
    var dueDate: Date? { Self.calendarDate(due) }
    var reminderDate: Date? { Self.calendarDateTime(reminderAt) }
    var createdDate: Date? { Self.calendarDateTime(createdAt) }
    var modifiedDate: Date? { Self.calendarDateTime(modifiedAt) }

    func inheritedDates(in tasks: [TaskItem]) -> (start: Date?, due: Date?, parentTitle: String?) {
        let byID = Dictionary(uniqueKeysWithValues: tasks.map { ($0.id, $0) })
        var cur = parent
        var visited: Set<UInt64> = [id]
        var start: Date?
        var due: Date?
        var source: String?
        while let p = cur, visited.insert(p).inserted, let item = byID[p] {
            if !item.deleted {
                if start == nil, let date = item.startDate { start = date; source = source ?? item.title }
                if due == nil, let date = item.dueDate { due = date; source = source ?? item.title }
                if start != nil && due != nil { break }
            }
            cur = item.parent
        }
        return (start, due, source)
    }

    func fullPath(in snapshot: WorkspaceSnapshot) -> String {
        var segments: [String] = []
        var cur = parent
        var visited = Set<UInt64>()
        while let p = cur, visited.insert(p).inserted, let item = snapshot.byID[p] {
            segments.append(item.id == snapshot.inbox ? String(localized: "Inbox") : item.title)
            cur = item.parent
        }
        segments.reverse()
        if segments.isEmpty { return "\\" }
        return "\\" + segments.joined(separator: "\\") + "\\"
    }
}

struct ContextItem: Decodable, Identifiable {
    let id: UInt64
    let name: String
}

struct FlagItem: Decodable, Identifiable {
    let id: UInt64
    let name: String
    let color: String
    let hidden: Bool
}

struct SavedView: Decodable, Identifiable {
    let id: UInt64
    let name: String
    let taskIDs: [UInt64]
    let group: String?
    let order: Int32?
    let onlyNextActions: Bool?

    enum CodingKeys: String, CodingKey {
        case id, name, group, order
        case taskIDs = "task_ids"
        case onlyNextActions = "only_next_actions"
    }
}

struct WorkspaceSnapshot: Decodable {
    let tasks: [TaskItem]
    let roots: [UInt64]
    let inbox: UInt64?
    let inboxTasks: [UInt64]
    let activeActions: [UInt64]
    let pendingReviews: [UInt64]?
    let views: [SavedView]
    let contexts: [ContextItem]
    let flags: [FlagItem]
    enum CodingKeys: String, CodingKey {
        case tasks, roots, inbox, views, contexts, flags
        case inboxTasks = "inbox_tasks"
        case activeActions = "active_actions"
        case pendingReviews = "pending_reviews"
    }
    static let empty = WorkspaceSnapshot(tasks: [], roots: [], inbox: nil, inboxTasks: [], activeActions: [], pendingReviews: nil, views: [], contexts: [], flags: [])
    var byID: [UInt64: TaskItem] { Dictionary(uniqueKeysWithValues: tasks.map { ($0.id, $0) }) }
    func visible(_ ids: [UInt64]) -> [TaskItem] {
        let map = byID
        return ids.compactMap { map[$0] }.filter { !$0.deleted && $0.status == .active }
    }

    var allTasksCount: Int { visible(inboxTasks + roots.filter { $0 != inbox }).count }
    var inboxCount: Int { visible(inboxTasks).count }
    var todayCount: Int { visible(activeActions).count }
    var starredCount: Int { tasks.filter { !$0.deleted && $0.status == .active && $0.starred }.count }
    var projectsCount: Int { tasks.filter { !$0.deleted && $0.status == .active && $0.kind == .project }.count }
    var completedCount: Int { tasks.filter { !$0.deleted && $0.status == .completed }.count }
    var trashedCount: Int { tasks.filter { $0.deleted }.count }
    var totalTasksCount: Int { tasks.filter { !$0.deleted }.count }
    var foldersCount: Int { tasks.filter { !$0.deleted && $0.kind == .folder }.count }
    var taggedTasksCount: Int { tasks.filter { !$0.deleted && !$0.textTags.isEmpty }.count }
    var totalTimeRequiredMinutes: UInt32 {
        tasks.filter { !$0.deleted && $0.status == .active }
            .compactMap(\.timeRequiredMinutes)
            .reduce(0, +)
    }
    var timeRequiredFormatted: String {
        let hours = totalTimeRequiredMinutes / 60
        let minutes = totalTimeRequiredMinutes % 60
        if hours > 0 && minutes > 0 {
            return "\(hours)h \(minutes)m"
        } else if hours > 0 {
            return "\(hours)h"
        } else {
            return "\(minutes)m"
        }
    }
    var overdueCount: Int {
        overdueTasks.count
    }

    var overdueTasks: [TaskItem] {
        let calendar = Calendar.current
        let today = calendar.startOfDay(for: .now)
        return tasks.filter { task in
            guard !task.deleted, task.status == .active, let due = task.dueDate else { return false }
            return calendar.startOfDay(for: due) < today
        }
    }

    func count(forContext contextID: UInt64) -> Int {
        tasks.filter { !$0.deleted && $0.status == .active && $0.contexts.contains(contextID) }.count
    }

    func count(forFlag flagID: UInt64) -> Int {
        tasks.filter { !$0.deleted && $0.status == .active && $0.flag == flagID }.count
    }

    // Keep outline order and let nested projects render through their parent,
    // so collapsing a project does not expose its child projects as new roots.
    var projectOutlineRoots: [UInt64] {
        let map = byID
        var visited = Set<UInt64>()
        var result: [UInt64] = []
        func visit(_ id: UInt64) {
            guard visited.insert(id).inserted, let task = map[id], !task.deleted else { return }
            if task.kind == .project && task.status == .active {
                result.append(id)
            } else {
                for child in task.children { visit(child) }
            }
        }
        for id in roots { visit(id) }
        return result
    }

    func rows(in ids: [UInt64], expandingChildren: Bool, collapsed: Set<UInt64> = [], search: String = "", scopes: SearchScopes = SearchScopes()) -> [TaskRow] {
        let map = byID
        let query = search.trimmingCharacters(in: .whitespacesAndNewlines)
        var visited = Set<UInt64>()
        var result: [TaskRow] = []

        func visit(_ id: UInt64, depth: Int) {
            guard visited.insert(id).inserted, let task = map[id], !task.deleted, task.status == .active else { return }
            let matches: Bool
            if query.isEmpty {
                matches = true
            } else {
                let checkTitle = scopes.title || (!scopes.notes && !scopes.contexts && !scopes.textTags)
                var ok = false
                if checkTitle && task.title.localizedCaseInsensitiveContains(query) { ok = true }
                if !ok && scopes.notes && task.notes.localizedCaseInsensitiveContains(query) { ok = true }
                if !ok && scopes.contexts {
                    let matchedContext = task.contexts.contains { cid in
                        contexts.first(where: { $0.id == cid })?.name.localizedCaseInsensitiveContains(query) == true
                    }
                    if matchedContext { ok = true }
                }
                if !ok && scopes.textTags {
                    if task.textTags.contains(where: { $0.localizedCaseInsensitiveContains(query) }) {
                        ok = true
                    }
                }
                matches = ok
            }
            if matches { result.append(TaskRow(task: task, depth: depth)) }
            if expandingChildren && (query.isEmpty ? !collapsed.contains(id) : true) {
                for child in task.children { visit(child, depth: depth + 1) }
            }
        }

        for id in ids { visit(id, depth: 0) }
        return result
    }
}

struct SearchScopes: Equatable {
    var title: Bool = true
    var notes: Bool = true
    var contexts: Bool = false
    var textTags: Bool = false
}

struct TaskRow: Identifiable {
    let task: TaskItem
    let depth: Int
    var id: UInt64 { task.id }
}
