import Foundation
import SwiftUI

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
    /// Days of a weekly rule, from 1 (Monday) to 7 (Sunday). None means the day of the due date.
    var weekdays: [Int]?

    enum CodingKeys: String, CodingKey {
        case frequency, every, weekdays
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
        case "weekly":
            let interval = every == 1 ? String(localized: "Weekly") : String(localized: "Every \(every) weeks")
            let days = Self.weekdayOrder.filter { weekdays?.contains($0) == true }.map(Self.weekdayName)
            freqStr = days.isEmpty ? interval : "\(interval): \(days.joined(separator: ", "))"
        case "monthly": freqStr = every == 1 ? String(localized: "Monthly") : String(localized: "Every \(every) months")
        case "yearly": freqStr = every == 1 ? String(localized: "Yearly") : String(localized: "Every \(every) years")
        case "after_completion": freqStr = every == 1 ? String(localized: "1 day after completion") : String(localized: "\(every) days after completion")
        default: freqStr = every == 1 ? String(localized: "Daily") : String(localized: "Every \(every) days")
        }
        return freqStr
    }

    /// The days from 1 (Monday) to 7 (Sunday), starting with the first day of the user's week.
    static var weekdayOrder: [Int] {
        let first = (Calendar.current.firstWeekday + 5) % 7 + 1
        return (0..<7).map { (first - 1 + $0) % 7 + 1 }
    }

    static func weekdayName(_ day: Int) -> String {
        Calendar.current.shortStandaloneWeekdaySymbols[day % 7]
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
    let startTime: String?
    let dueTime: String?
    /// The dates follow the nearest ancestors that have them.
    let inheritDates: Bool
    /// How the formatting rules style the title.
    let style: TaskTextStyle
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
        case startTime = "start_time"
        case dueTime = "due_time"
        case inheritDates = "inherit_dates"
        case style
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
        startTime = try container.decodeIfPresent(String.self, forKey: .startTime)
        dueTime = try container.decodeIfPresent(String.self, forKey: .dueTime)
        inheritDates = try container.decodeIfPresent(Bool.self, forKey: .inheritDates) ?? false
        style = try container.decodeIfPresent(TaskTextStyle.self, forKey: .style) ?? TaskTextStyle()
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
    /// The start and due dates at their times, or at noon without one.
    var startMoment: Date? { Self.moment(start, startTime) }
    var dueMoment: Date? { Self.moment(due, dueTime) }
    var startLabel: String? { Self.dateLabel(start, startTime) }
    var dueLabel: String? { Self.dateLabel(due, dueTime) }

    private static func moment(_ date: String?, _ time: String?) -> Date? {
        guard let date, let time else { return calendarDate(date) }
        return calendarDateTime("\(date) \(time)")
    }

    private static func dateLabel(_ date: String?, _ time: String?) -> String? {
        guard let date, let time else { return date }
        return "\(date) \(time.prefix(5))"
    }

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
    var place: ContextPlace?
}

/// Where the tasks of a context can be done.
struct ContextPlace: Decodable, Equatable {
    var point: MapPoint
    /// In meters.
    var radius: UInt32

    private enum CodingKeys: String, CodingKey { case latitude, longitude, radius }

    init(point: MapPoint, radius: UInt32) {
        self.point = point
        self.radius = radius
    }

    init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        point = MapPoint(latitude: try container.decode(Double.self, forKey: .latitude),
                         longitude: try container.decode(Double.self, forKey: .longitude))
        radius = try container.decode(UInt32.self, forKey: .radius)
    }
}

struct MapPoint: Equatable, Sendable {
    var latitude: Double
    var longitude: Double
}

struct FlagItem: Decodable, Identifiable {
    let id: UInt64
    let name: String
    let color: String
    let hidden: Bool
}

/// The core's `TaskTextStyle`.
struct TaskTextStyle: Codable, Equatable {
    var bold = false
    var italic = false
    var strikethrough = false
    var colorRGB: [UInt8]?

    enum CodingKeys: String, CodingKey {
        case bold, italic, strikethrough
        case colorRGB = "color_rgb"
    }

    var color: Color? {
        guard let colorRGB, colorRGB.count == 3 else { return nil }
        return Color(red: Double(colorRGB[0]) / 255, green: Double(colorRGB[1]) / 255, blue: Double(colorRGB[2]) / 255)
    }
}

/// The core's `FormattingCondition`. Parts that are nil match every task.
struct FormattingCondition: Codable, Equatable {
    var due: String?
    var status: String?
    var kind: String?
    var flag: UInt64?
    var context: UInt64?
    var starred: Bool?
    var minImportance: Int32?
    var minUrgency: Int32?
    var titleContains: String?

