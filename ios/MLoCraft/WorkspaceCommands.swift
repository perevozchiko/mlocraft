import Foundation

struct WorkspaceFileSummary: Decodable {
    let version: UInt32
    let tasks: Int
    let projects: Int
    let folders: Int
    let views: Int
}

struct ImportPreview {
    let stagedURL: URL
    let summary: WorkspaceFileSummary
}

struct TaskEditCommand: Encodable {
    let title: String
    let notes: String
    let start: String?
    let due: String?
    var start_time: String?? = nil
    var due_time: String?? = nil
    var inherit_dates: Bool? = nil
    let contexts: [UInt64]
    let flag: UInt64?
    let reminder_at: String??
    let importance: UInt8?
    let urgency: UInt8?
    let starred: Bool?
    let effort_points: UInt32??
    let project_mode: String?
    let recurrence: RecurrenceRuleItem??
    let dependencies: [UInt64]?
    let dependency_mode: String?
    let dependency_delay_days: UInt32?
    let goal: String?
    let hide_in_actions: Bool?
    let text_tags: [String]?
    let time_required_minutes: UInt32??
    let review_date: String??
    let review_interval_days: UInt32??
    let kind: TaskKind?

    enum CodingKeys: String, CodingKey {
        case title, notes, start, due, start_time, due_time, inherit_dates, contexts, flag
        case reminder_at
        case importance, urgency, starred
        case effort_points, project_mode, recurrence
        case dependencies, dependency_mode, dependency_delay_days
        case goal, hide_in_actions
        case text_tags
        case time_required_minutes
        case review_date, review_interval_days
        case kind
    }

    func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        try container.encode(title, forKey: .title)
        try container.encode(notes, forKey: .notes)
        try container.encode(start, forKey: .start)
        try container.encode(due, forKey: .due)
        // Left out, a time stays; null clears it.
        if let start_time { try container.encode(start_time, forKey: .start_time) }
        if let due_time { try container.encode(due_time, forKey: .due_time) }
        try container.encodeIfPresent(inherit_dates, forKey: .inherit_dates)
        try container.encode(contexts, forKey: .contexts)
        try container.encode(flag, forKey: .flag)
        if let r = reminder_at {
            if let dateStr = r {
                try container.encode(dateStr, forKey: .reminder_at)
            } else {
                try container.encodeNil(forKey: .reminder_at)
            }
        }
        try container.encodeIfPresent(importance, forKey: .importance)
        try container.encodeIfPresent(urgency, forKey: .urgency)
        try container.encodeIfPresent(starred, forKey: .starred)
        if let eff = effort_points {
            if let value = eff {
                try container.encode(value, forKey: .effort_points)
            } else {
                try container.encodeNil(forKey: .effort_points)
            }
        }
        try container.encodeIfPresent(project_mode, forKey: .project_mode)
        if let rec = recurrence {
            if let rule = rec {
                try container.encode(rule, forKey: .recurrence)
            } else {
                try container.encodeNil(forKey: .recurrence)
            }
        }
        try container.encodeIfPresent(dependencies, forKey: .dependencies)
        try container.encodeIfPresent(dependency_mode, forKey: .dependency_mode)
        try container.encodeIfPresent(dependency_delay_days, forKey: .dependency_delay_days)
        try container.encodeIfPresent(goal, forKey: .goal)
        try container.encodeIfPresent(hide_in_actions, forKey: .hide_in_actions)
        try container.encodeIfPresent(text_tags, forKey: .text_tags)
        if let tr = time_required_minutes {
            if let value = tr {
                try container.encode(value, forKey: .time_required_minutes)
            } else {
                try container.encodeNil(forKey: .time_required_minutes)
            }
        }
        if let rd = review_date {
            if let dateStr = rd {
                try container.encode(dateStr, forKey: .review_date)
            } else {
                try container.encodeNil(forKey: .review_date)
            }
        }
        if let ri = review_interval_days {
            if let days = ri {
                try container.encode(days, forKey: .review_interval_days)
            } else {
                try container.encodeNil(forKey: .review_interval_days)
            }
        }
        try container.encodeIfPresent(kind, forKey: .kind)
    }
}

struct CaptureCommand: Encodable {
    let raw: String
    let title: String
    let parent: UInt64?
    let start: String?
    let due: String?
    let starred: Bool
    let reminderAt: String?
    enum CodingKeys: String, CodingKey {
        case raw, title, parent, start, due, starred
        case reminderAt = "reminder_at"
    }
}

enum ClipboardTaskMode: Equatable {
    case copy
    case cut
}

struct ClipboardTask: Equatable {
    let taskIDs: [UInt64]
    let mode: ClipboardTaskMode
}

