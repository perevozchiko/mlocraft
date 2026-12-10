import SwiftUI
import UniformTypeIdentifiers
import EventKit

struct ShareDocument: Identifiable {
    let id = UUID()
    let url: URL
}

struct CaptureRoute: Identifiable {
    let id = UUID()
    let reminderMode: Bool
}

enum EyeFilter: String, CaseIterable {
    case active = "active"
    case completed = "completed"
    case future = "future"
}

func flagColor(_ value: String) -> Color {
    switch value {
    case "green": .green
    case "blue": .blue
    case "yellow": .yellow
    case "orange": .orange
    case "pink": .pink
    case "purple": .purple
    default: .red
    }
}

struct ContentView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @EnvironmentObject private var quickActions: QuickActionState
    @AppStorage("selectedSection") private var selectedSection = "all"
    @State private var menuOpen = false
    @State private var sidebarDragTranslation: CGFloat = 0
    @State private var collapsed: Set<UInt64> = []
    @State private var selectedID: UInt64?
    @State private var taskActionsID: UInt64?
    @State private var editingTitleID: UInt64?
    @State private var editingTitle = ""
    @FocusState private var titleFocused: Bool
    @State private var adding = false
    @State private var addingUnder: UInt64?
    @State private var selectedTask: TaskItem?
    @State private var previewTask: TaskItem?
    @State private var noteEditorTask: TaskItem?
    @State private var contextsEditorTask: TaskItem?
    @State private var flagEditorTask: TaskItem?
    @State private var datesEditorTask: TaskItem?
    @State private var reminderEditorTask: TaskItem?
    @State private var movingTask: TaskItem?
    @State private var cloningTask: TaskItem?
    @StateObject private var location = LocationFinder()
    @State private var movingMultiple = false
    @State private var searchText = ""
    @State private var searchScopeTitle = true
    @State private var searchScopeNotes = true
    @State private var searchScopeContexts = false
    @State private var searchScopeTags = false
    @FocusState private var searchFocused: Bool
    @State private var inlineTitle = ""
    @State private var inlineParent: UInt64?
    @State private var inlineAfterID: UInt64?
    @State private var inlineAdding = false
    @State private var inlineClipboardMode: UInt64?
    @FocusState private var inlineFocused: Bool
    @State private var importing = false
    @State private var pendingImport: ImportPreview?
    @State private var backupPreview: WorkspaceFileSummary?
    @State private var shareDocument: ShareDocument?
    @State private var captureRoute: CaptureRoute?
    @State private var expandedActions = false
    @State private var showingSavedViews = false
    @State private var showingSettings = false
    @State private var showingStatistics = false
    @State private var dashboardRoute: DashboardRoute?
    @ObservedObject private var viewsConfig = ViewsConfigManager.shared
    @StateObject private var calendarEvents = CalendarEventsManager.shared
    @State private var rowTextSize: CGFloat = 16
    @State private var selectingMultiple = false
    @State private var selectedTaskIDs: Set<UInt64> = []
    @State private var showingContextFilter = false
    @State private var showingFlagFilter = false
    @State private var eyeFilter: EyeFilter = .active
    @State private var sidebarSearch = ""
    @State private var reorderMode = false
    @AppStorage("compactDensity") private var compactDensity = false
    @AppStorage("showTaskProgress") private var showTaskProgress = true
    @AppStorage("taskTitleMaxLines") private var taskTitleMaxLines = 2
    @AppStorage("notePreviewLines") private var notePreviewLines = 1
    @AppStorage("propertiesLineMode") private var propertiesLineMode = "both"
    @AppStorage("projectProgressStyle") private var projectProgressStyle = "bar"
    @AppStorage("todayIncludesDueToday") private var todayIncludesDueToday = true
    @AppStorage("todayIncludesStartedToday") private var todayIncludesStartedToday = true
    @AppStorage("todayIncludesFlagged") private var todayIncludesFlagged = true
    @AppStorage("todayIncludesOverdue") private var todayIncludesOverdue = true
    @AppStorage("todayShowEvents") private var todayShowEvents = true

    private var isUITesting: Bool {
        ProcessInfo.processInfo.arguments.contains("-ui-testing")
    }

    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    var body: some View {
        GeometryReader { geometry in
            let hasPersistentSidebar = geometry.size.width >= 700
            let sidebarWidth = min(310, geometry.size.width * 0.82)
            let sidebarReveal = min(sidebarWidth, max(0,
                (menuOpen ? sidebarWidth : 0) + sidebarDragTranslation))
            ZStack(alignment: .trailing) {
                HStack(spacing: 0) {
                    if hasPersistentSidebar { sidebar.frame(width: 260) }
                    mainContent
                        .contentShape(Rectangle())
                        .simultaneousGesture(navigationSwipe(hasPersistentSidebar: hasPersistentSidebar))
                }
                .overlay(alignment: .leading) {
                    if !hasPersistentSidebar {
                        ZStack(alignment: .leading) {
                            Color.black.opacity(0.3 * sidebarReveal / sidebarWidth).ignoresSafeArea()
                                .contentShape(Rectangle())
                                .onTapGesture { setMenuOpen(false) }
                                .accessibilityLabel("Close menu")
                                .accessibilityIdentifier("sidebarBackdrop")
                            sidebar.frame(width: sidebarWidth)
                                .offset(x: sidebarReveal - sidebarWidth)
                        }
                        .allowsHitTesting(sidebarReveal > 0)
                        .accessibilityHidden(sidebarReveal == 0)
                        .animation(.interactiveSpring(response: 0.28, dampingFraction: 0.9), value: menuOpen)
                    }
                }
                .allowsHitTesting(previewTask == nil)
                .accessibilityElement(children: .contain)
                .accessibilityHidden(previewTask != nil)
                if let task = previewTask {
                    TaskPreviewSheet(
                        taskID: task.id,
                        allTaskIDs: rows.map(\.id),
                        sectionTitle: sectionTitle,
                        editingTask: $selectedTask,
                        movingTask: $movingTask,
                        shareDocument: $shareDocument,
                        onClose: { previewTask = nil }
                    )
                    .id(task.id)
                    .frame(width: geometry.size.width, height: geometry.size.height)
                    .background(Color(uiColor: .systemBackground).ignoresSafeArea())
                    .contentShape(Rectangle())
                    .simultaneousGesture(previewDismissSwipe)
                    .accessibilityIdentifier("taskPreviewPanel")
                    .accessibilityAddTraits(.isModal)
                    .transition(isUITesting ? .identity : .move(edge: .trailing))
                }
            }
            .background {
                SidebarPanGesture(
                    isEnabled: !hasPersistentSidebar && previewTask == nil && (menuOpen || canSwipeTaskScreen),
                    isOpen: menuOpen,
                    onChanged: { translation in
                        var transaction = Transaction()
                        transaction.disablesAnimations = true
                        withTransaction(transaction) { sidebarDragTranslation = translation }
                    },
                    onEnded: { translation, velocity in
                        var open = menuOpen
                        if abs(translation) >= 60 {
                            let projectedReveal = (menuOpen ? sidebarWidth : 0) + translation + velocity * 0.2
                            open = projectedReveal > sidebarWidth / 2
                        }
                        withAnimation(.interactiveSpring(response: 0.28, dampingFraction: 0.9)) {
                            menuOpen = open
                            sidebarDragTranslation = 0
                        }
                    },
                    onCancelled: {
                        withAnimation(.interactiveSpring(response: 0.28, dampingFraction: 0.9)) {
                            sidebarDragTranslation = 0
                        }
                    }
                )
            }
            .animation(isUITesting ? nil : .easeInOut(duration: 0.25), value: previewTask?.id)
        }
        .modifier(NearbyList(isShown: selectedSection == "nearby", isCovered: menuOpen || previewTask != nil, location: location))
        .sheet(isPresented: $adding) { NewTaskSheet(parent: addingUnder ?? 0) }
        .confirmationDialog("Filter by context", isPresented: $showingContextFilter) {
            Button("All Tasks") { selectedSection = "all" }
            ForEach(store.snapshot.contexts) { context in
                Button(context.name) { selectedSection = "context:\(context.id)" }
            }
        }
        .confirmationDialog("Filter by flag", isPresented: $showingFlagFilter) {
            Button("All Tasks") { selectedSection = "all" }
            ForEach(store.snapshot.flags.filter { !$0.hidden }) { flag in
                Button(flag.name) { selectedSection = "flag:\(flag.id)" }
            }
        }
        .sheet(item: $captureRoute) { route in
            CaptureSheet(reminderMode: route.reminderMode).id(route.id)
        }
        .onAppear {
            if ProcessInfo.processInfo.arguments.contains("-ui-testing-reset") && !ProcessInfo.processInfo.arguments.contains("-ui-testing-shortcut") {
                selectedSection = "all"
            }
            handlePendingQuickAction()
            handlePendingNotificationTask()
        }
        .onChange(of: quickActions.pendingAction) { _, _ in handlePendingQuickAction() }
        .onChange(of: selectedSection) { _, _ in
            saveEditedTitle()
            selectedID = nil
            taskActionsID = nil
            selectedTaskIDs.removeAll()
            selectingMultiple = false
            inlineAdding = false
            inlineAfterID = nil
            reorderMode = false
        }
        .onChange(of: selectedID) { _, newID in
            if taskActionsID != newID { taskActionsID = nil }
        }
        .onReceive(store.$snapshot) { _ in handlePendingQuickAction() }
        .onReceive(NotificationCenter.default.publisher(for: .openTaskFromNotification)) { _ in
            handlePendingNotificationTask()
        }
        .onReceive(NotificationCenter.default.publisher(for: .selectInboxNavigation)) { _ in
            selectedSection = "inbox"
            menuOpen = false
            selectedID = nil
            searchText = ""
            captureRoute = nil
        }
        .onReceive(NotificationCenter.default.publisher(for: .selectTodayNavigation)) { _ in
            selectedSection = "today"
            menuOpen = false
            selectedID = nil
            searchText = ""
            captureRoute = nil
        }
        .onReceive(NotificationCenter.default.publisher(for: .openQuickCaptureFromShortcut)) { notif in
            menuOpen = false
            let withReminder = notif.userInfo?["reminder"] as? Bool ?? false
            captureRoute = CaptureRoute(reminderMode: withReminder)
        }
        .onOpenURL { url in
            handleDeepLink(url)
        }
        .sheet(item: $selectedTask) { TaskEditor(task: $0) }
        .sheet(item: $noteEditorTask) { NoteEditorSheet(task: $0) }
        .sheet(item: $contextsEditorTask) { ContextsSheet(task: $0) }
        .sheet(item: $flagEditorTask) { FlagPickerSheet(task: $0) }
        .sheet(item: $datesEditorTask) { StartAndDueSheet(task: $0) }
        .sheet(item: $reminderEditorTask) { ReminderSheet(task: $0) }
        .sheet(item: $movingTask) { MoveTaskSheet(task: $0) }
        .sheet(item: $cloningTask) { CloneTaskSheet(task: $0) }
        .sheet(isPresented: $movingMultiple) { MoveTaskSheet(taskIDs: Array(selectedTaskIDs)) }
        .sheet(item: $shareDocument) { ShareSheet(url: $0.url) }
        .sheet(isPresented: $showingSavedViews) { EditViewsSheet() }
        .sheet(isPresented: $showingSettings) {
            SettingsSheet(exportDocument: $shareDocument, importing: $importing, backupPreview: $backupPreview)
        }
        .sheet(isPresented: $showingStatistics) {
            WorkspaceStatisticsSheet(store: store)
        }
        .sheet(item: $dashboardRoute) { route in
            DashboardSheet(route: route).environmentObject(store)
        }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json]) { result in
            switch result {
            case .success(let url):
                do { pendingImport = try store.prepareImport(from: url) }
                catch { store.errorMessage = error.localizedDescription }
            case .failure(let error):
                if (error as? CocoaError)?.code != .userCancelled {
                    store.errorMessage = error.localizedDescription
                }
            }
        }
        .alert("Replace workspace?", isPresented: Binding(
            get: { pendingImport != nil },
            set: { if !$0, let preview = pendingImport { store.discardImport(preview); pendingImport = nil } }
        )) {
            Button("Replace", role: .destructive) {
                guard let preview = pendingImport else { return }
                pendingImport = nil
                store.importWorkspace(preview)
                selectedID = nil
            }
            Button("Cancel", role: .cancel) {
                if let preview = pendingImport { store.discardImport(preview) }
                pendingImport = nil
            }
        } message: {
            if let summary = pendingImport?.summary {
                Text(String(format: Bundle.main.localizedString(
                    forKey: "ImportSummary",
                    value: "Version %u, %ld tasks, %ld projects, %ld views. The current workspace will be saved before replacement.",
                    table: nil
                ), summary.version, summary.tasks, summary.projects, summary.views))
            }
        }
        .alert("Restore backup?", isPresented: Binding(
            get: { backupPreview != nil },
            set: { if !$0 { backupPreview = nil } }
        )) {
            Button("Restore", role: .destructive) {
                backupPreview = nil
                store.restoreBackup()
                selectedID = nil
            }
            Button("Cancel", role: .cancel) { backupPreview = nil }
        } message: {
            if let summary = backupPreview {
                Text(String(format: Bundle.main.localizedString(
                    forKey: "BackupSummary",
                    value: "Backup contains %ld tasks and %ld projects. The current file will be saved separately.",
                    table: nil
                ), summary.tasks, summary.projects))
            }
        }
    }

    private var selectedTaskItem: TaskItem? {
        guard let selectedID else { return nil }
        return store.snapshot.byID[selectedID]
    }

    private var orderedSelectedTaskIDs: [UInt64] {
        let visible = rows.map(\.id).filter(selectedTaskIDs.contains)
        return visible + selectedTaskIDs.subtracting(visible).sorted()
    }

    private var sectionTitle: String {
        switch selectedSection {
        case "all": return String(localized: "All Tasks")
        case "today": return String(localized: "Today")
        case "active": return "Active Actions"
        case "goals": return "Goals"
        case "review": return "Review"
        case "active_context": return "Active by Context"
        case "active_project": return "Active by Project"
        case "active_flag": return "Active by Flag"
        case "active_starred": return "Active Starred"
        case "active_goals": return "Active Goals"
        case "start_7_days": return "Start Next 7 days"
        case "start_30_days": return "Start Next 30 days"
        case "due_7_days": return "Due Next 7 days"
        case "due_30_days": return "Due Next 30 days"
        case "overdue": return "Overdue"
        case "inbox": return String(localized: "Inbox")
        case "starred": return String(localized: "Starred")
        case "projects": return String(localized: "Projects")
        case "completed": return "Completed Recently"
        case "modified": return "Modified Recently"
        case "nearby": return String(localized: "Nearby")
        default:
            if selectedSection.starts(with: "context:") {
                let id = UInt64(selectedSection.dropFirst("context:".count)) ?? 0
                return store.snapshot.contexts.first(where: { $0.id == id })?.name ?? String(localized: "Context")
            } else if selectedSection.starts(with: "flag:") {
                let id = UInt64(selectedSection.dropFirst("flag:".count)) ?? 0
                return store.snapshot.flags.first(where: { $0.id == id })?.name ?? String(localized: "Flag")
            } else {
                return selectedSavedView?.name ?? String(localized: "All Tasks")
            }
        }
    }

    private var selectedSavedView: SavedView? {
        store.snapshot.views.first { "view:\($0.id)" == selectedSection }
    }

    private var currentSearchScopes: SearchScopes {
        SearchScopes(
            title: searchScopeTitle,
            notes: searchScopeNotes,
            contexts: searchScopeContexts,
            textTags: searchScopeTags
        )
    }

    private var rows: [TaskRow] {
        let base = activeRows
        let now = Date()
        let filteredBase: [TaskRow]
        if eyeFilter != .future, selectedSavedView?.filter?.selectsStartDates != true {
            // Hide future tasks (where start date is strictly in the future)
            filteredBase = base.filter { row in
                if row.task.actionBlockers?.contains("start_date") == true { return false }
                if let start = row.task.startDate, start > now {
                    return false
                }
                return true
            }
        } else {
            filteredBase = base
        }

        guard eyeFilter == .completed, selectedSection != "completed" else { return filteredBase }
        let snapshot = store.snapshot
        let scopes = currentSearchScopes
        let completed = snapshot.tasks.filter { task in
            guard !task.deleted, task.status == .completed else { return false }
            switch selectedSection {
            case "inbox": return task.parent == snapshot.inbox
            case "starred": return task.starred
            case "projects": return task.kind == .project
            case "today": return false
            case "all": return true
            default:
                if selectedSection.starts(with: "context:") {
                    return UInt64(selectedSection.dropFirst("context:".count)).map(task.contexts.contains) ?? false
                }
                if selectedSection.starts(with: "flag:") {
                    return task.flag == UInt64(selectedSection.dropFirst("flag:".count))
                }
                return false
            }
        }.filter { task in
            guard !searchText.isEmpty else { return true }
            let checkTitle = scopes.title || (!scopes.notes && !scopes.contexts && !scopes.textTags)
            if checkTitle && task.title.localizedCaseInsensitiveContains(searchText) { return true }
            if scopes.notes && task.notes.localizedCaseInsensitiveContains(searchText) { return true }
            if scopes.contexts && task.contexts.contains(where: { cid in
                snapshot.contexts.first(where: { $0.id == cid })?.name.localizedCaseInsensitiveContains(searchText) == true
            }) { return true }
            if scopes.textTags && task.textTags.contains(where: { $0.localizedCaseInsensitiveContains(searchText) }) { return true }
            return false
        }
        return filteredBase + completed.map { TaskRow(task: $0, depth: 0) }
    }

    private var todayTaskIDs: [UInt64] {
        let calendar = Calendar.current
        let today = calendar.startOfDay(for: .now)
        return store.snapshot.tasks.filter { task in
            guard !task.deleted, task.status == .active, task.kind == .task else { return false }
            let due = task.dueDate.map(calendar.startOfDay)
            let start = task.startDate.map(calendar.startOfDay)
            return (todayIncludesDueToday && due == today)
                || (todayIncludesStartedToday && start == today)
                || (todayIncludesFlagged && task.flag != nil)
                || (todayIncludesOverdue && due.map { $0 < today } == true)
        }.map(\.id)
    }

    private var activeRows: [TaskRow] {
        let snapshot = store.snapshot
        let scopes = currentSearchScopes
        switch selectedSection {
        case "completed":
            return snapshot.tasks.filter { !$0.deleted && $0.status == .completed }
                .sorted { ($0.modifiedDate ?? .distantPast) > ($1.modifiedDate ?? .distantPast) }
                .prefix(100)
                .filter { task in
                    guard !searchText.isEmpty else { return true }
                    let checkTitle = scopes.title || (!scopes.notes && !scopes.contexts && !scopes.textTags)
                    if checkTitle && task.title.localizedCaseInsensitiveContains(searchText) { return true }
                    if scopes.notes && task.notes.localizedCaseInsensitiveContains(searchText) { return true }
                    if scopes.contexts && task.contexts.contains(where: { cid in
                        snapshot.contexts.first(where: { $0.id == cid })?.name.localizedCaseInsensitiveContains(searchText) == true
                    }) { return true }
                    if scopes.textTags && task.textTags.contains(where: { $0.localizedCaseInsensitiveContains(searchText) }) { return true }
                    return false
                }
                .map { TaskRow(task: $0, depth: 0) }
        case "modified":
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active }
                .sorted { ($0.modifiedDate ?? .distantPast) > ($1.modifiedDate ?? .distantPast) }
                .prefix(100).map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "nearby":
            let ids = location.point.map(store.nearbyActions) ?? []
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "today": return snapshot.rows(in: todayTaskIDs, expandingChildren: false, search: searchText, scopes: scopes)
        case "active": return snapshot.rows(in: snapshot.activeActions, expandingChildren: false, search: searchText, scopes: scopes)
        case "goals":
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.goal != "none" }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "review":
            return snapshot.rows(in: snapshot.pendingReviews ?? [], expandingChildren: false, search: searchText, scopes: scopes)
        case "active_context":
            let ids = snapshot.activeActions.filter { !(snapshot.byID[$0]?.contexts.isEmpty ?? true) }
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "active_project":
            let ids = snapshot.activeActions.filter {
                guard let p = snapshot.byID[$0]?.parent else { return false }
                return snapshot.byID[p]?.kind != .task
            }
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "active_flag":
            let ids = snapshot.activeActions.filter { (snapshot.byID[$0]?.flag ?? 0) > 0 }
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "active_starred":
            let ids = snapshot.activeActions.filter { snapshot.byID[$0]?.starred == true }
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "active_goals":
            let ids = snapshot.activeActions.filter { snapshot.byID[$0]?.goal != "none" }
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "start_7_days":
            let maxD = Calendar.current.date(byAdding: .day, value: 7, to: Date()) ?? Date()
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && ($0.startDate ?? .distantFuture) <= maxD }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "start_30_days":
            let maxD = Calendar.current.date(byAdding: .day, value: 30, to: Date()) ?? Date()
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && ($0.startDate ?? .distantFuture) <= maxD }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "due_7_days":
            let maxD = Calendar.current.date(byAdding: .day, value: 7, to: Date()) ?? Date()
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && ($0.dueDate ?? .distantFuture) <= maxD }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "due_30_days":
            let maxD = Calendar.current.date(byAdding: .day, value: 30, to: Date()) ?? Date()
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && ($0.dueDate ?? .distantFuture) <= maxD }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "overdue":
            let startOfToday = Calendar.current.startOfDay(for: Date())
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && ($0.dueDate ?? .distantFuture) < startOfToday }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "inbox": return snapshot.rows(in: snapshot.inboxTasks, expandingChildren: true, collapsed: collapsed, search: searchText, scopes: scopes)
        case "starred":
            let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.starred }.map(\.id)
            return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
        case "projects":
            return snapshot.rows(in: snapshot.projectOutlineRoots, expandingChildren: true,
                                 collapsed: collapsed, search: searchText, scopes: scopes)
        case "all":
            return snapshot.rows(in: snapshot.roots, expandingChildren: true,
                                 collapsed: collapsed, search: searchText, scopes: scopes)
        default:
            if selectedSection.starts(with: "context:") {
                let id = UInt64(selectedSection.dropFirst("context:".count)) ?? 0
                let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.contexts.contains(id) }.map(\.id)
                return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
            } else if selectedSection.starts(with: "flag:") {
                let id = UInt64(selectedSection.dropFirst("flag:".count)) ?? 0
                let ids = snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.flag == id }.map(\.id)
                return snapshot.rows(in: ids, expandingChildren: false, search: searchText, scopes: scopes)
            } else {
                guard let view = selectedSavedView else { return [] }
                return snapshot.rows(for: view, includeCompleted: eyeFilter == .completed, collapsed: collapsed,
                                     search: searchText, scopes: scopes)
            }
        }
    }

    private var mainContent: some View {
        VStack(spacing: 0) {
            if selectingMultiple {
                HStack {
                    Button(selectedTaskIDs.count == rows.count && !rows.isEmpty ? "None" : "All") {
                        if selectedTaskIDs.count == rows.count && !rows.isEmpty {
                            selectedTaskIDs.removeAll()
                        } else {
                            selectedTaskIDs = Set(rows.map(\.id))
                        }
                    }
                    .accessibilityIdentifier("multiselectToggleAll")
                    Spacer()
                    Text("\(selectedTaskIDs.count) Selected")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(.primary)
                        .accessibilityIdentifier("multiselectCount")
                    Spacer()
                    Button("Done") { endMultiselect() }
                        .accessibilityIdentifier("multiselectDone")
                }
                .font(.subheadline)
                .foregroundStyle(green)
                .padding(.horizontal, 16)
                .frame(height: 44)
                .background(Color(uiColor: .secondarySystemBackground))
            } else {
                HStack(spacing: 10) {
                    Button {
                        setMenuOpen(!menuOpen)
                    } label: {
                        Image(systemName: "line.3.horizontal")
                            .font(.system(size: 20, weight: .semibold))
                    }
                        .accessibilityLabel("Open menu")
                        .accessibilityIdentifier("openMenu")
                    Spacer()
                    Text(sectionTitle)
                        .accessibilityIdentifier("currentSectionTitle")
                        .font(.headline)
                        .foregroundStyle(.primary)
                        .lineLimit(1)
                    Spacer()
                    Button { reorderMode.toggle() } label: {
                        Image(systemName: "arrow.up.and.down.and.arrow.left.and.right")
                            .font(.system(size: 20, weight: .medium))
                    }
                    .accessibilityLabel("Reorder tasks")
                    .accessibilityValue(reorderMode ? "On" : "Off")
                }
                .foregroundStyle(green)
                .padding(.horizontal, 18)
                .frame(height: 52)
                .background(Color(uiColor: .secondarySystemBackground))
            }

            VStack(spacing: 8) {
                HStack(spacing: 8) {
                    Image(systemName: "line.3.horizontal.decrease")
                        .font(.system(size: 16, weight: .regular))
                        .foregroundStyle(.secondary)
                    TextField(selectingMultiple ? "" : "Filter tasks", text: $searchText)
                        .focused($searchFocused)
                        .accessibilityIdentifier("taskFilter")
                    if !searchText.isEmpty {
                        Button { searchText = "" } label: { Image(systemName: "xmark.circle.fill") }
                            .accessibilityLabel("Clear filter")
                    }
                    if searchFocused || !searchText.isEmpty {
                        Button("Done") {
                            searchFocused = false
                        }
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(green)
                        .accessibilityIdentifier("searchDone")
                    }
                }
                .padding(selectingMultiple ? 6 : 11)
                .background(Color(uiColor: .systemBackground), in: RoundedRectangle(cornerRadius: 9))

                if searchFocused || !searchText.isEmpty {
                    HStack(spacing: 8) {
                        searchScopeChip(title: "Title", isOn: $searchScopeTitle)
                        searchScopeChip(title: "Notes", isOn: $searchScopeNotes)
                        searchScopeChip(title: "Contexts", isOn: $searchScopeContexts)
                        searchScopeChip(title: "Text Tag", isOn: $searchScopeTags)
                        Spacer()
                    }
                    .padding(.horizontal, 2)
                    .transition(.opacity.combined(with: .move(edge: .top)))
                }
            }
            .padding(.horizontal, selectingMultiple ? 8 : 12)
            .padding(.vertical, selectingMultiple ? 5 : 8)
            .background(Color(uiColor: .secondarySystemBackground))

            ScrollViewReader { scrollProxy in
                List {
                    if selectedSection == "today" {
                        TodayWorkloadChartView(tasks: store.snapshot.visible(todayTaskIDs), calendarManager: calendarEvents)
                        if todayShowEvents {
                            TodayCalendarEventsView(calendarManager: calendarEvents)
                        }
                    }
                    if selectedSection == "today" && rows.isEmpty && !inlineAdding {
                        Text(searchText.isEmpty ? "No tasks in this view" : "No matching tasks")
                            .foregroundStyle(.secondary)
                    }
                    let groupHeaders = TaskRow.groupHeaders(rows)
                    ForEach(rows) { row in
                        if let title = groupHeaders[row.id] {
                            Text(title)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(.secondary)
                                .accessibilityAddTraits(.isHeader)
                                .moveDisabled(true)
                        }
                        taskRow(row)
                        if inlineAdding && inlineAfterID == row.id {
                            inlineTaskRow(depth: inlineParent == row.id ? row.depth + 1 : row.depth)
                        }
                    }
                    .onMove(perform: selectingMultiple ? nil : moveRow)
                    if inlineAdding && (inlineAfterID == nil || !rows.contains(where: { $0.id == inlineAfterID })) {
                        inlineTaskRow(depth: inlineParent.flatMap { pid in rows.first(where: { $0.id == pid })?.depth.advanced(by: 1) } ?? 0)
                    }
                }
                .environment(\.editMode, .constant(reorderMode ? .active : .inactive))
                .listStyle(.plain)
                .overlay {
                    if selectedSection != "today" && rows.isEmpty && !inlineAdding {
                        ContentUnavailableView(searchText.isEmpty ? "No tasks in this view" : "No matching tasks",
                                               systemImage: "checkmark.circle")
                    }
                }
                .onChange(of: inlineAdding) { _, adding in
                    // iOS 18 does not reveal an offscreen List row just by focusing its field.
                    if adding { scrollProxy.scrollTo("inlineTaskEntry", anchor: .bottom) }
                }
                .onChange(of: inlineAfterID) { _, _ in
                    if inlineAdding { scrollProxy.scrollTo("inlineTaskEntry", anchor: .bottom) }
                }
            }
        }
        .safeAreaInset(edge: .bottom, spacing: 0) { bottomBar }
    }

    private var canSwipeTaskScreen: Bool {
        !selectingMultiple && !reorderMode && !inlineAdding && editingTitleID == nil && !searchFocused
    }

    private func navigationSwipe(hasPersistentSidebar: Bool) -> some Gesture {
        DragGesture(minimumDistance: 30)
            .onEnded { value in
                guard (!menuOpen || hasPersistentSidebar), canSwipeTaskScreen,
                      isHorizontalNavigationSwipe(value) else { return }
                if value.translation.width < 0, let task = selectedTaskItem, !task.deleted {
                    taskActionsID = nil
                    inlineClipboardMode = nil
                    previewTask = task
                }
            }
    }

    private var previewDismissSwipe: some Gesture {
        DragGesture(minimumDistance: 30)
            .onEnded { value in
                guard value.translation.width > 0,
                      isHorizontalNavigationSwipe(value) else { return }
                previewTask = nil
            }
    }

    private func isHorizontalNavigationSwipe(_ value: DragGesture.Value) -> Bool {
        abs(value.translation.width) >= 60 &&
            abs(value.translation.width) > abs(value.translation.height) * 1.5
    }

    private func setMenuOpen(_ open: Bool) {
        if isUITesting {
            menuOpen = open
        } else {
            withAnimation { menuOpen = open }
        }
    }

    private func taskRow(_ row: TaskRow) -> some View {
        let task = row.task
        let hasChildren = !store.snapshot.visible(task.children).isEmpty
        let isSelected = selectedID == task.id || selectedTaskIDs.contains(task.id)
        return VStack(spacing: 0) {
            HStack(spacing: 8) {
                if hasChildren {
                    Button { if !collapsed.insert(task.id).inserted { collapsed.remove(task.id) } } label: {
                        Image(systemName: collapsed.contains(task.id) ? "chevron.right" : "chevron.down")
                            .frame(width: 22, height: 34)
                    }
                    .accessibilityLabel(collapsed.contains(task.id) ? "Expand" : "Collapse")
                    .accessibilityIdentifier("expand-\(task.id)")
                } else {
                    Color.clear.frame(width: 22, height: 34)
                }
                if !selectingMultiple {
                    Button { store.complete(task) } label: {
                        Group {
                            if task.kind == .folder {
                                TaskFolderIcon()
                            } else {
                                Image(systemName: task.status == .completed ? "checkmark.square" : task.kind == .task ? "square" : "square.stack")
                            }
                        }
                        .font(.title3)
                        .frame(width: 30, height: 38)
                    }
                    .disabled(task.kind == .folder || task.status != .active)
                    .accessibilityLabel("Complete \(task.title)")
                    .accessibilityIdentifier("complete-\(task.id)")
                }
                if editingTitleID == task.id && !selectingMultiple {
                    TextField("Task title", text: $editingTitle)
                        .font(.system(size: rowTextSize))
                        .focused($titleFocused)
                        .submitLabel(.done)
                        .onSubmit { saveEditedTitle() }
                        .onChange(of: titleFocused) { _, focused in
                            if !focused && editingTitleID == task.id { saveEditedTitle() }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .frame(minHeight: 38)
                        .accessibilityIdentifier("inlineEditTitle")
                } else {
                    Button { handleTaskTap(task) } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            HStack(spacing: 5) {
                                if selectingMultiple {
                                    Image(systemName: selectedTaskIDs.contains(task.id) ? "checkmark.circle.fill" : "circle")
                                        .font(.system(size: 20))
                                        .foregroundStyle(selectedTaskIDs.contains(task.id) ? green : Color(uiColor: .tertiaryLabel))
                                        .frame(width: 24)
                                }
                                Text(task.title).font(.system(size: rowTextSize))
                                    .bold(task.style.bold)
                                    .italic(task.style.italic)
                                    .foregroundStyle(task.style.color ?? (task.status == .completed ? .secondary : .primary))
                                    .strikethrough(task.status == .completed || task.style.strikethrough)
                                    .lineLimit(taskTitleMaxLines)
                            }
                            if notePreviewLines > 0, !task.notes.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                                Text(task.notes.trimmingCharacters(in: .whitespacesAndNewlines))
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                                    .lineLimit(notePreviewLines)
                            }
                            if propertiesLineMode != "none" {
                                let contexts = (propertiesLineMode == "both" || propertiesLineMode == "contexts") ? task.contexts.compactMap { cid in store.snapshot.contexts.first(where: { $0.id == cid })?.name }.map { "@\($0)" }.joined(separator: " ") : ""
                                let dateStr = (propertiesLineMode == "both" || propertiesLineMode == "date") ? (task.dueLabel ?? task.startLabel) : nil
                                if !contexts.isEmpty || dateStr != nil {
                                    HStack(spacing: 8) {
                                        if !contexts.isEmpty {
                                            Text(contexts).font(.caption2).foregroundStyle(.blue)
                                        }
                                        if let dateStr {
                                            Text(dateStr).font(.caption2).foregroundStyle(.secondary)
                                        }
                                    }
                                }
                            }
                            if showTaskProgress, task.kind == .project, let progress = task.progress, projectProgressStyle != "none" {
                                switch projectProgressStyle {
                                case "pie":
                                    HStack(spacing: 6) {
                                        ZStack {
                                            Circle().stroke(Color.secondary.opacity(0.3), lineWidth: 2)
                                            Circle().trim(from: 0, to: progress)
                                                .stroke(green, lineWidth: 2)
                                                .rotationEffect(.degrees(-90))
                                        }
                                        .frame(width: 12, height: 12)
                                        Text("\(Int(progress * 100))%").font(.caption2).foregroundStyle(.secondary)
                                    }
                                case "percent":
                                    Text("\(Int(progress * 100))%").font(.caption2.bold()).foregroundStyle(green)
                                default:
                                    ProgressView(value: progress).tint(green)
                                }
                            }
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .frame(minHeight: 38)
                        .contentShape(Rectangle())
                    }
                    .overlay {
                        TaskTitleGestureOverlay(
                            onTap: { handleTaskTap(task) },
                            onDoubleTap: { if !selectingMultiple { beginEditingTitle(task) } },
                            onLongPress: { if !selectingMultiple { showTaskActions(for: task) } }
                        )
                    }
                    .accessibilityIdentifier("task-\(task.id)")
                    .accessibilityLabel(task.title)
                    .accessibilityValue(selectingMultiple ? (selectedTaskIDs.contains(task.id) ? "Selected" : "Not selected") : taskAccessibilityDetails(task))
                }
                Button { flagEditorTask = task } label: {
                    Image(systemName: task.flag == nil ? "flag" : "flag.fill")
                        .foregroundStyle(store.snapshot.flags.first(where: { $0.id == task.flag }).map { flagColor($0.color) } ?? .gray)
                        .frame(width: 26, height: 38)
                }
                .accessibilityLabel("Flag \(task.title)")
                .accessibilityIdentifier("rowFlag-\(task.id)")
                .accessibilityValue(store.snapshot.flags.first(where: { $0.id == task.flag })?.name ?? "None")
                .disabled(selectingMultiple)
                Button { store.star(task) } label: {
                    Image(systemName: task.starred ? "star.fill" : "star")
                        .foregroundStyle(task.starred ? .yellow : .gray)
                        .frame(width: 34, height: 38)
                }
                .accessibilityLabel(task.starred ? "Unstar \(task.title)" : "Star \(task.title)")
                .accessibilityIdentifier("star-\(task.id)")
                .disabled(selectingMultiple)
            }
            .buttonStyle(.plain)
            .padding(.leading, CGFloat(min(row.depth, 8)) * 20)
            .padding(.horizontal, 10)
            .frame(minHeight: max(compactDensity ? 40 : 48, rowTextSize * (compactDensity ? 2.5 : 3)))
            .background(isSelected ? Color.blue.opacity(0.12) : Color(uiColor: .systemBackground))

            if taskActionsID == task.id && selectedID == task.id && !selectingMultiple {
                inlineTaskBar(for: task)
            }
        }
        .listRowInsets(EdgeInsets())
        .listRowSeparator(.visible)
    }

    private func handleTaskTap(_ task: TaskItem) {
        // A title tap can finish after the simultaneous swipe presents its preview.
        guard previewTask == nil else { return }
        if selectingMultiple {
            if !selectedTaskIDs.insert(task.id).inserted { selectedTaskIDs.remove(task.id) }
            return
        }
        taskActionsID = nil
        inlineClipboardMode = nil
        selectedID = selectedID == task.id ? nil : task.id
    }

    private func taskAccessibilityDetails(_ task: TaskItem) -> String {
        let contexts = task.contexts.compactMap { id in store.snapshot.contexts.first { $0.id == id }?.name }
        return ([task.notes] + contexts + [task.due ?? task.start ?? ""])
            .filter { !$0.isEmpty }.joined(separator: ", ")
    }

    private func showTaskActions(for task: TaskItem) {
        saveEditedTitle()
        selectedID = task.id
        taskActionsID = task.id
        inlineClipboardMode = nil
    }

    private func beginEditingTitle(_ task: TaskItem) {
        saveEditedTitle()
        taskActionsID = nil
        selectedID = task.id
        editingTitleID = task.id
        editingTitle = task.title
        titleFocused = true
    }

    private func saveEditedTitle() {
        guard let id = editingTitleID else { return }
        let title = editingTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        editingTitleID = nil
        titleFocused = false
        if !title.isEmpty { _ = store.renameTask(id, title: title) }
    }

    private func searchScopeChip(title: String, isOn: Binding<Bool>) -> some View {
        Button {
            isOn.wrappedValue.toggle()
        } label: {
            Text(title)
                .font(.caption.weight(.medium))
                .padding(.horizontal, 10)
                .padding(.vertical, 4)
                .background(isOn.wrappedValue ? green.opacity(0.18) : Color(uiColor: .tertiarySystemFill), in: Capsule())
                .overlay(
                    Capsule()
                        .stroke(isOn.wrappedValue ? green : Color.clear, lineWidth: 1)
                )
                .foregroundStyle(isOn.wrappedValue ? green : .secondary)
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("scope-\(title.lowercased().replacingOccurrences(of: " ", with: "-"))")
    }

    private func inlineTaskBar(for task: TaskItem) -> some View {
        VStack(spacing: 0) {
            Image(systemName: "triangle.fill")
                .font(.system(size: 7))
                .foregroundStyle(Color(uiColor: .tertiarySystemFill))
                .offset(y: 1)
            HStack(spacing: 0) {
                if inlineClipboardMode == task.id {
                    inlineBarButton("Copy", icon: "doc.on.doc", id: "clipboard-copy") {
                        store.copyToClipboard(task)
                    }
                    inlineBarButton("Cut", icon: "scissors", id: "clipboard-cut") {
                        store.cutToClipboard(task)
                    }
                    inlineBarButton("Paste Sibling", icon: "arrow.turn.down.left", id: "clipboard-paste", disabled: store.clipboard == nil) {
                        _ = store.pasteAsSibling(of: task)
                    }
                    inlineBarButton("Paste Subtask", icon: "arrow.turn.down.right", id: "clipboard-paste-subtask", disabled: store.clipboard == nil) {
                        _ = store.pasteAsChild(of: task)
                        collapsed.remove(task.id)
                    }
                    inlineBarButton("Done", icon: "checkmark", id: "clipboard-done") {
                        inlineClipboardMode = nil
                    }
                } else {
                    inlineBarButton("Notes", icon: "doc.text", id: "actionStrip-notes") {
                        noteEditorTask = task
                    }
                    inlineBarButton("Contexts", icon: "at", id: "actionStrip-contexts") {
                        contextsEditorTask = task
                    }
                    inlineBarButton("Dates", icon: "calendar", id: "actionStrip-dates") {
                        datesEditorTask = task
                    }
                    inlineBarButton("Clipboard", icon: "doc.on.clipboard", id: "actionStrip-clipboard") {
                        inlineClipboardMode = task.id
                    }
                    inlineBarButton("Reminder", icon: "bell", id: "actionStrip-reminder") {
                        reminderEditorTask = task
                    }
                    inlineBarButton("More >", icon: "ellipsis", id: "actionStrip-more") {
                        selectedTask = task
                    }
                }
            }
            .padding(.vertical, 6)
            .padding(.horizontal, 8)
            .background(Color(uiColor: .tertiarySystemFill))
            .clipShape(RoundedRectangle(cornerRadius: 8))
        }
        .padding(.horizontal, 10)
        .padding(.bottom, 6)
    }

    private func inlineBarButton(_ title: String, icon: String, id: String, disabled: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            VStack(spacing: 3) {
                Image(systemName: icon)
                    .font(.system(size: 14))
                Text(title)
                    .font(.system(size: 10, weight: .medium))
                    .lineLimit(1)
            }
            .frame(maxWidth: .infinity)
            .padding(.vertical, 4)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .foregroundStyle(disabled ? Color.secondary.opacity(0.4) : green)
        .disabled(disabled)
        .accessibilityLabel(title)
        .accessibilityIdentifier(id)
    }

    private func inlineTaskRow(depth: Int) -> some View {
        HStack(spacing: 8) {
            Image(systemName: "square").frame(width: 30)
            TextField("New task", text: $inlineTitle)
                .focused($inlineFocused)
                .submitLabel(.return)
                .onSubmit { submitInlineTask() }
                .accessibilityIdentifier("inlineTaskTitle")
            Button("Save", action: saveInlineTask)
                .disabled(inlineTitle.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .accessibilityIdentifier("saveInlineTask")
        }
        .padding(.leading, CGFloat(min(depth, 8)) * 20)
        .padding(.horizontal, 16)
        .frame(minHeight: 44)
        .listRowInsets(EdgeInsets())
        .listRowBackground(Color.blue.opacity(0.12))
        .id("inlineTaskEntry")
        .onAppear { inlineFocused = true }
    }

    private var bottomBar: some View {
        VStack(spacing: 0) {
            if expandedActions && !selectingMultiple {
                actionGrid
                    .transition(isUITesting ? .identity : .move(edge: .bottom).combined(with: .opacity))
                Divider()
            }
            HStack(spacing: 0) {
                if selectingMultiple {
                    multiselectAction("Move", icon: "arrow.up.and.down.and.arrow.left.and.right", id: "multiselectMove") {
                        movingMultiple = true
                    }
                    multiselectAction("Copy", icon: "doc.on.doc", id: "multiselectCopy") {
                        store.copyToClipboard(orderedSelectedTaskIDs)
                        endMultiselect()
                    }
                    multiselectAction("Cut", icon: "scissors", id: "multiselectCut") {
                        store.cutToClipboard(orderedSelectedTaskIDs)
                        endMultiselect()
                    }
                    multiselectAction("Delete", icon: "trash", id: "multiselectDelete", destructive: true) {
                        if store.trash(selectedTaskIDs.sorted()) {
                            selectedTaskIDs.removeAll()
                        }
                    }
                } else {
                    Button {
                        beginInlineTask()
                    } label: {
                        Label("Add task", systemImage: "plus.square")
                            .frame(width: 44, height: 44)
                            .contentShape(Rectangle())
                    }
                        .accessibilityIdentifier("addTask")
                    if let task = selectedTaskItem, !task.deleted {
                        Button {
                            inlineParent = task.id
                            inlineAfterID = task.id
                            collapsed.remove(task.id)
                            inlineTitle = ""
                            inlineAdding = true
                            inlineFocused = true
                        } label: {
                            Label("Add child", systemImage: "plus.square.on.square")
                                .frame(width: 44, height: 44)
                                .contentShape(Rectangle())
                        }
                            .accessibilityIdentifier("addChildTask")
                        Button { cycleEyeFilter() } label: {
                            eyeFilterButtonContent
                        }
                        .accessibilityLabel(eyeFilterAccessibilityLabel)
                        .accessibilityIdentifier("toggleCompleted")
                        Button { selectedTask = task } label: {
                            Label("Edit", systemImage: "square.and.pencil")
                                .frame(width: 44, height: 44)
                                .contentShape(Rectangle())
                        }
                            .accessibilityIdentifier("editSelectedTask")
                        Menu {
                            Button("Preview", systemImage: "eye") { previewTask = task }
                            Button("Move", systemImage: "folder") { movingTask = task }
                            if task.id != store.snapshot.inbox {
                                Button("Create copy", systemImage: "plus.square.on.square") { cloningTask = task }
                            }
                            Button("Trash", systemImage: "trash", role: .destructive) {
                                store.trash(task)
                                selectedID = nil
                            }
                        } label: {
                            Image(systemName: "ellipsis")
                                .frame(width: 44, height: 44)
                                .contentShape(Rectangle())
                                .accessibilityLabel("More actions")
                        }
                    } else {
                        Button { addingUnder = nil; adding = true } label: {
                            Label("New project", systemImage: "plus.square.on.square")
                                .frame(width: 44, height: 44)
                                .contentShape(Rectangle())
                        }
                            .accessibilityIdentifier("addProject")
                        Button { cycleEyeFilter() } label: {
                            eyeFilterButtonContent
                        }
                        .accessibilityLabel(eyeFilterAccessibilityLabel)
                        .accessibilityIdentifier("toggleCompleted")
                    }
                    Button {
                        if let task = selectedTaskItem, !store.snapshot.visible(task.children).isEmpty, !collapsed.contains(task.id) {
                            collapsed.insert(task.id)
                        } else if inlineAdding {
                            inlineAdding = false
                            inlineTitle = ""
                        } else {
                            selectedID = nil
                            inlineClipboardMode = nil
                        }
                    } label: {
                        Label("Back", systemImage: "arrow.left")
                            .frame(width: 44, height: 44)
                            .contentShape(Rectangle())
                    }
                        .accessibilityIdentifier("backButton")
                    Spacer()
                    Button {
                        if isUITesting {
                            expandedActions.toggle()
                        } else {
                            withAnimation { expandedActions.toggle() }
                        }
                    } label: {
                        Image(systemName: expandedActions ? "chevron.down" : "chevron.up")
                            .font(.system(size: 20, weight: .semibold))
                            .frame(width: 44, height: 44)
                            .contentShape(Rectangle())
                    }
                    .accessibilityLabel("Expanded actions")
                }
            }
            .font(.system(size: 24, weight: .regular))
            .labelStyle(.iconOnly)
            .foregroundStyle(green)
            .padding(.horizontal, 16)
            .frame(minHeight: 54)
            .background(Color(uiColor: .secondarySystemBackground))
        }
    }

    private var eyeFilterAccessibilityLabel: String {
        switch eyeFilter {
        case .active: return "Show only active tasks"
        case .completed: return "Show completed tasks"
        case .future: return "Show future tasks"
        }
    }

    private func cycleEyeFilter() {
        switch eyeFilter {
        case .active: eyeFilter = .completed
        case .completed: eyeFilter = .future
        case .future: eyeFilter = .active
        }
    }

    @ViewBuilder
    private var eyeFilterButtonContent: some View {
        ZStack(alignment: .bottomTrailing) {
            Image(systemName: "eye")
                .font(.system(size: 19))
                .frame(width: 44, height: 44)
            switch eyeFilter {
            case .active:
                EmptyView()
            case .completed:
                Image(systemName: "checkmark")
                    .font(.system(size: 8, weight: .black))
                    .foregroundStyle(green)
                    .padding(2)
                    .background(Color(uiColor: .systemBackground), in: Circle())
                    .offset(x: -8, y: -8)
            case .future:
                Image(systemName: "clock")
                    .font(.system(size: 8, weight: .bold))
                    .foregroundStyle(.blue)
                    .padding(2)
                    .background(Color(uiColor: .systemBackground), in: Circle())
                    .offset(x: -8, y: -8)
            }
        }
        .contentShape(Rectangle())
    }

    private func multiselectAction(_ title: String, icon: String, id: String,
                                   destructive: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: icon)
                .font(.system(size: 21, weight: .regular))
                .frame(maxWidth: .infinity)
                .frame(height: 44)
                .contentShape(Rectangle())
        }
        .disabled(selectedTaskIDs.isEmpty)
        .foregroundStyle(destructive ? .red : green)
        .accessibilityLabel(title)
        .accessibilityIdentifier(id)
    }

    private func endMultiselect() {
        selectingMultiple = false
        selectedTaskIDs.removeAll()
    }

    private var actionGrid: some View {
        VStack(spacing: 14) {
            HStack {
                gridButton("Undo", icon: "arrow.uturn.backward", isEnabled: store.canUndo) { _ = store.undo() }
                gridButton("Redo", icon: "arrow.uturn.forward", isEnabled: store.canRedo) { _ = store.redo() }
                gridButton("Zoom In", icon: "plus.magnifyingglass", isEnabled: rowTextSize < 28) { rowTextSize = min(28, rowTextSize + 2) }
                gridButton("Zoom Out", icon: "minus.magnifyingglass", isEnabled: rowTextSize > 12) { rowTextSize = max(12, rowTextSize - 2) }
            }
            HStack {
                let canDelete = selectingMultiple ? !selectedTaskIDs.isEmpty : selectedTaskItem != nil
                gridButton("Delete", icon: "trash", isDestructive: true, isEnabled: canDelete) {
                    if selectingMultiple {
                        if store.trash(selectedTaskIDs.sorted()) {
                            selectedTaskIDs.removeAll()
                        }
                    } else if let task = selectedTaskItem {
                        store.trash(task)
                        selectedID = nil
                    }
                }
                gridButton("Context Filter", icon: "line.3.horizontal.decrease.circle") { showingContextFilter = true }
                gridButton("Flag Filter", icon: "flag") { showingFlagFilter = true }
                gridButton("Collapse All", icon: "arrow.down.right.and.arrow.up.left") {
                    collapsed = Set(store.snapshot.tasks.filter { !$0.children.isEmpty }.map(\.id))
                }
            }
            HStack {
                gridButton("Expand All", icon: "arrow.up.left.and.arrow.down.right") {
                    collapsed.removeAll()
                }
                gridButton("Multiselect", icon: "checkmark.circle") {
                    saveEditedTitle()
                    selectingMultiple = true
                    selectedTaskIDs.removeAll()
                    selectedID = nil
                    taskActionsID = nil
                    reorderMode = false
                    inlineAdding = false
                    searchFocused = false
                }
                Spacer().frame(maxWidth: .infinity)
                Spacer().frame(maxWidth: .infinity)
            }
        }
        .padding(.vertical, 14)
        .padding(.horizontal, 12)
        .background(Color(uiColor: .systemBackground))
    }

    private func gridButton(_ title: String, icon: String, isDestructive: Bool = false, isEnabled: Bool = true, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            VStack(spacing: 5) {
                Image(systemName: icon)
                    .font(.title3)
                Text(title)
                    .font(.caption2)
                    .lineLimit(1)
            }
            .frame(maxWidth: .infinity)
            .foregroundStyle(isDestructive ? (isEnabled ? .red : .red.opacity(0.35)) : (isEnabled ? green : Color.secondary.opacity(0.35)))
        }
        .buttonStyle(.plain)
        .disabled(!isEnabled)
        .accessibilityIdentifier("grid-\(title)")
        .accessibilityValue(title.starts(with: "Zoom") ? "\(Int(rowTextSize))" : "")
    }

    private func saveInlineTask() {
        let title = inlineTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !title.isEmpty else {
            inlineAdding = false
            inlineFocused = false
            inlineAfterID = nil
            return
        }
        if store.createTask(title: title, parent: inlineParent, afterID: inlineAfterID) != nil {
            inlineTitle = ""
            inlineAdding = false
            inlineFocused = false
            inlineAfterID = nil
        }
    }

    private func submitInlineTask() {
        let title = inlineTitle.trimmingCharacters(in: .whitespacesAndNewlines)
        if title.isEmpty {
            inlineAdding = false
            inlineFocused = false
            inlineAfterID = nil
            inlineTitle = ""
            return
        }
        if let newID = store.createTask(title: title, parent: inlineParent, afterID: inlineAfterID) {
            inlineTitle = ""
            inlineAfterID = newID
            inlineAdding = true
            Task { @MainActor in
                try? await Task.sleep(nanoseconds: 50_000_000)
                inlineFocused = true
            }
        }
    }

    private func moveRow(_ source: IndexSet, _ destination: Int) {
        let visibleRows = rows
        guard reorderMode, !inlineAdding, let from = source.first, source.count == 1,
              from < visibleRows.count, destination <= visibleRows.count,
              destination != from, destination != from + 1 else { return }
        if destination > from {
            _ = store.reorder(visibleRows[from].id, relativeTo: visibleRows[destination - 1].id, before: false)
        } else {
            _ = store.reorder(visibleRows[from].id, relativeTo: visibleRows[destination].id, before: true)
        }
    }

    private func beginInlineTask() {
        let task = selectedTaskItem
        inlineParent = task?.parent ?? (selectedSection == "inbox" ? store.snapshot.inbox ?? UInt64.max : nil)
        inlineAfterID = task?.id
        inlineTitle = ""
        inlineAdding = true
        inlineFocused = true
    }

    private func handlePendingQuickAction() {
        guard store.isReady, let action = quickActions.takePendingAction() else { return }
        menuOpen = false
        switch action {
        case .addToInbox:
            selectedSection = "inbox"
            selectedID = nil
            searchText = ""
            captureRoute = CaptureRoute(reminderMode: false)
        case .addReminder:
            selectedSection = "inbox"
            selectedID = nil
            searchText = ""
            captureRoute = CaptureRoute(reminderMode: true)
        case .openInbox:
            captureRoute = nil
            selectedSection = "inbox"
            selectedID = nil
            searchText = ""
        }
    }

    private func handlePendingNotificationTask() {
        guard store.isReady else { return }
        do { try store.reloadFromDiskIfChanged() }
        catch {
            store.errorMessage = error.localizedDescription
            return
        }
        guard let id = TaskNotificationManager.shared.takePendingOpenTaskID() else { return }
        selectedID = id
        selectedTask = store.snapshot.byID[id]
    }

    private func handleDeepLink(_ url: URL) {
        menuOpen = false
        switch url.host {
        case "inbox":
            selectedSection = "inbox"
            selectedID = nil
            searchText = ""
            captureRoute = nil
        case "today":
            selectedSection = "today"
            selectedID = nil
            searchText = ""
            captureRoute = nil
        case "quick-capture":
            selectedSection = "inbox"
            selectedID = nil
            searchText = ""
            let hasReminder = url.query?.contains("reminder=true") ?? false
            captureRoute = CaptureRoute(reminderMode: hasReminder)
        case "task":
            if let components = URLComponents(url: url, resolvingAgainstBaseURL: false),
               let idStr = components.queryItems?.first(where: { $0.name == "id" })?.value,
               let id = UInt64(idStr),
               let task = store.snapshot.byID[id] {
                selectedID = id
                selectedTask = task
            }
        default:
            break
        }
    }

    private var sidebar: some View {
        WorkspaceSidebar(
            selectedSection: $selectedSection,
            selectedID: $selectedID,
            menuOpen: $menuOpen,
            searchText: $searchText,
            sidebarSearch: $sidebarSearch,
            showingSavedViews: $showingSavedViews,
            showingSettings: $showingSettings,
            showingStatistics: $showingStatistics,
            dashboardRoute: $dashboardRoute,
            importing: $importing,
            captureRoute: $captureRoute,
            shareDocument: $shareDocument,
            backupPreview: $backupPreview,
            viewsConfig: viewsConfig,
            todayTaskIDs: todayTaskIDs,
            green: green
        )
    }

}