    enum CodingKeys: String, CodingKey {
        case due, status, kind, flag, context, starred
        case minImportance = "min_importance"
        case minUrgency = "min_urgency"
        case titleContains = "title_contains"
    }
}

/// The core's `FormattingRule`. The ID 0 is a rule that is not saved yet.
struct FormattingRule: Codable, Equatable, Identifiable {
    var id: UInt64 = 0
    var name = ""
    var enabled = true
    var condition = FormattingCondition()
    var style = TaskTextStyle()
}

/// The core's `AutomationCondition`. Parts that are nil match every task.
struct AutomationCondition: Codable, Equatable {
    var isProject: Bool?
    var hasContext: UInt64?
    var hasFlag: UInt64?
    var minImportance: Int32?
    var minUrgency: Int32?
    var titleContains: String?

    enum CodingKeys: String, CodingKey {
        case isProject = "is_project"
        case hasContext = "has_context"
        case hasFlag = "has_flag"
        case minImportance = "min_importance"
        case minUrgency = "min_urgency"
        case titleContains = "title_contains"
    }
}

/// The core's `AutomationAction`, in the same JSON form.
enum AutomationAction: Codable, Equatable {
    case playSound(soundName: String)
    case showNotification(message: String)
    case openURL(url: String)
    case executeCommand(command: String)
    case setFlag(flag: UInt64?)
    case addContext(context: UInt64)
    case removeContext(context: UInt64)
    case setStarred(starred: Bool)

    enum CodingKeys: String, CodingKey {
        case playSound = "play_sound"
        case showNotification = "show_notification"
        case openURL = "open_url"
        case executeCommand = "execute_command"
        case setFlag = "set_flag"
        case addContext = "add_context"
        case removeContext = "remove_context"
        case setStarred = "set_starred"
    }

    enum PlaySoundCodingKeys: String, CodingKey {
        case soundName = "sound_name"
    }
}

/// The core's `AutomationRule`. The ID 0 is a rule that is not saved yet.
struct AutomationRule: Codable, Equatable, Identifiable {
    var id: UInt64 = 0
    var name = ""
    var enabled = true
    var event = "task_completed"
    var condition = AutomationCondition()
    var actions: [AutomationAction] = []
}

/// An action that an automation ran.
struct ExecutedAutomationAction: Decodable, Equatable {
    let action: AutomationAction
    let ruleName: String

    enum CodingKeys: String, CodingKey {
        case action
        case ruleName = "rule_name"
    }
}

/// The core's `DashboardViewTarget`: a section of the app, by its JSON name, or a saved view.
enum DashboardTarget: Codable, Hashable {
    case section(String)
    case saved(UInt64)

    static let sections = [
        "outline", "inbox", "actions", "projects", "goals", "starred", "review", "due_soon",
        "completed_recently", "modified_recently", "trash",
    ]

    private enum CodingKeys: String, CodingKey { case saved }

    init(from decoder: Decoder) throws {
        if let section = try? decoder.singleValueContainer().decode(String.self) {
            self = .section(section)
        } else {
            self = .saved(try decoder.container(keyedBy: CodingKeys.self).decode(UInt64.self, forKey: .saved))
        }
    }

    func encode(to encoder: Encoder) throws {
        switch self {
        case .section(let name):
            var container = encoder.singleValueContainer()
            try container.encode(name)
        case .saved(let id):
            var container = encoder.container(keyedBy: CodingKeys.self)
            try container.encode(id, forKey: .saved)
        }
    }
}

/// The core's `DashboardPane`, with the tasks it shows in a snapshot.
struct DashboardPane: Codable, Equatable, Identifiable {
    var id: UInt64
    var title: String
    var target: DashboardTarget
    var assignFlagOnDrop: UInt64?
    var assignContextOnDrop: UInt64?
    var taskIDs: [UInt64]?

    enum CodingKeys: String, CodingKey {
        case id, title, target
        case assignFlagOnDrop = "assign_flag_on_drop"
        case assignContextOnDrop = "assign_context_on_drop"
        case taskIDs = "task_ids"
    }

    /// Whether moving a task here changes it.
    var acceptsTasks: Bool {
        assignFlagOnDrop != nil || assignContextOnDrop != nil ||
            [.section("inbox"), .section("starred"), .section("completed_recently")].contains(target)
    }
}

/// The core's `Dashboard`. The ID 0 is a dashboard that is not saved yet.
struct Dashboard: Codable, Equatable, Identifiable {
    var id: UInt64 = 0
    var name = ""
    var columns = 2
    var panes: [DashboardPane] = []
}

