import XCTest
import UIKit
import UserNotifications
@testable import MLoCraft

private final class SyncMockURLProtocol: URLProtocol {
    static var handler: ((URLRequest) -> (HTTPURLResponse, Data))?

    override class func canInit(with request: URLRequest) -> Bool { true }
    override class func canonicalRequest(for request: URLRequest) -> URLRequest { request }
    override func startLoading() {
        guard let handler = Self.handler else { return }
        let (response, data) = handler(request)
        client?.urlProtocol(self, didReceive: response, cacheStoragePolicy: .notAllowed)
        client?.urlProtocol(self, didLoad: data)
        client?.urlProtocolDidFinishLoading(self)
    }
    override func stopLoading() {}
}

final class WorkspaceSnapshotTests: XCTestCase {
    override func setUp() {
        super.setUp()
        WidgetDataManager.shared.unregisterStore()
        let primaryURL = WidgetDataManager.shared.containerFolderURL.appendingPathComponent("workspace.json")
        try? FileManager.default.removeItem(at: primaryURL)
        try? FileManager.default.removeItem(at: WidgetDataManager.shared.widgetDataFileURL)
    }

    override func tearDown() {
        WidgetDataManager.shared.unregisterStore()
        let primaryURL = WidgetDataManager.shared.containerFolderURL.appendingPathComponent("workspace.json")
        try? FileManager.default.removeItem(at: primaryURL)
        try? FileManager.default.removeItem(at: WidgetDataManager.shared.widgetDataFileURL)
        super.tearDown()
    }

