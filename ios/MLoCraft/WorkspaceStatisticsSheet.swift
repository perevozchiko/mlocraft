import SwiftUI
import UIKit

// MARK: - Workspace Statistics & Maintenance (IMG_0239)

struct WorkspaceStatisticsSheet: View {
    @ObservedObject var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss

    @State private var showingArchiveSheet = false
    @State private var confirmingEmptyTrash = false
    @State private var cleanupMessage: String?
    @State private var showingCleanupAlert = false

    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    var body: some View {
        NavigationStack {
            List {
                Section {
                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 12) {
                        NavigationLink {
                            StatisticsTasksListView(
                                store: store,
                                title: "Total Tasks",
                                tasks: store.snapshot.tasks.filter { !$0.deleted }
                            )
                        } label: {
                            statCard(title: "Total Tasks", value: "\(store.snapshot.totalTasksCount)", icon: "list.bullet", color: .blue)
                        }
                        .buttonStyle(.plain)

                        NavigationLink {
                            StatisticsTasksListView(
                                store: store,
                                title: "Active Tasks",
                                tasks: store.snapshot.tasks.filter { !$0.deleted && $0.status == .active }
                            )
                        } label: {
                            statCard(title: "Active", value: "\(store.snapshot.totalTasksCount - store.snapshot.completedCount)", icon: "circle", color: green)
                        }
                        .buttonStyle(.plain)

                        NavigationLink {
                            StatisticsTasksListView(
                                store: store,
                                title: "Completed Tasks",
                                tasks: store.snapshot.tasks.filter { !$0.deleted && $0.status == .completed }
                            )
                        } label: {
                            statCard(title: "Completed", value: "\(store.snapshot.completedCount)", icon: "checkmark.circle.fill", color: .purple)
                        }
                        .buttonStyle(.plain)

                        NavigationLink {
                            StatisticsTasksListView(
                                store: store,
                                title: "Overdue Tasks",
                                tasks: store.snapshot.overdueTasks
                            )
                        } label: {
                            statCard(title: "Overdue", value: "\(store.snapshot.overdueCount)", icon: "exclamationmark.triangle.fill", color: store.snapshot.overdueCount > 0 ? .red : .secondary)
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(.vertical, 4)
                } header: {
                    Text("Workspace Overview")
                } footer: {
                    Text("Tap any card or category to view the filtered list of matching tasks.")
                }

                Section("Outline Structure") {
                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Projects",
                            tasks: store.snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.kind == .project }
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.projectsCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Projects", systemImage: "folder")
                        }
                    }

                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Folders",
                            tasks: store.snapshot.tasks.filter { !$0.deleted && $0.kind == .folder }
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.foldersCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Folders", systemImage: "folder.badge.gearshape")
                        }
                    }

                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Inbox Tasks",
                            tasks: store.snapshot.visible(store.snapshot.inboxTasks)
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.inboxCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Inbox Tasks", systemImage: "tray")
                        }
                    }

                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Starred Tasks",
                            tasks: store.snapshot.tasks.filter { !$0.deleted && $0.status == .active && $0.starred }
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.starredCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Starred", systemImage: "star.fill")
                                .foregroundStyle(.yellow)
                        }
                    }

                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Active Actions",
                            tasks: store.snapshot.activeActions.compactMap { store.snapshot.byID[$0] }
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.todayCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Active Actions", systemImage: "chevron.down.2")
                        }
                    }

                    LabeledContent {
                        Text("\(store.snapshot.contexts.count)")
                            .font(.body.monospacedDigit())
                    } label: {
                        Label("Contexts", systemImage: "at")
                    }

                    LabeledContent {
                        Text("\(store.snapshot.flags.count)")
                            .font(.body.monospacedDigit())
                    } label: {
                        Label("Flags", systemImage: "flag.fill")
                    }

                    LabeledContent {
                        Text("\(store.snapshot.views.count)")
                            .font(.body.monospacedDigit())
                    } label: {
                        Label("Saved Views", systemImage: "line.3.horizontal.decrease.circle")
                    }
                }

                Section("Time & Tag Metrics") {
                    NavigationLink {
                        StatisticsTasksListView(
                            store: store,
                            title: "Tagged Tasks",
                            tasks: store.snapshot.tasks.filter { !$0.deleted && !$0.textTags.isEmpty }
                        )
                    } label: {
                        LabeledContent {
                            Text("\(store.snapshot.taggedTasksCount)")
                                .font(.body.monospacedDigit())
                        } label: {
                            Label("Tasks with Text Tags", systemImage: "tag")
                        }
                    }

                    LabeledContent {
                        Text(store.snapshot.timeRequiredFormatted)
                            .font(.body.monospacedDigit())
                    } label: {
                        Label("Total Time Required", systemImage: "clock")
                    }
                }

                Section {
                    Button {
                        showingArchiveSheet = true
                    } label: {
                        HStack {
                            Label("Archive Completed Tasks...", systemImage: "archivebox")
                            Spacer()
                            Text("\(store.snapshot.completedCount)")
                                .font(.subheadline)
                                .foregroundStyle(.secondary)
                        }
                    }
                    .disabled(store.snapshot.completedCount == 0)

                    Button(role: .destructive) {
                        confirmingEmptyTrash = true
                    } label: {
                        HStack {
                            Label("Empty Trash", systemImage: "trash")
                            Spacer()
                            Text("\(store.snapshot.trashedCount)")
                                .font(.subheadline)
                                .foregroundStyle(.secondary)
                        }
                    }
                    .disabled(store.snapshot.trashedCount == 0)
                } header: {
                    Text("Maintenance & Cleanup")
                } footer: {
                    Text("Archiving permanently removes completed tasks according to your retention criteria. Emptying trash permanently purges deleted tasks.")
                }
            }
            .navigationTitle("Workspace Statistics")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Done") { dismiss() }
                }
            }
            .sheet(isPresented: $showingArchiveSheet) {
                ArchiveCriteriaSheet(store: store) { count in
                    cleanupMessage = "Archived \(count) workspace records."
                    showingCleanupAlert = true
                }
            }
            .confirmationDialog("Empty trash?", isPresented: $confirmingEmptyTrash, titleVisibility: .visible) {
                Button("Empty Trash (\(store.snapshot.trashedCount))", role: .destructive) {
                    let count = store.emptyTrash()
                    cleanupMessage = "Permanently deleted \(count) trashed tasks."
                    showingCleanupAlert = true
                }
            } message: {
                Text("This permanently deletes \(store.snapshot.trashedCount) items from the trash.")
            }
            .alert("Cleanup Result", isPresented: $showingCleanupAlert) {
                Button("OK") {}
            } message: {
                Text(cleanupMessage ?? "")
            }
        }
    }

    private func statCard(title: String, value: String, icon: String, color: Color) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Image(systemName: icon)
                    .foregroundStyle(color)
                    .font(.headline)
                Spacer()
                Image(systemName: "chevron.right")
                    .font(.caption2.weight(.semibold))
                    .foregroundStyle(.tertiary)
            }
            Text(value)
                .font(.title2.bold().monospacedDigit())
                .foregroundStyle(.primary)
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .padding(12)
        .background(Color(.secondarySystemGroupedBackground), in: RoundedRectangle(cornerRadius: 10))
    }
}