// A directional UIKit pan cancels sidebar button taps once a horizontal drag starts,
// while allowing the sidebar's ScrollView to keep its vertical scrolling gesture.
private struct SidebarPanGesture: UIViewRepresentable {
    let isEnabled: Bool
    let isOpen: Bool
    let onChanged: (CGFloat) -> Void
    let onEnded: (CGFloat, CGFloat) -> Void
    let onCancelled: () -> Void

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> TrackingView {
        let view = TrackingView()
        view.isUserInteractionEnabled = false
        let coordinator = context.coordinator
        coordinator.trackingView = view
        view.onWindowChanged = { [weak coordinator] window in coordinator?.attach(to: window) }
        return view
    }

    func updateUIView(_ uiView: TrackingView, context: Context) {
        context.coordinator.configuration = self
        context.coordinator.pan.isEnabled = isEnabled
    }

    static func dismantleUIView(_ uiView: TrackingView, coordinator: Coordinator) {
        uiView.onWindowChanged = nil
        coordinator.attach(to: nil)
    }

    final class TrackingView: UIView {
        var onWindowChanged: ((UIWindow?) -> Void)?
        override func didMoveToWindow() {
            super.didMoveToWindow()
            onWindowChanged?(window)
        }
    }

    final class Coordinator: NSObject, UIGestureRecognizerDelegate {
        var configuration: SidebarPanGesture
        weak var trackingView: UIView?
        private weak var installedWindow: UIWindow?
        lazy var pan: UIPanGestureRecognizer = {
            let pan = UIPanGestureRecognizer(target: self, action: #selector(handlePan(_:)))
            pan.maximumNumberOfTouches = 1
            pan.delegate = self
            pan.isEnabled = configuration.isEnabled
            return pan
        }()

        init(_ configuration: SidebarPanGesture) { self.configuration = configuration }

        func attach(to window: UIWindow?) {
            guard installedWindow !== window else { return }
            installedWindow?.removeGestureRecognizer(pan)
            installedWindow = window
            window?.addGestureRecognizer(pan)
        }

        func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer, shouldReceive touch: UITouch) -> Bool {
            guard let trackingView, configuration.isEnabled,
                  installedWindow?.rootViewController?.presentedViewController == nil else { return false }
            return trackingView.bounds.contains(touch.location(in: trackingView))
        }