    private func snapshot() throws -> WorkspaceSnapshot {
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Project","notes":"","parent":null,"children":[2,3],"kind":"project","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
            {"id":2,"title":"First","notes":"needle in notes","parent":1,"children":[4],"kind":"task","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
            {"id":3,"title":"Done","notes":"","parent":1,"children":[],"kind":"task","status":"completed","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
            {"id":4,"title":"Nested","notes":"","parent":2,"children":[],"kind":"task","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false}
          ], "roots":[1],"inbox":null,"inbox_tasks":[],"active_actions":[],"views":[],"contexts":[],"flags":[]
        }
        """
        return try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
    }

    func testTreeSkipsCompletedTasksAndKeepsDepth() throws {
        let rows = try snapshot().rows(in: [1], expandingChildren: true)
        XCTAssertEqual(rows.map(\.id), [1, 2, 4])
        XCTAssertEqual(rows.map(\.depth), [0, 1, 2])
    }

    func testCollapsedTreeAndSearch() throws {
        let snapshot = try snapshot()
        XCTAssertEqual(snapshot.rows(in: [1], expandingChildren: true, collapsed: [1]).map(\.id), [1])
        XCTAssertEqual(snapshot.rows(in: [1], expandingChildren: true, collapsed: [1], search: "NEEDLE").map(\.id), [2])
        XCTAssertEqual(snapshot.rows(in: [1, 1], expandingChildren: true).map(\.id), [1, 2, 4])
    }

    func testProjectOutlineIncludesInboxProjectsAndRespectsOrderAndCollapse() throws {
        let json = """
        {"tasks":[
          {"id":3,"title":"Nested project","notes":"","parent":2,"children":[],"kind":"project","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
          {"id":4,"title":"Inbox project","notes":"","parent":1,"children":[],"kind":"project","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
          {"id":2,"title":"Parent project","notes":"","parent":10,"children":[3],"kind":"project","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
          {"id":1,"title":"Inbox","notes":"","parent":null,"children":[4],"kind":"folder","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
          {"id":10,"title":"Folder","notes":"","parent":null,"children":[2],"kind":"folder","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false}
        ],"roots":[10,1],"inbox":1,"inbox_tasks":[4],"active_actions":[],"views":[],"contexts":[],"flags":[]}
        """
        let snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
        XCTAssertEqual(snapshot.projectOutlineRoots, [2, 4])
        let expanded = snapshot.rows(in: snapshot.projectOutlineRoots, expandingChildren: true)
        XCTAssertEqual(expanded.map(\.id), [2, 3, 4])
        XCTAssertEqual(expanded.map(\.depth), [0, 1, 0])
        XCTAssertEqual(snapshot.rows(in: snapshot.projectOutlineRoots, expandingChildren: true,
                                    collapsed: [2]).map(\.id), [2, 4])
    }

    func testSnapshotCounters() throws {
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Inbox","notes":"","parent":null,"children":[2],"kind":"folder","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
            {"id":2,"title":"Inbox Task","notes":"","parent":1,"children":[],"kind":"task","status":"active","start":null,"due":null,"contexts":[10],"flag":100,"starred":true,"deleted":false,"importance":80,"urgency":90,"reminder_at":"2026-10-21T15:30:00","created_at":"2026-10-21T10:00:00","modified_at":"2026-10-21T11:00:00","progress":0.5,"goal":"week","hide_in_actions":true},
            {"id":3,"title":"Proj","notes":"","parent":null,"children":[],"kind":"project","status":"active","start":null,"due":null,"contexts":[10],"flag":null,"starred":false,"deleted":false}
          ],
          "roots":[1, 3],
          "inbox":1,
          "inbox_tasks":[2],
          "active_actions":[2],
          "views":[],
          "contexts":[{"id":10,"name":"Work"}],
          "flags":[{"id":100,"name":"Red","color":"red","hidden":false}]
        }
        """
        let s = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
        XCTAssertEqual(s.inboxCount, 1)
        XCTAssertEqual(s.todayCount, 1)
        XCTAssertEqual(s.starredCount, 1)
        XCTAssertEqual(s.projectsCount, 1)
        XCTAssertEqual(s.count(forContext: 10), 2)
        XCTAssertEqual(s.count(forFlag: 100), 1)

        let task2 = s.byID[2]!
        XCTAssertEqual(task2.importance, 80)
        XCTAssertEqual(task2.urgency, 90)
        XCTAssertEqual(task2.reminderAt, "2026-10-21T15:30:00")
        XCTAssertEqual(task2.progress, 0.5)
        XCTAssertEqual(task2.goal, "week")
        XCTAssertTrue(task2.hideInActions)
        XCTAssertNotNil(task2.reminderDate)
        XCTAssertNotNil(task2.createdDate)
        XCTAssertNotNil(task2.modifiedDate)
        XCTAssertEqual(task2.fullPath(in: s), "\\Inbox\\")
    }

    func testCalendarDateTimeParsing() {
        let dt = TaskItem.calendarDateTime("2026-10-21T15:30:45")
        XCTAssertNotNil(dt)
        let comps = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute, .second], from: dt!)
        XCTAssertEqual(comps.year, 2026)
        XCTAssertEqual(comps.month, 10)
        XCTAssertEqual(comps.day, 21)
        XCTAssertEqual(comps.hour, 15)
        XCTAssertEqual(comps.minute, 30)
        XCTAssertEqual(comps.second, 45)

        let dtDateOnly = TaskItem.calendarDateTime("2026-10-21")
        XCTAssertNotNil(dtDateOnly)
        let compsDateOnly = Calendar.current.dateComponents([.year, .month, .day, .hour], from: dtDateOnly!)
        XCTAssertEqual(compsDateOnly.year, 2026)
        XCTAssertEqual(compsDateOnly.month, 10)
        XCTAssertEqual(compsDateOnly.day, 21)
        XCTAssertEqual(compsDateOnly.hour, 9)

        XCTAssertNil(TaskItem.calendarDateTime(nil))
        XCTAssertNil(TaskItem.calendarDateTime("invalid-string"))
    }

    func testCapturePreviewDecoding() throws {
        let json = """
        {
          "title": "Call Bob",
          "kind": "task",
          "contexts": ["Office"],
          "start": "2026-10-21",
          "due": "2026-10-22",
          "starred": true,
          "importance": 70,
          "urgency": 85,
          "reminder_at": "2026-10-21T17:00:00"
        }
        """
        let preview = try JSONDecoder().decode(CapturePreview.self, from: Data(json.utf8))
        XCTAssertEqual(preview.title, "Call Bob")
        XCTAssertEqual(preview.kind, .task)
        XCTAssertEqual(preview.contexts, ["Office"])
        XCTAssertEqual(preview.start, "2026-10-21")
        XCTAssertEqual(preview.due, "2026-10-22")
        XCTAssertTrue(preview.starred)
        XCTAssertEqual(preview.importance, 70)
        XCTAssertEqual(preview.urgency, 85)
        XCTAssertEqual(preview.reminderAt, "2026-10-21T17:00:00")
    }

    func testRecurrenceRuleSummaryAndDecoding() throws {
        let daily = RecurrenceRuleItem(frequency: "daily", every: 1, endType: "none", endOccurrences: nil, endDate: nil)
        XCTAssertEqual(daily.summary, "Daily")

        let every3Days = RecurrenceRuleItem(frequency: "daily", every: 3, endType: "none", endOccurrences: nil, endDate: nil)
        XCTAssertEqual(every3Days.summary, "Every 3 days")

        let weekly = RecurrenceRuleItem(frequency: "weekly", every: 2, endType: "occurrences", endOccurrences: 10, endDate: nil)
        XCTAssertEqual(weekly.summary, "Every 2 weeks")

        let afterCompletion = RecurrenceRuleItem(frequency: "after_completion", every: 5, endType: "until_date", endOccurrences: nil, endDate: "2026-12-31")
        XCTAssertEqual(afterCompletion.summary, "5 days after completion")

        let json = """
        {
          "frequency": "monthly",
          "every": 1,
          "end_type": "none"
        }
        """
        let decoded = try JSONDecoder().decode(RecurrenceRuleItem.self, from: Data(json.utf8))
        XCTAssertEqual(decoded.frequency, "monthly")
        XCTAssertEqual(decoded.every, 1)
        XCTAssertEqual(decoded.endType, "none")
        XCTAssertEqual(decoded.summary, "Monthly")

        let advancedJson = """
        {
          "frequency": "weekly",
          "every": 2,
          "end_type": "occurrences",
          "end_occurrences": 12,
          "subtask_reset_mode": "reset_all",
          "trigger": "on_all_subtasks_completed",
          "create_completed_copy": true
        }
        """
        let advancedDecoded = try JSONDecoder().decode(RecurrenceRuleItem.self, from: Data(advancedJson.utf8))
        XCTAssertEqual(advancedDecoded.subtaskResetMode, "reset_all")
        XCTAssertEqual(advancedDecoded.trigger, "on_all_subtasks_completed")
        XCTAssertEqual(advancedDecoded.createCompletedCopy, true)
    }

    func testWorkspaceSnapshotStatistics() throws {
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Inbox","kind":"folder","status":"active","children":[2]},
            {"id":2,"title":"Overdue","kind":"task","status":"active","due":"2020-01-01","children":[]},
            {"id":3,"title":"Completed Task","kind":"task","status":"completed","children":[]},
            {"id":4,"title":"Deleted Task","kind":"task","status":"active","deleted":true,"children":[]}
          ],
          "roots":[1, 3, 4],
          "inbox":1,
          "inbox_tasks":[2],
          "active_actions":[2],
          "views":[{"id":10,"name":"Action View","task_ids":[2],"only_next_actions":true,"group":"Focus"}],
          "contexts":[],
          "flags":[]
        }
        """
        let snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
        XCTAssertEqual(snapshot.totalTasksCount, 3)
        XCTAssertEqual(snapshot.completedCount, 1)
        XCTAssertEqual(snapshot.trashedCount, 1)
        XCTAssertEqual(snapshot.overdueCount, 1)
        XCTAssertEqual(snapshot.views.count, 1)
        XCTAssertEqual(snapshot.views[0].name, "Action View")
        XCTAssertEqual(snapshot.views[0].onlyNextActions, true)
        XCTAssertEqual(snapshot.views[0].group, "Focus")
    }

    @MainActor
    func testDesktopIOSFixtureRoundTripPreservesDesktopMetadata() throws {
        let thisFile = URL(fileURLWithPath: #filePath)
        let fixtureURL = thisFile
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/demo-workspace.fixture.json")

        XCTAssertTrue(FileManager.default.fileExists(atPath: fixtureURL.path), "demo-workspace.fixture.json must exist at \(fixtureURL.path)")

        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let workspaceFile = tempDir.appendingPathComponent("workspace.json")
        try FileManager.default.copyItem(at: fixtureURL, to: workspaceFile)

        let store = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(store.isReady)
        XCTAssertNil(store.errorMessage)

        // 1. Initial snapshot check
        XCTAssertEqual(store.snapshot.tasks.count, 2)
        guard let task2 = store.snapshot.byID[2] else {
            XCTFail("Task 2 should exist in demo fixture")
            return
        }
        XCTAssertEqual(task2.title, "Mobile demo task")
        XCTAssertTrue(task2.starred)

        // 2. Perform iOS updates via store
        let dueDate = Calendar.current.date(from: DateComponents(year: 2026, month: 10, day: 25))
        let recurrence = RecurrenceRuleItem(frequency: "daily", every: 2, endType: "none", endOccurrences: nil, endDate: nil)
        let updateSuccess = store.update(
            task2,
            title: "Swift Mobile Edited",
            notes: "Notes from Swift with Unicode 🚀",
            start: nil,
            due: dueDate,
            contexts: [],
            flag: nil,
            reminder: nil,
            clearReminder: false,
            importance: 88,
            urgency: 77,
            starred: true,
            effortPoints: 5,
            clearEffort: false,
            projectMode: nil,
            recurrence: recurrence,
            clearRecurrence: false,
            dependencies: [],
            dependencyMode: nil,
            dependencyDelayDays: nil
        )
        XCTAssertTrue(updateSuccess, store.errorMessage ?? "Update should succeed")

        // Create a new task
        _ = store.create(title: "New Swift Task", kind: .task, parent: 1)

        // Save a new view
        store.saveView(id: nil, name: "Swift Focus", onlyNextActions: true, group: "Mobile Focus")

        // 3. Verify in-memory snapshot was updated
        XCTAssertEqual(store.snapshot.tasks.count, 3)
        let updatedTask2 = store.snapshot.byID[2]!
        XCTAssertEqual(updatedTask2.title, "Swift Mobile Edited")
        XCTAssertEqual(updatedTask2.importance, 88)
        XCTAssertEqual(updatedTask2.urgency, 77)
        XCTAssertEqual(updatedTask2.effortPoints, 5)
        XCTAssertEqual(updatedTask2.recurrence?.summary, "Every 2 days")

        // 4. Verify the previewFile method
        let summary = try store.previewFile(workspaceFile)
        XCTAssertEqual(summary.version, 2)
        XCTAssertEqual(summary.tasks, 2)
        XCTAssertEqual(summary.folders, 1)
        XCTAssertEqual(summary.views, 1)

        // 5. Read raw JSON from disk and verify all Desktop-only metadata is 100% preserved
        let rawData = try Data(contentsOf: workspaceFile)
        guard let root = try JSONSerialization.jsonObject(with: rawData) as? [String: Any],
              let workspace = root["workspace"] as? [String: Any] else {
            XCTFail("Failed to parse persisted JSON")
            return
        }

        XCTAssertEqual(root["format"] as? String, "mlocraft-workspace")
        XCTAssertEqual(root["version"] as? Int, 2)
        XCTAssertEqual(workspace["inbox"] as? Int, 1)

        // Next counters
        XCTAssertEqual(workspace["next_dashboard_id"] as? Int, 4)
        XCTAssertEqual(workspace["next_automation_id"] as? Int, 3)
        XCTAssertEqual(workspace["next_formatting_rule_id"] as? Int, 5)

        // Dashboards preserved
        guard let dashboards = workspace["dashboards"] as? [String: [String: Any]] else {
            XCTFail("dashboards dictionary missing")
            return
        }
        XCTAssertEqual(dashboards.count, 3)
        let dashboardNames = dashboards.values.compactMap { $0["name"] as? String }
        XCTAssertTrue(dashboardNames.contains("Daily Overview"))
        XCTAssertTrue(dashboardNames.contains("Kanban Board"))
        XCTAssertTrue(dashboardNames.contains("Eisenhower Matrix"))

        // Automations preserved
        guard let automations = workspace["automations"] as? [String: [String: Any]] else {
            XCTFail("automations dictionary missing")
            return
        }
        XCTAssertEqual(automations.count, 2)
        let automationNames = automations.values.compactMap { $0["name"] as? String }
        XCTAssertTrue(automationNames.contains("Celebrate Project Completion"))
        XCTAssertTrue(automationNames.contains("Notify on Task Review"))

        // Formatting rules preserved
        guard let formattingRules = workspace["formatting_rules"] as? [[String: Any]] else {
            XCTFail("formatting_rules array missing")
            return
        }
        XCTAssertEqual(formattingRules.count, 4)
        let ruleNames = formattingRules.compactMap { $0["name"] as? String }
        XCTAssertEqual(ruleNames, ["Overdue Tasks", "Due Today", "Starred Tasks", "Completed Tasks"])
        let overdueRule = formattingRules.first { ($0["name"] as? String) == "Overdue Tasks" }!
        let overdueStyle = overdueRule["style"] as? [String: Any]
        XCTAssertEqual(overdueStyle?["bold"] as? Bool, true)
        XCTAssertEqual(overdueStyle?["color_rgb"] as? [Int], [239, 68, 68])
    }

    @MainActor
    func testWidgetDataManagerSnapshotGenerationAndSerialization() throws {
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Inbox","notes":"","parent":null,"children":[2],"kind":"folder","status":"active","start":null,"due":null,"contexts":[],"flag":null,"starred":false,"deleted":false},
            {"id":2,"title":"Inbox Item","notes":"Need to triage","parent":1,"children":[],"kind":"task","status":"active","start":null,"due":null,"contexts":[10],"flag":100,"starred":true,"deleted":false,"importance":80,"urgency":70},
            {"id":3,"title":"Today Item","notes":"High priority","parent":null,"children":[],"kind":"task","status":"active","start":null,"due":"2026-10-20","contexts":[10],"flag":100,"starred":false,"deleted":false,"importance":90,"urgency":95}
          ],
          "roots":[1, 3],
          "inbox":1,
          "inbox_tasks":[2],
          "active_actions":[3],
          "views":[],
          "contexts":[{"id":10,"name":"Work"}],
          "flags":[{"id":100,"name":"Red","color":"red","hidden":false}]
        }
        """
        let snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
        let manager = WidgetDataManager.shared

        manager.update(from: snapshot)
        let data = manager.loadWidgetData()

        XCTAssertEqual(data.todayCount, 1)
        XCTAssertEqual(data.inboxCount, 1)
        XCTAssertEqual(data.todayTasks.count, 1)
        XCTAssertEqual(data.inboxTasks.count, 1)

        let todayTask = data.todayTasks[0]
        XCTAssertEqual(todayTask.id, 3)
        XCTAssertEqual(todayTask.title, "Today Item")
        XCTAssertEqual(todayTask.contextNames, ["Work"])
        XCTAssertEqual(todayTask.flagColor, "red")
        XCTAssertEqual(todayTask.flagName, "Red")
        XCTAssertEqual(todayTask.importance, 90)
        XCTAssertEqual(todayTask.urgency, 95)
        XCTAssertTrue(todayTask.isOverdue) // due 2026-10-20 is before today 2026-10-21

        let inboxTask = data.inboxTasks[0]
        XCTAssertEqual(inboxTask.id, 2)
        XCTAssertEqual(inboxTask.title, "Inbox Item")
        XCTAssertTrue(inboxTask.starred)
        XCTAssertFalse(inboxTask.isOverdue)

        // A preview without a workspace file must not claim that completion succeeded.
        let didComplete = manager.completeTask(id: 3)
        XCTAssertFalse(didComplete)
        let updatedData = manager.loadWidgetData()
        XCTAssertEqual(updatedData.todayCount, 1)
        XCTAssertEqual(updatedData.todayTasks.count, 1)
        XCTAssertEqual(updatedData.completedCount, 0)
    }

    func testAppIntentsMetadataAndParameters() {
        XCTAssertEqual(AddTaskIntent.openAppWhenRun, false)
        XCTAssertEqual(AddTaskIntent.title, "Add Task to MLoCraft")

        let completeIntent = CompleteTaskIntent(taskId: 42, title: "Test Task")
        XCTAssertEqual(completeIntent.taskId, 42)
        XCTAssertEqual(completeIntent.taskTitle, "Test Task")
        XCTAssertEqual(CompleteTaskIntent.openAppWhenRun, false)
        XCTAssertEqual(CompleteTaskIntent.title, "Complete Task in MLoCraft")

        XCTAssertEqual(OpenInboxIntent.openAppWhenRun, true)

        XCTAssertEqual(OpenTodayIntent.openAppWhenRun, true)

        let shortcuts = MLoCraftShortcuts.appShortcuts
        XCTAssertEqual(shortcuts.count, 4)
    }

    @MainActor
    func testStoreReloadsWidgetWriteBeforeEditing() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let workspaceFile = tempDir.appendingPathComponent("workspace.json")

        let appStore = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(appStore.create(title: "App task"))
        let widgetStore = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(widgetStore.create(title: "Widget task"))
        XCTAssertTrue(appStore.create(title: "Another app task"), appStore.errorMessage ?? "Edit failed")

        let reopened = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertEqual(Set(reopened.snapshot.tasks.filter { $0.kind == .task }.map(\.title)),
                       Set(["App task", "Widget task", "Another app task"]))
        XCTAssertTrue(appStore.snapshot.tasks.map(\.title).contains("Widget task"))
    }

    @MainActor
    func testWidgetCompletionFindsExternallyCreatedTask() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let workspaceFile = tempDir.appendingPathComponent("workspace.json")

        let appStore = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(appStore.create(title: "Existing task"))
        let externalStore = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(externalStore.create(title: "New task"))
        let taskID = try XCTUnwrap(externalStore.snapshot.tasks.first { $0.title == "New task" }?.id)

        WidgetDataManager.shared.registerStore(appStore)
        XCTAssertTrue(WidgetDataManager.shared.completeTask(id: taskID))
        XCTAssertEqual(appStore.snapshot.byID[taskID]?.status, .completed)
    }

