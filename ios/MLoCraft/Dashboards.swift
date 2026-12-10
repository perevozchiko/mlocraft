import SwiftUI

/// The dashboard to open. The ID 0 makes a new one.
struct DashboardRoute: Identifiable {
    let id: UInt64
}

/// The panes of a dashboard, one under another.
struct DashboardSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State private var id: UInt64
    @State private var editing: Dashboard?
    @State private var editedTask: TaskItem?

    init(route: DashboardRoute) {
        _id = State(initialValue: route.id)
        _editing = State(initialValue: route.id == 0 ? Dashboard() : nil)
    }

    private var dashboard: Dashboard? { store.snapshot.dashboards?.first { $0.id == id } }

    var body: some View {
        NavigationStack {
            List {
                if let dashboard {
                    ForEach(Array(dashboard.panes.enumerated()), id: \.offset) { index, pane in
                        paneSection(pane, at: index, of: dashboard)
                    }
                }
            }
            .listStyle(.insetGrouped)
            .overlay {
                if dashboard?.panes.isEmpty ?? true {
                    ContentUnavailableView("No panes", systemImage: "square.grid.2x2")
                }
            }
            .navigationTitle(dashboard?.name ?? "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Close") { dismiss() }
                        .accessibilityIdentifier("closeDashboard")
                }
                ToolbarItem(placement: .primaryAction) {
                    Button("Edit") { editing = dashboard }
                        .disabled(dashboard == nil)
                        .accessibilityIdentifier("editDashboard")
                }
            }
            .sheet(item: $editing) { edited in
                DashboardEditor(dashboard: edited) { savedID in
                    // Canceling a new dashboard or deleting one leaves nothing to show.
                    if let savedID { id = savedID } else if edited.id == 0 || dashboard == nil { dismiss() }
                }
                .environmentObject(store)
            }
            .sheet(item: $editedTask) { TaskEditor(task: $0).environmentObject(store) }
        }
    }

    private func paneSection(_ pane: DashboardPane, at index: Int, of dashboard: Dashboard) -> some View {
        let byID = store.snapshot.byID
        let tasks = (pane.taskIDs ?? []).compactMap { byID[$0] }
        return Section {
            if tasks.isEmpty {
                Text("No tasks").foregroundStyle(.secondary)
            }
            ForEach(tasks) { task in
                HStack {
                    Button { store.complete(task) } label: {
                        Image(systemName: task.status == .completed ? "checkmark.square.fill" : "square")
                    }
                    .buttonStyle(.plain)
                    .disabled(task.status == .completed || task.kind == .folder)
                    .accessibilityLabel("Complete \(task.title)")
                    Button { editedTask = task } label: {
                        HStack {
                            Text(task.title)
                                .bold(task.style.bold)
                                .italic(task.style.italic)
                                .strikethrough(task.status == .completed || task.style.strikethrough)
                                .foregroundStyle(task.style.color ?? .primary)
                            Spacer()
                            if let due = task.dueLabel {
                                Text(due).font(.caption).foregroundStyle(.secondary)
                            }
                        }
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
                .contextMenu {
                    ForEach(Array(dashboard.panes.enumerated()), id: \.offset) { target, other in
                        if target != index && other.acceptsTasks {
                            Button("Move to \(other.title)") { store.moveTask(task.id, toPane: target, of: dashboard.id) }
                        }
                    }
                }
            }
        } header: {
            HStack {
                Text(pane.title.isEmpty ? pane.target.title(in: store.snapshot) : pane.title)
                Spacer()
                Text("\(tasks.count)")
            }
        }
    }
}

extension DashboardTarget {
    func title(in snapshot: WorkspaceSnapshot) -> String {
        switch self {
        case .saved(let id):
            return snapshot.views.first { $0.id == id }?.name ?? String(localized: "Deleted view")
        case .section(let name):
            switch name {
            case "outline": return String(localized: "Outline")
            case "inbox": return String(localized: "Inbox")
            case "actions": return String(localized: "Active Actions")
            case "projects": return String(localized: "Projects")
            case "goals": return String(localized: "Goals")
            case "starred": return String(localized: "Starred")
            case "review": return String(localized: "Review")
            case "due_soon": return String(localized: "Due Soon")
            case "completed_recently": return String(localized: "Completed Recently")
            case "modified_recently": return String(localized: "Modified Recently")
            case "trash": return String(localized: "Trash")
            default: return name
            }
        }
    }
}

private struct DashboardEditor: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State private var dashboard: Dashboard
    @State private var saveError: String?
    /// Gets the ID of the saved dashboard, or nil if it was canceled or deleted.
    private let onClose: (UInt64?) -> Void

    init(dashboard: Dashboard, onClose: @escaping (UInt64?) -> Void) {
        _dashboard = State(initialValue: dashboard)
        self.onClose = onClose
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Name", text: $dashboard.name)
                        .accessibilityIdentifier("dashboardName")
                }
                ForEach($dashboard.panes) { $pane in
                    paneSection($pane)
                }
                Section {
                    Button("Add pane") {
                        let id = (dashboard.panes.map(\.id).max() ?? 0) + 1
                        dashboard.panes.append(DashboardPane(id: id, title: "", target: .section("actions")))
                    }
                    .accessibilityIdentifier("addDashboardPane")
                }
                if dashboard.id != 0 {
                    Section {
                        Button("Delete dashboard", role: .destructive) {
                            if store.deleteDashboard(id: dashboard.id) { close(nil) }
                        }
                        .accessibilityIdentifier("deleteDashboard")
                    }
                }
            }
            .navigationTitle(dashboard.id == 0 ? "New dashboard" : "Edit dashboard")
            .navigationBarTitleDisplayMode(.inline)
            .interactiveDismissDisabled()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { close(nil) }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if let id = store.saveDashboard(dashboard) {
                            close(id)
                        } else {
                            saveError = store.errorMessage
                            store.errorMessage = nil
                        }
                    }
                    .disabled(dashboard.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    .accessibilityIdentifier("saveDashboard")
                }
            }
            .alert("Could not save the dashboard", isPresented: Binding(
                get: { saveError != nil }, set: { if !$0 { saveError = nil } }
            )) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(saveError ?? "")
            }
        }
    }

    private func close(_ id: UInt64?) {
        dismiss()
        onClose(id)
    }

    private func paneSection(_ pane: Binding<DashboardPane>) -> some View {
        Section {
            Picker("Shows", selection: pane.target) {
                ForEach(DashboardTarget.sections, id: \.self) { name in
                    Text(DashboardTarget.section(name).title(in: store.snapshot)).tag(DashboardTarget.section(name))
                }
                ForEach(store.snapshot.views) { view in
                    Text(view.name).tag(DashboardTarget.saved(view.id))
                }
                if case .saved(let id) = pane.wrappedValue.target, !store.snapshot.views.contains(where: { $0.id == id }) {
                    Text("Deleted view").tag(pane.wrappedValue.target)
                }
            }
            TextField("Title (optional)", text: pane.title)
            Picker("Flag for moved tasks", selection: pane.assignFlagOnDrop) {
                Text("None").tag(UInt64?.none)
                ForEach(store.snapshot.flags) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
            Picker("Context for moved tasks", selection: pane.assignContextOnDrop) {
                Text("None").tag(UInt64?.none)
                ForEach(store.snapshot.contexts) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
            Button("Delete pane", role: .destructive) {
                let id = pane.wrappedValue.id
                dashboard.panes.removeAll { $0.id == id }
            }
        }
    }
}