// MARK: - Filtered Tasks Drilldown View (IMG_0239)

struct StatisticsTasksListView: View {
    @ObservedObject var store: WorkspaceStore
    let title: String
    let tasks: [TaskItem]
    @State private var editingTask: TaskItem?
    @State private var searchText = ""

    private var filtered: [TaskItem] {
        let current = tasks.compactMap { store.snapshot.byID[$0.id] }.filter { !$0.deleted }
        if searchText.isEmpty { return current }
        return current.filter {
            $0.title.localizedCaseInsensitiveContains(searchText) ||
            $0.notes.localizedCaseInsensitiveContains(searchText)
        }
    }

    private func taskContextNames(for task: TaskItem) -> String {
        guard !task.contexts.isEmpty else { return "" }
        return task.contexts.compactMap { cid in
            store.snapshot.contexts.first(where: { $0.id == cid })?.name
        }.map { "@\($0)" }.joined(separator: " ")
    }

    private func rowView(for task: TaskItem) -> some View {
        let iconColor: Color = task.status == .completed ? .secondary : (task.kind == .project ? .blue : .primary)
        return HStack(spacing: 10) {
            Group {
                if task.kind == .folder {
                    TaskFolderIcon()
                } else {
                    Image(systemName: task.status == .completed ? "checkmark.square" : (task.kind == .project ? "folder" : "square"))
                        .foregroundStyle(iconColor)
                }
            }
            .font(.title3)

            VStack(alignment: .leading, spacing: 3) {
                Text(task.title)
                    .font(.body)
                    .foregroundStyle(task.status == .completed ? .secondary : .primary)
                    .strikethrough(task.status == .completed)

                HStack(spacing: 8) {
                    if let due = task.due {
                        Text("Due: \(due)")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    let cnames = taskContextNames(for: task)
                    if !cnames.isEmpty {
                        Text(cnames)
                            .font(.caption2)
                            .foregroundStyle(.blue)
                    }
                }
            }

            Spacer()

            if task.starred {
                Image(systemName: "star.fill")
                    .font(.caption)
                    .foregroundStyle(.yellow)
            }
            Image(systemName: "chevron.right")
                .font(.caption2)
                .foregroundStyle(.tertiary)
        }
    }

    var body: some View {
        List {
            if filtered.isEmpty {
                ContentUnavailableView(searchText.isEmpty ? "No Tasks" : "No Matching Tasks",
                                       systemImage: "checklist")
            } else {
                ForEach(filtered) { task in
                    Button {
                        editingTask = task
                    } label: {
                        rowView(for: task)
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .searchable(text: $searchText, prompt: "Search \(title)")
        .navigationTitle(title)
        .navigationBarTitleDisplayMode(.inline)
        .sheet(item: $editingTask) { TaskEditor(task: $0) }
    }
}

// MARK: - Archive & Cleanup Criteria Sheet (IMG_0238)

struct ArchiveCriteriaSheet: View {
    @ObservedObject var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    var onComplete: (UInt64) -> Void

    @State private var cutoffDays: Int = 0 // 0 = all
    @State private var requireAllSubtasksCompleted: Bool = true
    @State private var confirmingAction = false

    private let cutoffOptions: [(days: Int, label: String)] = [
        (0, "All completed tasks"),
        (7, "Older than 1 week"),
        (14, "Older than 2 weeks"),
        (30, "Older than 1 month"),
        (90, "Older than 3 months"),
        (180, "Older than 6 months"),
        (365, "Older than 1 year")
    ]

    private var eligibleCount: UInt64? {
        try? store.archivePreview(olderThanDays: cutoffDays > 0 ? cutoffDays : nil,
                                 requireAllSubtasksCompleted: requireAllSubtasksCompleted)
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Picker("Completion age", selection: $cutoffDays) {
                        ForEach(cutoffOptions, id: \.days) { opt in
                            Text(opt.label).tag(opt.days)
                        }
                    }

                    Toggle("Only if all subtasks completed", isOn: $requireAllSubtasksCompleted)
                } header: {
                    Text("Retention Policy")
                } footer: {
                    Text("Completed branches matching these criteria and their descendants will be removed. The count includes every record in each branch, including active or trashed descendants when the subtask restriction is off.")
                }

                Section {
                    HStack {
                        Text("Matching Workspace Records")
                        Spacer()
                        Text(eligibleCount.map(String.init) ?? "Unavailable")
                            .font(.headline.monospacedDigit())
                            .foregroundStyle(.secondary)
                    }

                    Button("Archive \(eligibleCount ?? 0) Records", role: .destructive) {
                        confirmingAction = true
                    }
                    .disabled((eligibleCount ?? 0) == 0)
                }
            }
            .navigationTitle("Archive Completed")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
            }
            .confirmationDialog("Permanently archive \(eligibleCount ?? 0) records?", isPresented: $confirmingAction, titleVisibility: .visible) {
                Button("Archive Now (\(eligibleCount ?? 0))", role: .destructive) {
                    guard let count = store.archiveCompleted(
                        olderThanDays: cutoffDays > 0 ? cutoffDays : nil,
                        requireAllSubtasksCompleted: requireAllSubtasksCompleted
                    ) else { return }
                    dismiss()
                    onComplete(count)
                }
            } message: {
                Text("The selected branches and their descendants will be permanently removed from the workspace. Undo is available in this session.")
            }
        }
    }
}