    @MainActor
    func testCompleteIntentRejectsNegativeTaskID() async throws {
        let intent = CompleteTaskIntent()
        intent.taskId = -1
        _ = try await intent.perform()
    }

    @MainActor
    func testHomeQuickActionsInstallInSavedOrder() {
        let key = "homeQuickActionOrder"
        let previous = UserDefaults.standard.string(forKey: key)
        defer {
            if let previous { UserDefaults.standard.set(previous, forKey: key) }
            else { UserDefaults.standard.removeObject(forKey: key) }
            HomeQuickAction.installShortcuts()
        }
        let order: [HomeQuickAction] = [.openInbox, .addReminder, .addToInbox]
        UserDefaults.standard.set(order.map(\.rawValue).joined(separator: ","), forKey: key)
        HomeQuickAction.installShortcuts()
        XCTAssertEqual(UIApplication.shared.shortcutItems?.map(\.type), order.map(\.rawValue))
        XCTAssertEqual(UIApplication.shared.shortcutItems?.map(\.localizedTitle), order.map(\.title))
    }

    func testSyncTransportSendsAuthenticatedJSONAndRequiresTLS() async throws {
        XCTAssertThrowsError(try SyncTransport(URL(string: "http://example.com")!))
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [SyncMockURLProtocol.self]
        let session = URLSession(configuration: configuration)
        defer { session.invalidateAndCancel(); SyncMockURLProtocol.handler = nil }
        SyncMockURLProtocol.handler = { request in
            XCTAssertEqual(request.url?.path, "/api/v1/workspaces")
            XCTAssertEqual(request.httpMethod, "POST")
            XCTAssertEqual(request.value(forHTTPHeaderField: "Authorization"), "Bearer test-token")
            var bodyData = request.httpBody ?? Data()
            if bodyData.isEmpty, let stream = request.httpBodyStream {
                stream.open()
                defer { stream.close() }
                var buffer = [UInt8](repeating: 0, count: 4096)
                while stream.hasBytesAvailable {
                    let count = stream.read(&buffer, maxLength: buffer.count)
                    if count <= 0 { break }
                    bodyData.append(contentsOf: buffer.prefix(count))
                }
            }
            let body = try? JSONSerialization.jsonObject(with: bodyData) as? [String: String]
            XCTAssertEqual(body?["name"], "Test")
            let response = HTTPURLResponse(url: request.url!, statusCode: 201, httpVersion: nil,
                                           headerFields: ["Content-Type": "application/json"])!
            return (response, Data("{\"workspace_id\":\"ok\"}".utf8))
        }
        let transport = try SyncTransport(URL(string: "https://sync.example.com")!, session: session)
        let response = try await transport.request("/api/v1/workspaces", method: "POST",
                                                   token: "test-token", body: ["name": "Test"])
        XCTAssertEqual((response as? [String: String])?["workspace_id"], "ok")
    }