        func gestureRecognizerShouldBegin(_ gestureRecognizer: UIGestureRecognizer) -> Bool {
            let translation = pan.translation(in: installedWindow)
            return abs(translation.x) > abs(translation.y) * 1.5 &&
                (configuration.isOpen || translation.x > 0)
        }

        func gestureRecognizer(_ gestureRecognizer: UIGestureRecognizer,
                               shouldRecognizeSimultaneouslyWith otherGestureRecognizer: UIGestureRecognizer) -> Bool {
            otherGestureRecognizer is UIPanGestureRecognizer
        }

        @objc private func handlePan(_ pan: UIPanGestureRecognizer) {
            let translation = pan.translation(in: installedWindow).x
            switch pan.state {
            case .began, .changed: configuration.onChanged(translation)
            case .ended: configuration.onEnded(translation, pan.velocity(in: installedWindow).x)
            case .cancelled, .failed: configuration.onCancelled()
            default: break
            }
        }
    }
}

struct TaskFolderIcon: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        Image(systemName: "folder.fill")
            .foregroundStyle(Color(uiColor: colorScheme == .dark ? .systemGray2 : .systemGray5))
            .overlay {
                Image(systemName: "folder")
                    .foregroundStyle(Color(uiColor: colorScheme == .dark ? .systemGray : .systemGray3))
            }
            .accessibilityHidden(true)
    }
}
