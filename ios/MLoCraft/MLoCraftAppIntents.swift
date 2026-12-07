import AppIntents
import Foundation

struct AddTaskIntent: AppIntent {
    static var title: LocalizedStringResource = "Add Task to MLoCraft"
    static var description = IntentDescription("Creates a new task in MLoCraft Inbox.")
    static var openAppWhenRun: Bool = false

    @Parameter(title: "Title")
    var title: String

    @Parameter(title: "Notes")
    var notes: String?

    @Parameter(title: "Due Date")
    var dueDate: Date?

    @Parameter(title: "Starred", default: false)
    var starred: Bool

    @Parameter(title: "Reminder Time")
    var remindAt: Date?

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        let success = WidgetDataManager.shared.createTask(
            title: title,
            notes: notes,
            due: dueDate,
            starred: starred,
            reminder: remindAt
        )
        if success {
            return .result(dialog: "Added task \"\(title)\" to MLoCraft.")
        } else {
            return .result(dialog: "Could not create task \"\(title)\".")
        }
    }
}

struct CompleteTaskIntent: AppIntent {
    static var title: LocalizedStringResource = "Complete Task in MLoCraft"
    static var description = IntentDescription("Marks a task as completed in MLoCraft.")
    static var openAppWhenRun: Bool = false

    @Parameter(title: "Task ID")
    var taskId: Int

    @Parameter(title: "Task Title")
    var taskTitle: String?

    init() {
        self.taskId = 0
        self.taskTitle = nil
    }

    init(taskId: UInt64, title: String? = nil) {
        self.taskId = Int(taskId)
        self.taskTitle = title
    }

    @MainActor
    func perform() async throws -> some IntentResult & ProvidesDialog {
        let success = taskId > 0 && WidgetDataManager.shared.completeTask(id: UInt64(taskId))
        let label = taskTitle ?? "Task"
        if success {
            return .result(dialog: "Completed \"\(label)\".")
        } else {
            return .result(dialog: "Could not complete \"\(label)\".")
        }
    }
}

struct OpenInboxIntent: AppIntent {
    static var title: LocalizedStringResource = "Open Inbox"
    static var description = IntentDescription("Opens MLoCraft to the Inbox.")
    static var openAppWhenRun: Bool = true

    @MainActor
    func perform() async throws -> some IntentResult {
        NotificationCenter.default.post(name: .selectInboxNavigation, object: nil)
        return .result()
    }
}

struct OpenTodayIntent: AppIntent {
    static var title: LocalizedStringResource = "Open Today"
    static var description = IntentDescription("Opens MLoCraft to the Today view.")
    static var openAppWhenRun: Bool = true

    @MainActor
    func perform() async throws -> some IntentResult {
        NotificationCenter.default.post(name: .selectTodayNavigation, object: nil)
        return .result()
    }
}

struct QuickCaptureIntent: AppIntent {
    static var title: LocalizedStringResource = "Quick Capture"
    static var description = IntentDescription("Opens Quick Capture input in MLoCraft.")
    static var openAppWhenRun: Bool = true

    @MainActor
    func perform() async throws -> some IntentResult {
        NotificationCenter.default.post(name: .openQuickCaptureFromShortcut, object: nil)
        return .result()
    }
}

struct MLoCraftShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(
            intent: AddTaskIntent(),
            phrases: [
                "Add task in \(.applicationName)",
                "Add a task to \(.applicationName)",
                "Create task in \(.applicationName)"
            ],
            shortTitle: "Add Task",
            systemImageName: "plus.circle"
        )
        AppShortcut(
            intent: OpenInboxIntent(),
            phrases: [
                "Open inbox in \(.applicationName)",
                "Show inbox in \(.applicationName)"
            ],
            shortTitle: "Open Inbox",
            systemImageName: "tray"
        )
        AppShortcut(
            intent: OpenTodayIntent(),
            phrases: [
                "Open today in \(.applicationName)",
                "Show today in \(.applicationName)"
            ],
            shortTitle: "Open Today",
            systemImageName: "calendar"
        )
        AppShortcut(
            intent: QuickCaptureIntent(),
            phrases: [
                "Quick capture in \(.applicationName)"
            ],
            shortTitle: "Quick Capture",
            systemImageName: "bolt.fill"
        )
    }
}