    /// H1: the first upload of a workspace must acknowledge only the operations
    /// contained in the uploaded snapshot. An edit made while the upload is in
    /// flight is not in it and has to stay queued for the next push.
    @MainActor
    func testInitialUploadKeepsEditsMadeDuringTheUploadQueued() async throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Before connecting", kind: .task))

        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [SyncMockURLProtocol.self]
        let session = URLSession(configuration: configuration)
        let uploadStarted = expectation(description: "initial upload started")
        let releaseUpload = DispatchSemaphore(value: 0)
        defer {
            releaseUpload.signal()
            session.invalidateAndCancel()
            SyncMockURLProtocol.handler = nil
            SyncCredentials.clear()
        }
        SyncMockURLProtocol.handler = { request in
            func reply(_ status: Int, _ json: String) -> (HTTPURLResponse, Data) {
                let response = HTTPURLResponse(url: request.url!, statusCode: status, httpVersion: nil,
                                               headerFields: ["Content-Type": "application/json"])!
                return (response, Data(json.utf8))
            }
            switch (request.httpMethod ?? "GET", request.url?.path ?? "") {
            case ("POST", "/api/v1/auth/register"): return reply(201, #"{"token":"device-token"}"#)
            case ("GET", "/api/v1/workspaces"): return reply(200, "[]")
            case ("POST", "/api/v1/workspaces"):
                uploadStarted.fulfill()
                _ = releaseUpload.wait(timeout: .now() + 10)
                return reply(201, "{}")
            default:
                // Pushing fails, so whatever is still queued stays visible below.
                return reply(503, #"{"error":"unavailable in this test"}"#)
            }
        }
        store.makeSyncTransport = { try SyncTransport($0, session: session) }

        let connecting = Task {
            await store.connectSync(serverAddress: "https://sync.example.com", username: "owner",
                                    password: "secret", register: true)
        }
        await fulfillment(of: [uploadStarted], timeout: 10)
        XCTAssertTrue(store.create(title: "Added during upload", kind: .task))
        releaseUpload.signal()
        await connecting.value

        XCTAssertGreaterThan(store.syncPendingCount, 0,
                             "the edit made during the upload was acknowledged without being sent")
    }

    /// A local change the server rejects stays queued, but must not stop the
    /// device from receiving changes made on other devices.
    @MainActor
    func testRejectedLocalChangesDoNotStopPullingRemoteChanges() async throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Rejected by the server", kind: .task))

        do {
            try SyncCredentials.save(url: URL(string: "https://sync.example.com")!, token: "device-token")
        } catch {
            throw XCTSkip("Keychain is unavailable in this test host")
        }
        let configuration = URLSessionConfiguration.ephemeral
        configuration.protocolClasses = [SyncMockURLProtocol.self]
        let session = URLSession(configuration: configuration)
        defer {
            session.invalidateAndCancel()
            SyncMockURLProtocol.handler = nil
            SyncCredentials.clear()
        }
        let remoteTaskID = UUID().uuidString.lowercased()
        SyncMockURLProtocol.handler = { request in
            func reply(_ json: String) -> (HTTPURLResponse, Data) {
                let response = HTTPURLResponse(url: request.url!, statusCode: 200, httpVersion: nil,
                                               headerFields: ["Content-Type": "application/json"])!
                return (response, Data(json.utf8))
            }
            if request.url?.path.hasSuffix("/push") == true {
                var body = Data()
                if let stream = request.httpBodyStream {
                    stream.open()
                    defer { stream.close() }
                    var buffer = [UInt8](repeating: 0, count: 4096)
                    while stream.hasBytesAvailable {
                        let count = stream.read(&buffer, maxLength: buffer.count)
                        if count <= 0 { break }
                        body.append(contentsOf: buffer.prefix(count))
                    }
                }
                let push = (try? JSONSerialization.jsonObject(with: body)) as? [String: Any]
                let ids = (push?["operations"] as? [[String: Any]] ?? []).compactMap { $0["op_id"] as? String }
                let rejected = String(decoding: try! JSONSerialization.data(withJSONObject: ids), as: UTF8.self)
                return reply(#"{"server_cursor":0,"applied_op_ids":[],"rejected_op_ids":"# + rejected + "}")
            }
            if request.url?.path.hasSuffix("/pull") == true {
                return reply("""
                {"server_cursor":1,"has_more":false,"requires_snapshot":false,"operations":[{
                  "op_id":"\(UUID().uuidString.lowercased())",
                  "device_id":"\(UUID().uuidString.lowercased())",
                  "timestamp":"2026-12-07T10:00:00","lamport_clock":1,
                  "command":{"CreateTask":{"task_uuid":"\(remoteTaskID)","parent_uuid":null,
                    "kind":"task","title":"Made on another device","initial_dates":null,
                    "contexts":[],"flag_uuid":null}}}]}
                """)
            }
            return reply("[]")
        }
        store.makeSyncTransport = { try SyncTransport($0, session: session) }

        await store.syncNow()

        XCTAssertTrue(store.snapshot.tasks.contains { $0.title == "Made on another device" },
                      "changes from other devices were not pulled after a rejection")
        XCTAssertEqual(store.syncStatus, "Synced with warnings")
        XCTAssertTrue(store.errorMessage?.contains("rejected") == true)
        XCTAssertGreaterThan(store.syncPendingCount, 0, "rejected changes must stay queued")
        XCTAssertTrue(store.syncRejectedChanges.contains { $0.action == "create" && $0.title == "Rejected by the server" })
    }

    func testSyncWarningDescribesRejectedAndSkippedChanges() {
        XCTAssertNil(WorkspaceStore.syncWarning(rejected: 0, skipped: 0))
        XCTAssertEqual(WorkspaceStore.syncWarning(rejected: 1, skipped: 0),
                       "The server rejected 1 local change. It remains queued on this device.")
        XCTAssertEqual(WorkspaceStore.syncWarning(rejected: 0, skipped: 2),
                       "2 changes from other devices could not be applied here and were skipped.")
    }

    @MainActor
    func testStoreCreateStarTrashUndo() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let workspaceFile = tempDir.appendingPathComponent("workspace.json")

        let store = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(store.isReady)
        XCTAssertTrue(store.create(title: "Row action task", kind: .task))
        guard let task = store.snapshot.tasks.first(where: { $0.title == "Row action task" }) else {
            XCTFail("Task should exist")
            return
        }
        store.star(task)
        let starred = store.snapshot.tasks.first(where: { $0.title == "Row action task" })!
        XCTAssertTrue(starred.starred)
        store.trash(starred)
        let trashed = store.snapshot.tasks.first(where: { $0.title == "Row action task" })
        XCTAssertTrue(trashed == nil || trashed!.deleted)
        XCTAssertTrue(store.undo())
        let restored = store.snapshot.tasks.first(where: { $0.title == "Row action task" })
        XCTAssertNotNil(restored)
        XCTAssertFalse(restored!.deleted)
        XCTAssertEqual(store.snapshot.roots.filter { $0 != store.snapshot.inbox }.count, 1)
        XCTAssertEqual(store.snapshot.allTasksCount, 1)
    }