/// A reminder of the Reminders app to make a task of.
struct ImportedReminder: Equatable, Sendable {
    let id: String
    let title: String
    let notes: String
    let due: Date?
    let dueHasTime: Bool
    let alarm: Date?
}

/// The date of a template that gets the chosen value in its copy. The other dates of the branch move with it.
enum TemplateAnchor: UInt32, CaseIterable, Identifiable {
    case start = 0, due, review

    var id: UInt32 { rawValue }

    var title: String {
        switch self {
        case .start: String(localized: "Start")
        case .due: String(localized: "Due")
        case .review: String(localized: "Review")
        }
    }

    func date(of task: TaskItem) -> Date? {
        switch self {
        case .start: task.startDate
        case .due: task.dueDate
        case .review: task.nextReviewDate
        }
    }
}

/// The core's `ViewFilter`. Choices are the core's JSON names.
struct ViewFilter: Codable, Equatable {
    var statuses: [String]?
    var contexts: [UInt64] = []
    var contextMode = "all"
    var contextNone = false
    var dueFrom: String?
    var dueTo: String?
    var startFrom: String?
    var startTo: String?
    var hideUndated = false
    var text: String?
    var textScope = "title_and_notes"
    var sortBy = "default"
    var secondarySortBy: String?
    var groupBy = "none"
    var onlyNextActions = false
    var actionMode: String?
    var includeProjects = false
    var includeFolders = false
    var goal: String?
    var starred: Bool?
    var flag: UInt64?
    var flags: [UInt64] = []
    var flagNone = false
    var hierarchy = "flat"
    var includeClosedContexts = false

    enum CodingKeys: String, CodingKey {
        case statuses, contexts, text, goal, starred, flag, flags, hierarchy
        case contextMode = "context_mode"
        case contextNone = "context_none"
        case dueFrom = "due_from"
        case dueTo = "due_to"
        case startFrom = "start_from"
        case startTo = "start_to"
        case hideUndated = "hide_undated"
        case textScope = "text_scope"
        case sortBy = "sort_by"
        case secondarySortBy = "secondary_sort_by"
        case groupBy = "group_by"
        case onlyNextActions = "only_next_actions"
        case actionMode = "action_mode"
        case includeProjects = "include_projects"
        case includeFolders = "include_folders"
        case flagNone = "flag_none"
        case includeClosedContexts = "include_closed_contexts"
    }

    static let sortChoices: [(id: String, title: String)] = [
        ("due_date", "Due date"), ("start_date", "Start date"), ("priority", "Priority"),
        ("importance", "Importance"), ("urgency", "Urgency"), ("caption", "Title"),
        ("starred", "Starred"), ("review_date", "Review date"),
        ("created", "Date created"), ("modified", "Date modified"),
    ]

    /// Whether the view asks for completed or suspended tasks by itself.
    var showsInactiveTasks: Bool {
        actionMode == "completed" || statuses?.contains { $0 != "active" } == true
    }

    /// Whether the view chooses tasks by start date, so that future ones belong in it.
    var selectsStartDates: Bool { startFrom != nil || startTo != nil }

    /// The core returns a tree, with the ancestors of each match, only in this case.
    var showsTree: Bool { hierarchy == "tree" && sortBy == "default" && groupBy == "none" }

    // Writes nil as null: the core keeps the value of a field that is left out.
    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(statuses, forKey: .statuses)
        try container.encode(contexts, forKey: .contexts)
        try container.encode(contextMode, forKey: .contextMode)
        try container.encode(contextNone, forKey: .contextNone)
        try container.encode(dueFrom, forKey: .dueFrom)
        try container.encode(dueTo, forKey: .dueTo)
        try container.encode(startFrom, forKey: .startFrom)
        try container.encode(startTo, forKey: .startTo)
        try container.encode(hideUndated, forKey: .hideUndated)
        try container.encode(text, forKey: .text)
        try container.encode(textScope, forKey: .textScope)
        try container.encode(sortBy, forKey: .sortBy)
        try container.encode(secondarySortBy, forKey: .secondarySortBy)
        try container.encode(groupBy, forKey: .groupBy)
        try container.encode(onlyNextActions, forKey: .onlyNextActions)
        try container.encode(actionMode, forKey: .actionMode)
        try container.encode(includeProjects, forKey: .includeProjects)
        try container.encode(includeFolders, forKey: .includeFolders)
        try container.encode(goal, forKey: .goal)
        try container.encode(starred, forKey: .starred)
        try container.encode(flag, forKey: .flag)
        try container.encode(flags, forKey: .flags)
        try container.encode(flagNone, forKey: .flagNone)
        try container.encode(hierarchy, forKey: .hierarchy)
        try container.encode(includeClosedContexts, forKey: .includeClosedContexts)
    }
}