    @MainActor
    func testBatchTrashRestoresAllSelectedTasksWithOneUndo() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "First"))
        XCTAssertTrue(store.create(title: "Second"))
        let ids = store.snapshot.visible(store.snapshot.roots.filter { $0 != store.snapshot.inbox }).map(\.id)
        XCTAssertEqual(ids.count, 2)

        XCTAssertTrue(store.trash(ids))
        XCTAssertTrue(store.snapshot.visible(store.snapshot.roots.filter { $0 != store.snapshot.inbox }).isEmpty)
        XCTAssertTrue(store.undo())
        XCTAssertEqual(store.snapshot.visible(store.snapshot.roots.filter { $0 != store.snapshot.inbox }).map(\.id), ids)
        XCTAssertTrue(store.redo())
        XCTAssertTrue(store.snapshot.visible(store.snapshot.roots.filter { $0 != store.snapshot.inbox }).isEmpty)
    }

    @MainActor
    func testInlineTaskRootCreationAndContinuousEntryOrder() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))

        // Create tasks at root level (parent: nil) using createTask
        let id1 = store.createTask(title: "Task 1", parent: nil)
        XCTAssertNotNil(id1)
        let id2 = store.createTask(title: "Task 2", parent: nil, afterID: id1)
        XCTAssertNotNil(id2)
        let id3 = store.createTask(title: "Task 3", parent: nil, afterID: id2)
        XCTAssertNotNil(id3)

        // All 3 tasks must be at root level (roots), NOT in inbox
        XCTAssertTrue(store.snapshot.inboxTasks.isEmpty)
        let inboxID = store.snapshot.inbox!
        XCTAssertEqual(store.snapshot.roots, [inboxID, id1!, id2!, id3!])

        // Verify task parent is nil for root tasks
        XCTAssertNil(store.snapshot.byID[id1!]?.parent)
        XCTAssertNil(store.snapshot.byID[id2!]?.parent)
        XCTAssertNil(store.snapshot.byID[id3!]?.parent)
    }

    @MainActor
    func testFirstTaskCreatedFromInboxStaysInsideInbox() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertNil(store.snapshot.inbox)

        let firstID = try XCTUnwrap(store.createTask(title: "Inbox first", parent: UInt64.max))
        let inboxID = try XCTUnwrap(store.snapshot.inbox)
        XCTAssertEqual(store.snapshot.byID[firstID]?.parent, inboxID)
        XCTAssertEqual(store.snapshot.inboxTasks, [firstID])
        XCTAssertEqual(store.snapshot.roots, [inboxID])
    }

    func testSearchScopesFiltering() throws {
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Alpha Project","notes":"NeedleInNotes","parent":null,"children":[],"kind":"project","status":"active","start":null,"due":null,"contexts":[10],"flag":null,"starred":false,"deleted":false,"text_tags":["TagSpecial"]},
            {"id":2,"title":"Beta Task","notes":"Regular text","parent":null,"children":[],"kind":"task","status":"active","start":null,"due":null,"contexts":[20],"flag":null,"starred":false,"deleted":false,"text_tags":[]}
          ],
          "roots":[1, 2],
          "inbox":null,
          "inbox_tasks":[],
          "active_actions":[],
          "views":[],
          "contexts":[{"id":10,"name":"Office"},{"id":20,"name":"Home"}],
          "flags":[]
        }
        """
        let snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))

        var scopes = SearchScopes(title: true, notes: false, contexts: false, textTags: false)
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "Alpha", scopes: scopes).map(\.id), [1])
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "NeedleInNotes", scopes: scopes).map(\.id), [])

        scopes = SearchScopes(title: false, notes: true, contexts: false, textTags: false)
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "NeedleInNotes", scopes: scopes).map(\.id), [1])
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "Alpha", scopes: scopes).map(\.id), [])

        scopes = SearchScopes(title: false, notes: false, contexts: true, textTags: false)
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "Office", scopes: scopes).map(\.id), [1])
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "Home", scopes: scopes).map(\.id), [2])

        scopes = SearchScopes(title: false, notes: false, contexts: false, textTags: true)
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "TagSpecial", scopes: scopes).map(\.id), [1])
        XCTAssertEqual(snapshot.rows(in: [1, 2], expandingChildren: false, search: "Regular", scopes: scopes).map(\.id), [])
    }

    @MainActor
    func testTaskDuplicateAndClipboardOperations() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Source Task"))
        guard let source = store.snapshot.tasks.first(where: { $0.title == "Source Task" }) else {
            XCTFail("Source task not found")
            return
        }

        let dupID = store.duplicate(source)
        XCTAssertNotNil(dupID)
        guard let dupID, let dup = store.snapshot.byID[dupID] else {
            XCTFail("Duplicate task not found")
            return
        }
        XCTAssertEqual(dup.title, "Source Task (copy)")

        store.copyToClipboard(source)
        XCTAssertEqual(store.clipboard?.mode, .copy)
        guard let target = store.snapshot.tasks.first(where: { $0.id == dupID }) else {
            XCTFail("Target task not found")
            return
        }
        XCTAssertTrue(store.pasteAsChild(of: target))
        let updatedTarget = store.snapshot.byID[target.id]
        XCTAssertEqual(updatedTarget?.children.count, 1)

        let rootsBeforePaste = Set(store.snapshot.roots)
        store.copyToClipboard(source)
        XCTAssertTrue(store.pasteAsSibling(of: target))
        let siblingID = try XCTUnwrap(store.snapshot.roots.first { !rootsBeforePaste.contains($0) })
        let targetIndex = try XCTUnwrap(store.snapshot.roots.firstIndex(of: target.id))
        XCTAssertEqual(store.snapshot.roots[targetIndex + 1], siblingID)

        guard let childID = updatedTarget?.children.first, let childTask = store.snapshot.byID[childID] else {
            XCTFail("Child not found")
            return
        }
        store.cutToClipboard(childTask)
        XCTAssertEqual(store.clipboard?.mode, .cut)
        XCTAssertTrue(store.pasteAsSibling(of: source))
        XCTAssertNil(store.clipboard)
        XCTAssertEqual(store.snapshot.byID[target.id]?.children.count, 0)
    }

    @MainActor
    func testMultiTaskClipboardKeepsBranchesTogether() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Task A"))
        XCTAssertTrue(store.create(title: "Task B"))
        XCTAssertTrue(store.create(title: "Target", kind: .project, parent: 0))

        let a = try XCTUnwrap(store.snapshot.tasks.first { $0.title == "Task A" })
        let b = try XCTUnwrap(store.snapshot.tasks.first { $0.title == "Task B" })
        let target = try XCTUnwrap(store.snapshot.tasks.first { $0.title == "Target" })
        XCTAssertTrue(store.create(title: "Child", parent: a.id))
        let child = try XCTUnwrap(store.snapshot.tasks.first { $0.title == "Child" })

        store.copyToClipboard([a.id, child.id, b.id])
        XCTAssertEqual(store.clipboard?.taskIDs, [a.id, b.id])
        XCTAssertTrue(store.pasteAsChild(of: target))
        let copiedRoots = try XCTUnwrap(store.snapshot.byID[target.id]?.children)
        XCTAssertEqual(copiedRoots.count, 2)
        XCTAssertEqual(store.snapshot.byID[copiedRoots[0]]?.children.count, 1)
        XCTAssertEqual(store.snapshot.byID[a.id]?.parent, a.parent)

        store.cutToClipboard([a.id, child.id, b.id])
        XCTAssertEqual(store.clipboard?.taskIDs, [a.id, b.id])
        XCTAssertTrue(store.pasteAsChild(of: target))
        XCTAssertNil(store.clipboard)
        XCTAssertEqual(store.snapshot.byID[a.id]?.parent, target.id)
        XCTAssertEqual(store.snapshot.byID[b.id]?.parent, target.id)
        XCTAssertEqual(store.snapshot.byID[child.id]?.parent, a.id)
    }

    @MainActor
    func testMultiTaskMove() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Task A"))
        XCTAssertTrue(store.create(title: "Task B"))
        XCTAssertTrue(store.create(title: "Project P", kind: .project, parent: 0))

        guard let proj = store.snapshot.tasks.first(where: { $0.title == "Project P" }) else {
            XCTFail("Project not found")
            return
        }
        let taskIDs = store.snapshot.tasks.filter { $0.title.starts(with: "Task") }.map(\.id)
        XCTAssertEqual(taskIDs.count, 2)

        XCTAssertTrue(store.moveTasks(taskIDs, to: proj.id))
        let updatedProj = store.snapshot.byID[proj.id]
        XCTAssertEqual(updatedProj?.children.count, 2)
    }

    @MainActor
    func testProjectConversionsPreserveModeMetadataAndReopen() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: url)
        let id = try XCTUnwrap(store.createTask(title: "Convert to project"))
        let original = try XCTUnwrap(store.snapshot.byID[id])
        XCTAssertTrue(store.update(original, title: original.title, notes: "Preserve notes", start: nil, due: nil,
                                   contexts: [], flag: nil, starred: true, effortPoints: 5,
                                   textTags: ["keep"], timeRequiredMinutes: 30))
        for (kind, mode) in [(TaskKind.project, "sequential"), (.project, "parallel"),
                             (.folder, "parallel"), (.project, "sequential"), (.task, "parallel")] {
            let task = try XCTUnwrap(store.snapshot.byID[id])
            XCTAssertTrue(store.update(task, title: task.title, notes: task.notes, start: nil, due: nil,
                                       contexts: [], flag: nil, projectMode: mode, kind: kind))
            let reopened = WorkspaceStore(fileURL: url)
            let saved = try XCTUnwrap(reopened.snapshot.byID[id])
            XCTAssertEqual(saved.kind, kind)
            if kind == .project { XCTAssertEqual(saved.projectMode, mode) }
            XCTAssertEqual(saved.notes, "Preserve notes")
            XCTAssertTrue(saved.starred)
            XCTAssertEqual(saved.effortPoints, 5)
            XCTAssertEqual(saved.textTags, ["keep"])
            XCTAssertEqual(saved.timeRequiredMinutes, 30)
        }
    }

    @MainActor
    func testStepBModelPropertiesAndFolderKind() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }
        let store = WorkspaceStore(fileURL: tempDir.appendingPathComponent("workspace.json"))
        XCTAssertTrue(store.create(title: "Configurable Task"))
        guard let task = store.snapshot.tasks.first(where: { $0.title == "Configurable Task" }) else {
            XCTFail("Task not found")
            return
        }

        let updated = store.update(
            task,
            title: "Configured Folder",
            notes: "folder notes",
            start: nil,
            due: nil,
            contexts: [],
            flag: nil,
            textTags: ["Tag1", "UrgentTag"],
            timeRequiredMinutes: 45,
            kind: .folder
        )
        XCTAssertTrue(updated)

        guard let reloaded = store.snapshot.byID[task.id] else {
            XCTFail("Task not found after update")
            return
        }
        XCTAssertEqual(reloaded.title, "Configured Folder")
        XCTAssertEqual(reloaded.kind, .folder)
        XCTAssertEqual(reloaded.textTags, ["Tag1", "UrgentTag"])
        XCTAssertEqual(reloaded.timeRequiredMinutes, 45)

        XCTAssertTrue(store.update(
            reloaded,
            title: "Configured Folder",
            notes: "folder notes",
            start: nil,
            due: nil,
            contexts: [],
            flag: nil,
            textTags: ["WorkOnly"],
            clearTimeRequired: true,
            kind: .folder
        ))
        guard let cleared = store.snapshot.byID[task.id] else {
            XCTFail("Task not found after clear")
            return
        }
        XCTAssertNil(cleared.timeRequiredMinutes)
        XCTAssertEqual(cleared.textTags, ["WorkOnly"])
    }

    @MainActor
    func testStepCSystemFeaturesAndSecurityManager() throws {
        // 1. Test SecurityManager configuration & persistence
        let testDefaults = UserDefaults(suiteName: "org.mlocraft.tests.security")!
        testDefaults.removePersistentDomain(forName: "org.mlocraft.tests.security")

        let security = SecurityManager(defaults: testDefaults)
        XCTAssertFalse(security.isBiometricsEnabled)
        XCTAssertFalse(security.isLocked)
        XCTAssertFalse(security.biometryName.isEmpty)
        XCTAssertFalse(security.biometrySymbol.isEmpty)

        security.isBiometricsEnabled = true
        XCTAssertTrue(testDefaults.bool(forKey: "mlocraft.security.biometrics_enabled"))

        // 2. Test WorkspaceSnapshot extended metrics
        let json = """
        {
          "tasks": [
            {"id":1,"title":"Inbox Folder","kind":"folder","status":"active","children":[2,3]},
            {"id":2,"title":"Task with tags and time","kind":"task","status":"active","time_required_minutes":90,"text_tags":["TagA","TagB"],"children":[]},
            {"id":3,"title":"Completed Task","kind":"task","status":"completed","time_required_minutes":30,"children":[]}
          ],
          "roots":[1],
          "inbox":1,
          "inbox_tasks":[2,3],
          "active_actions":[2],
          "views":[],
          "contexts":[],
          "flags":[]
        }
        """
        let snapshot = try JSONDecoder().decode(WorkspaceSnapshot.self, from: Data(json.utf8))
        XCTAssertEqual(snapshot.foldersCount, 1)
        XCTAssertEqual(snapshot.taggedTasksCount, 1)
        XCTAssertEqual(snapshot.totalTimeRequiredMinutes, 90) // Only active tasks
        XCTAssertEqual(snapshot.timeRequiredFormatted, "1h 30m")

        // 3. Test Archive Completed Tasks via Store
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let workspaceFile = tempDir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: workspaceFile)

        XCTAssertTrue(store.create(title: "Task to complete and archive"))
        let taskToComplete = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.title == "Task to complete and archive" }))
        XCTAssertTrue(store.complete(taskToComplete))
        XCTAssertEqual(store.snapshot.completedCount, 1)

        let archivedCount = store.archiveCompleted()
        XCTAssertEqual(archivedCount, 1)
        XCTAssertEqual(store.snapshot.completedCount, 0)
    }

    @MainActor
    func testImmediateTaskCaptureWithoutPreview() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let workspaceFile = tempDir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: workspaceFile)

        let rawInput = "Prepare tax report due:2026-10-30 !star"
        let preview = try XCTUnwrap(store.previewCapture(rawInput))
        XCTAssertEqual(preview.title, "Prepare tax report")
        XCTAssertEqual(preview.due, "2026-10-30")
        XCTAssertTrue(preview.starred)

        let parsedDue = TaskItem.calendarDate(preview.due)
        XCTAssertTrue(store.createCapture(
            raw: rawInput,
            title: preview.title,
            parent: nil,
            start: nil,
            due: parsedDue,
            starred: preview.starred,
            reminder: nil
        ))

        let created = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.title == "Prepare tax report" }))
        XCTAssertTrue(created.starred)
        XCTAssertEqual(created.dueDate, parsedDue)
    }

    @MainActor
    func testABranchIsClonedFromATemplateWithItsDatesMoved() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let project = try XCTUnwrap(store.createTask(title: "Trip", kind: .project))
        let step = try XCTUnwrap(store.createTask(title: "Pack", parent: project))
        for (id, due) in [(project, "2040-03-10"), (step, "2040-03-08")] {
            let task = try XCTUnwrap(store.snapshot.byID[id])
            XCTAssertTrue(store.update(task, title: task.title, notes: "", start: nil, due: TaskItem.calendarDate(due), contexts: [], flag: task.flag))
        }
        let date = try XCTUnwrap(TaskItem.calendarDate("2040-03-20"))
        let template = try XCTUnwrap(store.snapshot.byID[project])
        let clone = try XCTUnwrap(store.cloneFromTemplate(template, anchor: .due, date: date))
        let copy = try XCTUnwrap(store.snapshot.byID[clone])
        XCTAssertEqual(copy.due, "2040-03-20")
        XCTAssertEqual(copy.children.compactMap { store.snapshot.byID[$0]?.due }, ["2040-03-18"])
        // The project has no start date to count from.
        XCTAssertNil(store.cloneFromTemplate(template, anchor: .start, date: date))
    }

    @MainActor
    func testNearbyListsTheActionsOfContextsWithAPlace() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let shop = try XCTUnwrap(store.createContext(name: "Shop"))
        let id = try XCTUnwrap(store.createTask(title: "Buy milk"))
        _ = try XCTUnwrap(store.createTask(title: "Elsewhere"))
        let task = try XCTUnwrap(store.snapshot.byID[id])
        XCTAssertTrue(store.update(task, title: task.title, notes: "", start: nil, due: nil, contexts: [shop], flag: task.flag))
        let here = MapPoint(latitude: 55.751244, longitude: 37.618423)
        XCTAssertEqual(store.nearbyActions(at: here), [])
        let place = ContextPlace(point: here, radius: 200)
        XCTAssertTrue(store.setPlace(place, ofContext: shop))
        XCTAssertEqual(store.snapshot.contexts.first?.place, place)
        XCTAssertEqual(store.nearbyActions(at: here), [id])
        XCTAssertEqual(store.nearbyActions(at: MapPoint(latitude: 56, longitude: 37)), [])
        XCTAssertTrue(store.setPlace(nil, ofContext: shop))
        XCTAssertNil(store.snapshot.contexts.first?.place)
    }

    @MainActor
    func testRemindersBecomeTasksInTheInbox() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let due = try XCTUnwrap(TaskItem.calendarDateTime("2040-05-06 18:05:00"))
        let added = store.importReminders([
            ImportedReminder(id: "a", title: " Call ", notes: "Anna", due: due, dueHasTime: true, alarm: due),
            ImportedReminder(id: "b", title: "Day", notes: "", due: due, dueHasTime: false, alarm: .distantPast),
            ImportedReminder(id: "c", title: "Plain", notes: "", due: nil, dueHasTime: false, alarm: nil),
            ImportedReminder(id: "d", title: " ", notes: "", due: nil, dueHasTime: false, alarm: nil),
        ])
        XCTAssertEqual(added, ["a", "b", "c"])
        func task(_ title: String) throws -> TaskItem { try XCTUnwrap(store.snapshot.tasks.first { $0.title == title }) }
        XCTAssertEqual(try task("Call").dueLabel, "2040-05-06 18:05")
        XCTAssertEqual(try task("Call").notes, "Anna")
        XCTAssertEqual(try task("Call").reminderDate, due)
        XCTAssertEqual(try task("Call").parent, store.snapshot.inbox)
        XCTAssertEqual(try task("Day").dueLabel, "2040-05-06")
        XCTAssertNil(try task("Day").reminderAt)
        XCTAssertNil(try task("Plain").due)
    }

    func testSharedItemsAreMadeOfWhatAnAppShares() {
        func make(_ title: String?, _ texts: [String], _ links: [String]) -> [String] {
            let item = SharedItem.make(title: title, texts: texts, links: links)
            return [item.title, item.notes]
        }
        XCTAssertEqual(make("Page", [], ["https://a.b"]), ["Page", "https://a.b"])
        XCTAssertEqual(make("Page", ["Page"], ["https://a.b"]), ["Page", "https://a.b"])
        XCTAssertEqual(make(nil, ["First\nSecond\nThird"], []), ["First", "Second\nThird"])
        XCTAssertEqual(make(nil, ["See https://a.b"], ["https://a.b"]), ["See https://a.b", "https://a.b"])
        XCTAssertEqual(make("", [], ["https://a.b"]), ["https://a.b", ""])
        XCTAssertEqual(make(nil, ["  "], []), ["", ""])
    }

    @MainActor
    func testSharedItemsBecomeTasksInTheInbox() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let inbox = SharedInbox(folder: folder.appendingPathComponent("SharedInbox"))
        try inbox.add(SharedItem(title: "Second", notes: ""), at: Date(timeIntervalSince1970: 2_000_000_000))
        try inbox.add(SharedItem(title: "First", notes: "https://a.b"), at: Date(timeIntervalSince1970: 1_000_000_000))
        var seen: [String] = []
        inbox.takeAll { seen.append($0.title); return false }
        XCTAssertEqual(seen, ["First", "Second"])

        store.addSharedItems(from: inbox)
        XCTAssertEqual(store.snapshot.visible(store.snapshot.inboxTasks).map(\.title).sorted(), ["First", "Second"])
        XCTAssertEqual(store.snapshot.tasks.first { $0.title == "First" }?.notes, "https://a.b")
        // Each is added once.
        store.addSharedItems(from: inbox)
        XCTAssertEqual(store.snapshot.inboxTasks.count, 2)
    }

    @MainActor
    func testDashboardsShowTasksAndMoveThemBetweenPanes() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let task = try XCTUnwrap(store.createTask(title: "Call Anna"))
        let view = try XCTUnwrap(store.saveView(id: nil, name: "Mine", onlyNextActions: false))
        var dashboard = Dashboard()
        dashboard.name = "Board"
        dashboard.panes = [
            DashboardPane(id: 1, title: "Mine", target: .saved(view)),
            DashboardPane(id: 2, title: "", target: .section("starred")),
        ]

        let id = try XCTUnwrap(store.saveDashboard(dashboard))
        func saved() throws -> Dashboard { try XCTUnwrap(store.snapshot.dashboards?.first { $0.id == id }) }
        XCTAssertEqual(try saved().panes.map(\.target), dashboard.panes.map(\.target))
        XCTAssertEqual(try saved().panes[0].taskIDs, [task])
        XCTAssertEqual(try saved().panes[1].taskIDs, [])
        XCTAssertTrue(try saved().panes[1].acceptsTasks)
        XCTAssertTrue(store.moveTask(task, toPane: 1, of: id))
        XCTAssertEqual(try saved().panes[1].taskIDs, [task])

        var renamed = try saved()
        renamed.name = "Renamed"
        XCTAssertEqual(store.saveDashboard(renamed), id)
        XCTAssertEqual(try saved().name, "Renamed")
        XCTAssertTrue(store.deleteDashboard(id: id))
        XCTAssertNil(store.snapshot.dashboards?.first { $0.id == id })
    }

    @MainActor
    func testAutomationsKeepEveryActionAndRunOnCompletion() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let id = try XCTUnwrap(store.createTask(title: "Call Anna"))
        var rule = AutomationRule()
        rule.name = "Calls"
        rule.condition.titleContains = "call"
        rule.actions = [
            .setStarred(starred: true), .setFlag(flag: nil), .showNotification(message: "{title}"),
            .playSound(soundName: "Chime"), .openURL(url: "https://example.com"), .executeCommand(command: "true"),
        ]

        XCTAssertTrue(store.saveAutomations([rule]))
        let saved = try XCTUnwrap(store.snapshot.automations?.first)
        XCTAssertNotEqual(saved.id, 0)
        XCTAssertEqual(saved.actions, rule.actions)
        XCTAssertEqual(saved.condition, rule.condition)
        let task = try XCTUnwrap(store.snapshot.byID[id])
        XCTAssertTrue(store.complete(task))
        XCTAssertEqual(store.snapshot.byID[id]?.starred, true)
        XCTAssertTrue(store.saveAutomations([]))
        XCTAssertEqual(store.snapshot.automations, [])
    }

    @MainActor
    func testFormattingRulesStyleTheTasksTheyMatch() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let id = try XCTUnwrap(store.createTask(title: "Call Anna"))
        var rule = FormattingRule()
        rule.name = "Calls"
        rule.condition.titleContains = "call"
        rule.style.bold = true
        rule.style.colorRGB = [1, 2, 3]

        XCTAssertTrue(store.saveFormattingRules([rule]))
        let saved = try XCTUnwrap(store.snapshot.formattingRules?.first)
        XCTAssertNotEqual(saved.id, 0)
        XCTAssertEqual(saved.condition, rule.condition)
        XCTAssertEqual(store.snapshot.byID[id]?.style, rule.style)

        var disabled = saved
        disabled.enabled = false
        XCTAssertTrue(store.saveFormattingRules([disabled]))
        XCTAssertEqual(store.snapshot.byID[id]?.style, TaskTextStyle())
        XCTAssertTrue(store.saveFormattingRules([]))
        XCTAssertEqual(store.snapshot.formattingRules, [])
    }

    @MainActor
    func testTaskTimesAreSetKeptAndCleared() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let id = try XCTUnwrap(store.createTask(title: "Call"))
        func task() throws -> TaskItem { try XCTUnwrap(store.snapshot.byID[id]) }
        let due = try XCTUnwrap(TaskItem.calendarDateTime("2030-05-06 18:05:00"))

        XCTAssertTrue(store.update(try task(), title: "Call", notes: "", start: nil, due: due,
                                   dueTime: .set(due), contexts: [], flag: nil))
        XCTAssertEqual(try task().dueLabel, "2030-05-06 18:05")
        XCTAssertEqual(try task().dueMoment, due)
        XCTAssertNil(try task().startLabel)
        // An edit that does not mention the time keeps it.
        XCTAssertTrue(store.update(try task(), title: "Call back", notes: "", start: nil, due: due, contexts: [], flag: nil))
        XCTAssertEqual(try task().dueTime, "18:05:00")
        XCTAssertTrue(store.update(try task(), title: "Call back", notes: "", start: nil, due: due,
                                   dueTime: .clear, contexts: [], flag: nil))
        XCTAssertEqual(try task().dueLabel, "2030-05-06")
    }

    @MainActor
    func testSavedViewFilterEditsSelectAndGroupTasks() throws {
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        let store = WorkspaceStore(fileURL: folder.appendingPathComponent("workspace.json"))
        let parent = try XCTUnwrap(store.createTask(title: "Parent project", kind: .project))
        let child = try XCTUnwrap(store.createTask(title: "Needle child", parent: parent))
        let other = try XCTUnwrap(store.createTask(title: "Needle alone"))
        _ = try XCTUnwrap(store.createTask(title: "Unrelated"))

        var filter = ViewFilter()
        filter.text = "needle"
        filter.groupBy = "project"
        filter.starred = false
        let id = try XCTUnwrap(store.saveView(id: nil, name: "Needles", onlyNextActions: false, filter: filter))
        func view() throws -> SavedView { try XCTUnwrap(store.snapshot.views.first { $0.id == id }) }
        XCTAssertEqual(try view().filter, filter)
        var rows = store.snapshot.rows(for: try view())
        XCTAssertEqual(Set(rows.map(\.id)), [child, other])
        XCTAssertEqual(rows.first { $0.id == child }?.group, "Parent project")
        XCTAssertEqual(TaskRow.groupHeaders(rows).count, 2)
        XCTAssertEqual(store.snapshot.rows(for: try view(), search: "alone").map(\.id), [other])

        // Renaming without a filter keeps it; nil in a filter clears the field.
        XCTAssertNotNil(store.saveView(id: id, name: "Renamed", onlyNextActions: false))
        XCTAssertEqual(try view().filter, filter)
        filter.starred = nil
        filter.groupBy = "none"
        filter.hierarchy = "tree"
        XCTAssertNotNil(store.saveView(id: id, name: "Renamed", onlyNextActions: false, filter: filter))
        XCTAssertEqual(try view().filter, filter)
        rows = store.snapshot.rows(for: try view())
        XCTAssertEqual(rows.first { $0.id == parent }?.depth, 0)
        XCTAssertEqual(rows.first { $0.id == child }?.depth, 1)
        XCTAssertFalse(store.snapshot.rows(for: try view(), collapsed: [parent]).contains { $0.id == child })

        // Completed tasks appear only when the view or the list asks for them.
        store.complete(try XCTUnwrap(store.snapshot.byID[other]))
        XCTAssertFalse(store.snapshot.rows(for: try view()).contains { $0.id == other })
        XCTAssertTrue(store.snapshot.rows(for: try view(), includeCompleted: true).contains { $0.id == other })
        filter.statuses = ["completed"]
        XCTAssertNotNil(store.saveView(id: id, name: "Renamed", onlyNextActions: false, filter: filter))
        XCTAssertTrue(store.snapshot.rows(for: try view()).contains { $0.id == other })
    }

    @MainActor
    func testAdvancedRecurrenceAndSavedViewOrderingAndGroupManagement() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let workspaceFile = tempDir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: workspaceFile)

        // 1. Create a recurring task with advanced recurrence options
        let taskID = store.createTask(title: "Recurring Parent Project", kind: .project)
        XCTAssertNotNil(taskID)
        let task = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == taskID! }))

        let recItem = RecurrenceRuleItem(
            frequency: "weekly",
            every: 1,
            endType: "none",
            endOccurrences: nil,
            endDate: nil,
            subtaskResetMode: "reset_all",
            trigger: "on_parent_completion",
            createCompletedCopy: true,
            weekdays: [2, 4]
        )

        let updated = store.update(
            task,
            title: "Recurring Parent Project",
            notes: "Advanced recurrence notes",
            start: nil,
            due: Date(),
            contexts: [],
            flag: nil,
            importance: 50,
            urgency: 50,
            starred: false,
            effortPoints: nil,
            clearEffort: false,
            projectMode: "parallel",
            recurrence: recItem,
            clearRecurrence: false,
            dependencies: [],
            dependencyMode: "all",
            dependencyDelayDays: 0,
            goal: "none",
            hideInActions: false,
            textTags: [],
            timeRequiredMinutes: nil,
            clearTimeRequired: false,
            reviewDate: nil,
            clearReviewDate: false,
            reviewIntervalDays: nil,
            clearReviewInterval: false,
            kind: .project
        )
        XCTAssertTrue(updated)

        let reloadedTask = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == taskID! }))
        let reloadedRec = try XCTUnwrap(reloadedTask.recurrence)
        XCTAssertEqual(reloadedRec.frequency, "weekly")
        XCTAssertEqual(reloadedRec.subtaskResetMode, "reset_all")
        XCTAssertEqual(reloadedRec.createCompletedCopy, true)
        XCTAssertEqual(reloadedRec.weekdays, [2, 4])
        XCTAssertEqual(Set(RecurrenceRuleItem.weekdayOrder), Set(1...7))
        XCTAssertEqual(RecurrenceRuleItem.weekdayName(7), Calendar.current.shortStandaloneWeekdaySymbols[0])

        // 2. Test Saved View ordering and custom groups
        let v1 = store.saveView(id: nil, name: "View Beta", onlyNextActions: true, group: "CustomGroup", order: 2)
        let v2 = store.saveView(id: nil, name: "View Alpha", onlyNextActions: false, group: "CustomGroup", order: 1)
        XCTAssertNotNil(v1)
        XCTAssertNotNil(v2)

        let viewsInGroup = store.snapshot.views.filter { $0.group == "CustomGroup" }.sorted { ($0.order ?? 0) < ($1.order ?? 0) }
        XCTAssertEqual(viewsInGroup.count, 2)
        XCTAssertEqual(viewsInGroup[0].name, "View Alpha")
        XCTAssertEqual(viewsInGroup[0].order, 1)
        XCTAssertEqual(viewsInGroup[1].name, "View Beta")
        XCTAssertEqual(viewsInGroup[1].order, 2)

        // 3. Test ViewsConfigManager itemOrder and customGroup persistence
        let suiteName = "mlocraft-views-test-\(UUID().uuidString)"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: suiteName))
        defer { defaults.removePersistentDomain(forName: suiteName) }
        let config = ViewsConfigManager(defaults: defaults)
        config.customGroups.append("CustomGroup")
        config.itemOrder["CustomGroup"] = ["view:\(v2!)", "view:\(v1!)"]
        config.save()

        XCTAssertTrue(config.customGroups.contains("CustomGroup"))
        let restored = ViewsConfigManager(defaults: defaults)
        XCTAssertEqual(restored.itemOrder["CustomGroup"], ["view:\(v2!)", "view:\(v1!)"])
        XCTAssertEqual(restored.items(in: "CustomGroup", snapshot: store.snapshot).map(\.name), ["View Alpha", "View Beta"])
        XCTAssertTrue(restored.groups(in: store.snapshot).contains("CustomGroup"))

        // Cleanup
        store.deleteView(id: v1!)
        store.deleteView(id: v2!)
        config.restoreDefaults()
    }

    @MainActor
    func testInheritedDatesAndUndoRedoAvailabilityAndWorkload() throws {
        let tempDir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: tempDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tempDir) }

        let workspaceFile = tempDir.appendingPathComponent("test_inherited_and_workload.mlocraft")
        let store = WorkspaceStore(fileURL: workspaceFile)
        XCTAssertTrue(store.isReady)

        // 1. Initial undo/redo state
        XCTAssertFalse(store.canUndo)
        XCTAssertFalse(store.canRedo)

        // 2. Create parent task with start and due dates
        let parentID = store.createTask(title: "Parent Project", kind: .project, parent: nil)
        XCTAssertNotNil(parentID)
        let parentTask = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == parentID! }))

        let startDate = Calendar.current.date(from: DateComponents(year: 2026, month: 10, day: 25, hour: 9, minute: 0))!
        let dueDate = Calendar.current.date(from: DateComponents(year: 2026, month: 10, day: 28, hour: 18, minute: 0))!

        let updatedParent = store.update(
            parentTask,
            title: "Parent Project",
            notes: "",
            start: startDate,
            due: dueDate,
            contexts: [],
            flag: nil
        )
        XCTAssertTrue(updatedParent)
        XCTAssertTrue(store.canUndo)
        XCTAssertFalse(store.canRedo)

        // 3. Create child task under parent
        let childID = store.createTask(title: "Child Subtask", kind: .task, parent: parentID)
        XCTAssertNotNil(childID)
        let childTask = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == childID! }))

        // Child initially has no start/due dates
        XCTAssertNil(childTask.startDate)
        XCTAssertNil(childTask.dueDate)

        // Verify inheritedDates(in:) finds parent's dates
        let inherited = childTask.inheritedDates(in: store.snapshot.tasks)
        XCTAssertEqual(inherited.parentTitle, "Parent Project")
        XCTAssertNotNil(inherited.start)
        XCTAssertNotNil(inherited.due)
        XCTAssertEqual(Calendar.current.component(.day, from: inherited.start!), 25)
        XCTAssertEqual(Calendar.current.component(.day, from: inherited.due!), 28)

        // Test multi-level inheritance: create grandchild under child
        let grandChildID = store.createTask(title: "Grandchild Action", kind: .task, parent: childID)
        XCTAssertNotNil(grandChildID)
        let grandChild = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == grandChildID! }))
        let grandChildInherited = grandChild.inheritedDates(in: store.snapshot.tasks)
        XCTAssertEqual(grandChildInherited.parentTitle, "Parent Project")
        XCTAssertNotNil(grandChildInherited.start)
        XCTAssertNotNil(grandChildInherited.due)

        // Test undo and redo state changes
        XCTAssertTrue(store.canUndo)
        XCTAssertTrue(store.undo())
        XCTAssertTrue(store.canRedo)
        XCTAssertTrue(store.redo())
        XCTAssertFalse(store.canRedo)
        XCTAssertTrue(store.canUndo)

        // 4. Test Workload calculation helper
        let workloadTask1 = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == childID! }))
        _ = store.update(workloadTask1, title: workloadTask1.title, notes: "", start: nil, due: nil, contexts: [], flag: nil, timeRequiredMinutes: 90)
        let workloadTask2 = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == grandChildID! }))
        _ = store.update(workloadTask2, title: workloadTask2.title, notes: "", start: nil, due: nil, contexts: [], flag: nil, timeRequiredMinutes: 45)

        let reloadedChild = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == childID! }))
        let reloadedGrandChild = try XCTUnwrap(store.snapshot.tasks.first(where: { $0.id == grandChildID! }))
        XCTAssertEqual(reloadedChild.timeRequiredMinutes, 90)
        XCTAssertEqual(reloadedGrandChild.timeRequiredMinutes, 45)

        let totalMinutes = TodayWorkloadChartView.taskMinutes(in: [reloadedChild, reloadedGrandChild, reloadedChild])
        XCTAssertEqual(totalMinutes, 135) // 2h 15m
    }

    @MainActor
    func testNullableEditsPreserveReplaceClearAndReopen() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: file)
        let id = try XCTUnwrap(store.createTask(title: "Nullable fields"))
        func task() throws -> TaskItem { try XCTUnwrap(store.snapshot.byID[id]) }
        let due = try XCTUnwrap(TaskItem.calendarDate("2030-01-20"))
        let review = try XCTUnwrap(TaskItem.calendarDate("2030-01-19"))
        let recurrence = RecurrenceRuleItem(frequency: "daily", every: 2, endType: "none")
        for effort: UInt32 in [5, 9] {
            XCTAssertTrue(store.update(try task(), title: "Nullable fields", notes: "keep", start: nil, due: due,
                                       contexts: [], flag: nil, reminder: due, effortPoints: effort,
                                       recurrence: recurrence, textTags: ["keep"], reviewDate: review, reviewIntervalDays: 14))
            // Omitted optional properties must preserve saved values.
            XCTAssertTrue(store.update(try task(), title: "Nullable fields", notes: "keep", start: nil, due: due, contexts: [], flag: nil))
            let reopened = WorkspaceStore(fileURL: file)
            let saved = try XCTUnwrap(reopened.snapshot.byID[id])
            XCTAssertEqual(saved.effortPoints, effort)
            XCTAssertNotNil(saved.reminderAt)
            XCTAssertEqual(saved.recurrence, recurrence)
            XCTAssertEqual(saved.reviewDate, "2030-01-19")
            XCTAssertEqual(saved.nextReviewDate, review)
            XCTAssertEqual(saved.reviewIntervalDays, 14)
        }
        XCTAssertTrue(store.update(try task(), title: "Nullable fields", notes: "keep", start: nil, due: due,
                                   contexts: [], flag: nil, clearReminder: true, clearEffort: true,
                                   clearRecurrence: true, clearReviewDate: true, clearReviewInterval: true))
        let reopened = WorkspaceStore(fileURL: file)
        let cleared = try XCTUnwrap(reopened.snapshot.byID[id])
        XCTAssertNil(cleared.reminderAt)
        XCTAssertNil(cleared.effortPoints)
        XCTAssertNil(cleared.recurrence)
        XCTAssertNil(cleared.reviewDate)
        XCTAssertNil(cleared.reviewIntervalDays)
        XCTAssertEqual(cleared.textTags, ["keep"])
        XCTAssertEqual(cleared.notes, "keep")
    }

    @MainActor
    func testClearingReminderRemovesScheduledNotification() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let store = WorkspaceStore(fileURL: dir.appendingPathComponent("workspace.json"))
        let id = try XCTUnwrap(store.createTask(title: "Clear reminder"))
        let task = try XCTUnwrap(store.snapshot.byID[id])
        let center = UNUserNotificationCenter.current()
        let identifier = "task-\(id)"
        defer { center.removePendingNotificationRequests(withIdentifiers: [identifier]) }
        let content = UNMutableNotificationContent()
        content.title = "Clear reminder"
        let trigger = UNTimeIntervalNotificationTrigger(timeInterval: 3600, repeats: false)
        do { try await center.add(UNNotificationRequest(identifier: identifier, content: content, trigger: trigger)) }
        catch { throw XCTSkip("Simulator notification scheduling is unavailable: \(error)") }
        let before = await center.pendingNotificationRequests()
        // Without permission some simulators drop the request instead of failing.
        guard before.contains(where: { $0.identifier == identifier }) else {
            throw XCTSkip("Simulator notification scheduling is unavailable")
        }
        XCTAssertTrue(store.update(task, title: task.title, notes: "", start: nil, due: nil,
                                   contexts: [], flag: nil, clearReminder: true))
        let after = await center.pendingNotificationRequests()
        XCTAssertFalse(after.contains { $0.identifier == identifier })
    }

    @MainActor
    func testWorkloadClipsEventsToDayAndSkipsAllDayEvents() throws {
        var calendar = Calendar(identifier: .gregorian)
        calendar.timeZone = try XCTUnwrap(TimeZone(secondsFromGMT: 0))
        let today = try XCTUnwrap(calendar.date(from: DateComponents(year: 2026, month: 10, day: 23)))
        func event(_ id: String, _ startHour: Double, _ endHour: Double, allDay: Bool = false) -> TodayCalendarEvent {
            TodayCalendarEvent(id: id, title: id, startDate: today.addingTimeInterval(startHour * 3600),
                               endDate: today.addingTimeInterval(endHour * 3600), isAllDay: allDay,
                               calendarTitle: "Test", calendarColor: .blue)
        }
        let events = [event("overnight", -2, 1), event("tomorrow", 23, 26), event("outside", 25, 26),
                      event("all-day", 0, 24, allDay: true)]
        XCTAssertEqual(TodayWorkloadChartView.eventMinutes(in: events, today: today, calendar: calendar), 120)
    }

    func testAncestorDateCopyFindsEachDateAndStopsAtCycles() throws {
        let values: [[String: Any]] = [
            ["id": 1, "parent": NSNull(), "start": "2026-10-20", "due": NSNull()],
            ["id": 2, "parent": 1, "start": NSNull(), "due": "2026-10-25"],
            ["id": 3, "parent": 2, "start": NSNull(), "due": NSNull()]
        ]
        func task(_ fields: [String: Any]) throws -> TaskItem {
            var value: [String: Any] = ["title": "Ancestor", "notes": "", "children": [], "kind": "task",
                                       "status": "active", "contexts": [], "starred": false, "deleted": false]
            value.merge(fields) { _, new in new }
            return try JSONDecoder().decode(TaskItem.self, from: JSONSerialization.data(withJSONObject: value))
        }
        let tasks = try values.map(task)
        let dates = tasks[2].inheritedDates(in: tasks)
        XCTAssertEqual(dates.start, TaskItem.calendarDate("2026-10-20"))
        XCTAssertEqual(dates.due, TaskItem.calendarDate("2026-10-25"))
        let cyclic = try task(["id": 4, "parent": 4, "start": "2026-10-20"])
        XCTAssertNil(cyclic.inheritedDates(in: [cyclic]).start)
    }

    @MainActor
    func testArchivePreviewAndRemovalUseSameOptionsAndPersist() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let file = dir.appendingPathComponent("workspace.json")
        let store = WorkspaceStore(fileURL: file)
        let id = try XCTUnwrap(store.createTask(title: "Archive candidate"))
        let task = try XCTUnwrap(store.snapshot.byID[id])
        XCTAssertTrue(store.complete(task))
        let before = try Data(contentsOf: file)
        XCTAssertEqual(try store.archivePreview(olderThanDays: nil, requireAllSubtasksCompleted: true), 1)
        XCTAssertEqual(try store.archivePreview(olderThanDays: 7, requireAllSubtasksCompleted: true), 0)
        XCTAssertEqual(try Data(contentsOf: file), before)
        XCTAssertEqual(store.archiveCompleted(olderThanDays: nil, requireAllSubtasksCompleted: true), 1)
        let reopened = WorkspaceStore(fileURL: file)
        XCTAssertNil(reopened.snapshot.byID[id])
        XCTAssertTrue(store.undo())
        XCTAssertNotNil(store.snapshot.byID[id])
    }
}