struct SavedViewGroup: Decodable {
    let title: String?
    let taskIDs: [UInt64]

    enum CodingKeys: String, CodingKey {
        case title
        case taskIDs = "task_ids"
    }
}

struct SavedView: Decodable, Identifiable {
    let id: UInt64
    let name: String
    let taskIDs: [UInt64]
    let group: String?
    let order: Int32?
    let onlyNextActions: Bool?
    var filter: ViewFilter?
    var groups: [SavedViewGroup]?

    enum CodingKeys: String, CodingKey {
        case id, name, group, order, filter, groups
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
    var formattingRules: [FormattingRule]? = nil
    var automations: [AutomationRule]? = nil
    var dashboards: [Dashboard]? = nil
    enum CodingKeys: String, CodingKey {
        case tasks, roots, inbox, views, contexts, flags
        case inboxTasks = "inbox_tasks"
        case activeActions = "active_actions"
        case pendingReviews = "pending_reviews"
        case formattingRules = "formatting_rules"
        case automations, dashboards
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

    private func matches(_ task: TaskItem, query: String, scopes: SearchScopes) -> Bool {
        if query.isEmpty { return true }
        let checkTitle = scopes.title || (!scopes.notes && !scopes.contexts && !scopes.textTags)
        if checkTitle && task.title.localizedCaseInsensitiveContains(query) { return true }
        if scopes.notes && task.notes.localizedCaseInsensitiveContains(query) { return true }
        if scopes.contexts && task.contexts.contains(where: { cid in
            contexts.first(where: { $0.id == cid })?.name.localizedCaseInsensitiveContains(query) == true
        }) { return true }
        return scopes.textTags && task.textTags.contains { $0.localizedCaseInsensitiveContains(query) }
    }

    /// The rows of a saved view: in the core's order, by group, or as a tree.
    func rows(for view: SavedView, includeCompleted: Bool = false, collapsed: Set<UInt64> = [], search: String = "", scopes: SearchScopes = SearchScopes()) -> [TaskRow] {
        let map = byID
        let query = search.trimmingCharacters(in: .whitespacesAndNewlines)
        let showsInactive = view.filter?.showsInactiveTasks == true
        func shown(_ id: UInt64) -> TaskItem? {
            guard let task = map[id], !task.deleted, matches(task, query: query, scopes: scopes) else { return nil }
            let visible = task.status == .active || showsInactive || (includeCompleted && task.status == .completed)
            return visible ? task : nil
        }
        if let groups = view.groups, !groups.isEmpty {
            return groups.flatMap { group in
                let title = group.title ?? String(localized: "(none)")
                return group.taskIDs.compactMap(shown).map { TaskRow(task: $0, depth: 0, group: title) }
            }
        }
        guard view.filter?.showsTree == true, query.isEmpty else {
            return view.taskIDs.compactMap(shown).map { TaskRow(task: $0, depth: 0) }
        }
        // Ancestors come before their descendants.
        var depths: [UInt64: Int] = [:]
        var hidden = Set<UInt64>()
        return view.taskIDs.compactMap(shown).compactMap { task in
            if let parent = task.parent, hidden.contains(parent) || (depths[parent] != nil && collapsed.contains(parent)) {
                hidden.insert(task.id)
                return nil
            }
            let depth = task.parent.flatMap { depths[$0] }.map { $0 + 1 } ?? 0
            depths[task.id] = depth
            return TaskRow(task: task, depth: depth)
        }
    }

    func rows(in ids: [UInt64], expandingChildren: Bool, collapsed: Set<UInt64> = [], search: String = "", scopes: SearchScopes = SearchScopes()) -> [TaskRow] {
        let map = byID
        let query = search.trimmingCharacters(in: .whitespacesAndNewlines)
        var visited = Set<UInt64>()
        var result: [TaskRow] = []

        func visit(_ id: UInt64, depth: Int) {
            guard visited.insert(id).inserted, let task = map[id], !task.deleted, task.status == .active else { return }
            if matches(task, query: query, scopes: scopes) { result.append(TaskRow(task: task, depth: depth)) }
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
    /// The title of the group the row belongs to in a grouped view.
    var group: String?
    var id: UInt64 { task.id }

    /// The group titles to show above rows, by the ID of the first row of each group.
    static func groupHeaders(_ rows: [TaskRow]) -> [UInt64: String] {
        var headers: [UInt64: String] = [:]
        var previous: String?
        for row in rows {
            if let group = row.group, group != previous { headers[row.id] = group }
            previous = row.group
        }
        return headers
    }
}
