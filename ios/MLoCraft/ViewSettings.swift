import SwiftUI
import UIKit

final class ViewsConfigManager: ObservableObject {
    static let shared = ViewsConfigManager()

    private let visibilityKey = "mlo_views_visibility_v2"
    private let groupOrderKey = "mlo_views_groups_v2"
    private let itemOrderKey = "mlo_views_item_order_v2"

    @Published var visibility: [String: Bool] = [:]
    @Published var customGroups: [String] = []
    @Published var itemOrder: [String: [String]] = [:]

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        load()
    }

    func load() {
        if let savedVis = defaults.dictionary(forKey: visibilityKey) as? [String: Bool] {
            visibility = savedVis
        } else {
            visibility = [
                "all": true,
                "projects": true,
                "goals": false,
                "review": false,
                "active": true,
                "active_context": false,
                "active_project": false,
                "active_flag": false,
                "active_starred": false,
                "active_goals": false,
                "start_7_days": false,
                "start_30_days": false,
                "due_7_days": false,
                "due_30_days": false,
                "overdue": false,
            ]
        }
        customGroups = defaults.stringArray(forKey: groupOrderKey) ?? []
        itemOrder = (defaults.dictionary(forKey: itemOrderKey) as? [String: [String]]) ?? [:]
    }

    func save() {
        defaults.set(visibility, forKey: visibilityKey)
        defaults.set(customGroups, forKey: groupOrderKey)
        defaults.set(itemOrder, forKey: itemOrderKey)
    }

    func isVisible(_ id: String) -> Bool {
        if id == "all" { return true }
        if let val = visibility[id] { return val }
        return id.starts(with: "view:") ? true : false
    }

    func setVisible(_ id: String, _ val: Bool) {
        if id == "all" { return }
        visibility[id] = val
        save()
    }

    func toggleVisibility(_ id: String) {
        setVisible(id, !isVisible(id))
    }

    func groups(in snapshot: WorkspaceSnapshot) -> [String] {
        var groups = ["Outline", "To-Do"]
        for cg in customGroups where !groups.contains(where: { $0.caseInsensitiveCompare(cg) == .orderedSame }) {
            groups.append(cg)
        }
        for v in snapshot.views {
            let g = v.group ?? "Outline"
            if !groups.contains(where: { $0.caseInsensitiveCompare(g) == .orderedSame }) {
                groups.append(g)
            }
        }
        return groups
    }

    func items(in group: String, snapshot: WorkspaceSnapshot) -> [EditViewRowItem] {
        var items: [EditViewRowItem] = []
        if group.caseInsensitiveCompare("Outline") == .orderedSame {
            items.append(contentsOf: EditViewRowItem.defaultOutline)
        } else if group.caseInsensitiveCompare("To-Do") == .orderedSame {
            items.append(contentsOf: EditViewRowItem.defaultTodo)
        }

        let customViews = snapshot.views.filter {
            let g = $0.group ?? "Outline"
            return g.caseInsensitiveCompare(group) == .orderedSame
        }.sorted { ($0.order ?? 0) < ($1.order ?? 0) }
        .map { view in
            EditViewRowItem(
                id: "view:\(view.id)",
                name: view.name,
                icon: "line.3.horizontal.decrease.circle",
                group: group,
                isBuiltIn: false,
                canHide: true,
                savedView: view
            )
        }
        items.append(contentsOf: customViews)

        if let orderedIds = itemOrder[group] {
            items.sort { a, b in
                let idxA = orderedIds.firstIndex(of: a.id) ?? Int.max
                let idxB = orderedIds.firstIndex(of: b.id) ?? Int.max
                if idxA != idxB { return idxA < idxB }
                return false
            }
        }
        return items
    }

    func restoreDefaults() {
        visibility = [
            "all": true,
            "projects": true,
            "goals": false,
            "review": false,
            "active": true,
            "active_context": false,
            "active_project": false,
            "active_flag": false,
            "active_starred": false,
            "active_goals": false,
            "start_7_days": false,
            "start_30_days": false,
            "due_7_days": false,
            "due_30_days": false,
            "overdue": false,
        ]
        customGroups = []
        itemOrder = [:]
        save()
    }
}

struct EditViewRowItem: Identifiable, Equatable {
    let id: String
    var name: String
    var icon: String
    var group: String
    var isBuiltIn: Bool
    var canHide: Bool
    var savedView: SavedView?

    static let defaultOutline: [EditViewRowItem] = [
        EditViewRowItem(id: "all", name: "All Tasks", icon: "checklist", group: "Outline", isBuiltIn: true, canHide: false, savedView: nil),
        EditViewRowItem(id: "projects", name: "Projects", icon: "folder", group: "Outline", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "goals", name: "Goals", icon: "target", group: "Outline", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "review", name: "Review", icon: "cup.and.saucer", group: "Outline", isBuiltIn: true, canHide: true, savedView: nil)
    ]

    static let defaultTodo: [EditViewRowItem] = [
        EditViewRowItem(id: "active", name: "Active Actions", icon: "chevron.down.2", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "active_context", name: "Active by Context", icon: "checkmark.circle.badge.questionmark", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "active_project", name: "Active by Project", icon: "folder.badge.gearshape", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "active_flag", name: "Active by Flag", icon: "flag.2.crossed", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "active_starred", name: "Active Starred", icon: "star", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "active_goals", name: "Active Goals", icon: "scope", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "start_7_days", name: "Start Next 7 days", icon: "7.circle", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "start_30_days", name: "Start Next 30 days", icon: "30.circle", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "due_7_days", name: "Due Next 7 days", icon: "calendar", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "due_30_days", name: "Due Next 30 days", icon: "calendar", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil),
        EditViewRowItem(id: "overdue", name: "Overdue", icon: "exclamationmark.circle", group: "To-Do", isBuiltIn: true, canHide: true, savedView: nil)
    ]


    static func == (lhs: EditViewRowItem, rhs: EditViewRowItem) -> Bool {
        lhs.id == rhs.id && lhs.name == rhs.name && lhs.group == rhs.group
    }
}

struct EditViewsSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @ObservedObject private var viewsConfig = ViewsConfigManager.shared

    @State private var isMultiselect = false
    @State private var isReordering = false
    @State private var selectedIds: Set<String> = []
    @State private var showingAddGroupAlert = false
    @State private var newGroupName = ""
    @State private var addingView = false
    @State private var editingView: SavedView?
    @State private var viewName = ""
    @State private var onlyNextActions = false
    @State private var viewGroup = "Outline"

    private var allGroups: [String] { viewsConfig.groups(in: store.snapshot) }

    private func itemsForGroup(_ group: String) -> [EditViewRowItem] {
        viewsConfig.items(in: group, snapshot: store.snapshot)
    }

    private func moveItems(in group: String, fromOffsets: IndexSet, toOffset: Int) {
        var items = itemsForGroup(group)
        items.move(fromOffsets: fromOffsets, toOffset: toOffset)
        let ids = items.map(\.id)
        viewsConfig.itemOrder[group] = ids
        viewsConfig.save()
        for (index, item) in items.enumerated() {
            if let sv = item.savedView {
                store.saveView(id: sv.id, name: sv.name, onlyNextActions: sv.onlyNextActions ?? false, group: sv.group, order: Int32(index))
            }
        }
    }

    private func deleteItems(in group: String, at offsets: IndexSet) {
        let items = itemsForGroup(group)
        for idx in offsets {
            let item = items[idx]
            if let sv = item.savedView {
                store.deleteView(id: sv.id)
            } else if item.canHide {
                viewsConfig.setVisible(item.id, false)
            }
        }
    }

    private func toggleSelection(_ id: String) {
        if selectedIds.contains(id) {
            selectedIds.remove(id)
        } else {
            selectedIds.insert(id)
        }
    }

    var body: some View {
        NavigationStack {
            ZStack(alignment: .bottom) {
                Color(red: 0.12, green: 0.12, blue: 0.13).ignoresSafeArea()

                List {
                    ForEach(allGroups, id: \.self) { group in
                        Section {
                            let items = itemsForGroup(group)
                            ForEach(items) { item in
                                viewRow(item: item, group: group)
                                    .deleteDisabled(!item.canHide)
                                    .listRowInsets(EdgeInsets(top: 0, leading: 16, bottom: 0, trailing: 16))
                                    .listRowBackground(Color(red: 0.17, green: 0.17, blue: 0.18))
                            }
                            .onMove { fromOffsets, toOffset in
                                moveItems(in: group, fromOffsets: fromOffsets, toOffset: toOffset)
                            }
                            .onDelete { offsets in
                                deleteItems(in: group, at: offsets)
                            }
                        } header: {
                            groupHeader(group)
                        }
                    }
                }
                .listStyle(.plain)
                .scrollContentBackground(.hidden)
                .background(Color(red: 0.12, green: 0.12, blue: 0.13))
                .environment(\.editMode, .constant(isReordering ? .active : .inactive))
                .padding(.bottom, 64)

                bottomBar
            }
            .navigationTitle("")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .topBarLeading) {
                    Button("Restore") {
                        viewsConfig.restoreDefaults()
                    }
                    .foregroundStyle(Color.white.opacity(0.85))
                    .accessibilityIdentifier("restoreViewsButton")
                }
                ToolbarItem(placement: .principal) {
                    Text("Edit Views")
                        .font(.headline.bold())
                        .foregroundStyle(.white)
                }
                ToolbarItem(placement: .topBarTrailing) {
                    HStack(spacing: 12) {
                        Button(isReordering ? "Done" : "Reorder") {
                            withAnimation {
                                isReordering.toggle()
                                if isReordering { isMultiselect = false }
                            }
                        }
                        .foregroundStyle(Color.white.opacity(0.85))
                        .accessibilityIdentifier("reorderViewsButton")

                        Button(isMultiselect ? "Cancel" : "Multiselect") {
                            withAnimation {
                                isMultiselect.toggle()
                                if isMultiselect { isReordering = false }
                                if !isMultiselect { selectedIds.removeAll() }
                            }
                        }
                        .foregroundStyle(Color.white.opacity(0.85))
                        .accessibilityIdentifier("multiselectViewsButton")
                    }
                }
            }
            .toolbarBackground(Color(red: 0.20, green: 0.20, blue: 0.21), for: .navigationBar)
            .toolbarBackground(.visible, for: .navigationBar)
            .alert("Add Group", isPresented: $showingAddGroupAlert) {
                TextField("Group Name", text: $newGroupName)
                Button("Cancel", role: .cancel) { newGroupName = "" }
                Button("Add") {
                    let trimmed = newGroupName.trimmingCharacters(in: .whitespacesAndNewlines)
                    if !trimmed.isEmpty && !allGroups.contains(where: { $0.caseInsensitiveCompare(trimmed) == .orderedSame }) {
                        viewsConfig.customGroups.append(trimmed)
                        viewsConfig.save()
                    }
                    newGroupName = ""
                }
            }
            .sheet(isPresented: $addingView) {
                NavigationStack {
                    Form {
                        Section("View Details") {
                            TextField("Name", text: $viewName)
                                .accessibilityIdentifier("savedViewNameInput")
                            TextField("Group (optional)", text: $viewGroup)
                        }
                        Section("Filter Options") {
                            Toggle("Only Next Actions", isOn: $onlyNextActions)
                                .accessibilityIdentifier("onlyNextActionsToggle")
                        }
                        if let sv = editingView {
                            Section {
                                Button("Delete View", role: .destructive) {
                                    store.deleteView(id: sv.id)
                                    addingView = false
                                }
                                .accessibilityIdentifier("deleteSavedViewButton")
                            }
                        }
                    }
                    .navigationTitle(editingView == nil ? "New Saved View" : "Edit Saved View")
                    .toolbar {
                        ToolbarItem(placement: .cancellationAction) {
                            Button("Cancel") { addingView = false }
                        }
                        ToolbarItem(placement: .confirmationAction) {
                            Button("Save") {
                                let trimmed = viewName.trimmingCharacters(in: .whitespacesAndNewlines)
                                guard !trimmed.isEmpty else { return }
                                store.saveView(
                                    id: editingView?.id,
                                    name: trimmed,
                                    onlyNextActions: onlyNextActions,
                                    group: viewGroup.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? nil : viewGroup
                                )
                                addingView = false
                            }
                            .disabled(viewName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                            .accessibilityIdentifier("saveSavedViewButton")
                        }
                    }
                }
                .presentationDetents([.medium])
            }
        }
    }

    private func groupHeader(_ group: String) -> some View {
        HStack {
            Text(group)
                .font(.title3.weight(.medium))
                .foregroundStyle(Color.white.opacity(0.85))
            Spacer()
            if viewsConfig.customGroups.contains(group) {
                Button(role: .destructive) {
                    let views = store.snapshot.views.filter { ($0.group ?? "Outline").caseInsensitiveCompare(group) == .orderedSame }
                    for view in views {
                        guard store.saveView(id: view.id, name: view.name, onlyNextActions: view.onlyNextActions ?? false, group: "Outline", order: view.order) != nil else { return }
                    }
                    viewsConfig.customGroups.removeAll(where: { $0.caseInsensitiveCompare(group) == .orderedSame })
                    viewsConfig.itemOrder.removeValue(forKey: group)
                    viewsConfig.save()
                } label: {
                    Image(systemName: "trash")
                        .font(.caption)
                        .foregroundStyle(.red.opacity(0.8))
                }
                .buttonStyle(.plain)
                .accessibilityIdentifier("deleteGroup-\(group)")
            } else {
                Image(systemName: "chevron.right")
                    .font(.caption)
                    .foregroundStyle(Color.gray.opacity(0.6))
            }
        }
        .padding(.horizontal, 16)
        .padding(.top, 16)
        .padding(.bottom, 6)
        .background(Color(red: 0.12, green: 0.12, blue: 0.13))
    }

    private func viewRow(item: EditViewRowItem, group: String) -> some View {
        HStack(spacing: 12) {
            if isMultiselect {
                Button {
                    toggleSelection(item.id)
                } label: {
                    Image(systemName: selectedIds.contains(item.id) ? "checkmark.circle.fill" : "circle")
                        .foregroundStyle(selectedIds.contains(item.id) ? Color.blue : Color.gray)
                        .font(.title3)
                }
                .buttonStyle(.plain)
            }

            Button {
                if isMultiselect {
                    toggleSelection(item.id)
                } else if let savedView = item.savedView {
                    editingView = savedView
                    viewName = savedView.name
                    onlyNextActions = savedView.onlyNextActions ?? false
                    viewGroup = savedView.group ?? group
                    addingView = true
                } else {
                    viewsConfig.toggleVisibility(item.id)
                }
            } label: {
                HStack(spacing: 12) {
                    Image(systemName: item.icon)
                        .font(.body)
                        .foregroundStyle(Color(white: 0.6))
                        .frame(width: 24, alignment: .center)

                    Text(item.name)
                        .font(.body)
                        .foregroundStyle(Color.white.opacity(0.9))

                    Spacer()

                    Image(systemName: "chevron.right")
                        .font(.caption)
                        .foregroundStyle(Color.gray.opacity(0.5))
                }
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .accessibilityIdentifier(item.savedView != nil ? "savedViewRow-\(item.name)" : "viewRow-\(item.id)")
            .accessibilityLabel(item.name)

            if item.canHide && !isReordering {
                Button {
                    viewsConfig.toggleVisibility(item.id)
                } label: {
                    let vis = viewsConfig.isVisible(item.id)
                    Image(systemName: "eye")
                        .font(.body)
                        .foregroundStyle(vis ? Color.white : Color.white.opacity(0.2))
                        .padding(.horizontal, 4)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(viewsConfig.isVisible(item.id) ? "Hide view" : "Show view")
            }

            if !isReordering {
                Image(systemName: "line.3.horizontal")
                    .font(.subheadline)
                    .foregroundStyle(Color.gray.opacity(0.5))
            }
        }
        .padding(.vertical, 10)
        .padding(.horizontal, 16)
        .background(Color(red: 0.17, green: 0.17, blue: 0.18))
    }

    private var bottomBar: some View {
        HStack {
            Button {
                dismiss()
            } label: {
                Text("Done")
                    .font(.subheadline.bold())
                    .foregroundStyle(.white)
                    .padding(.horizontal, 20)
                    .padding(.vertical, 8)
                    .background(Color.blue, in: RoundedRectangle(cornerRadius: 6))
            }
            .accessibilityIdentifier("doneEditViewsButton")

            Spacer()

            if isMultiselect {
                HStack(spacing: 16) {
                    Button("Show") {
                        for id in selectedIds { viewsConfig.setVisible(id, true) }
                        selectedIds.removeAll()
                    }
                    .foregroundStyle(.white)
                    .disabled(selectedIds.isEmpty)

                    Button("Hide") {
                        for id in selectedIds { viewsConfig.setVisible(id, false) }
                        selectedIds.removeAll()
                    }
                    .foregroundStyle(.white)
                    .disabled(selectedIds.isEmpty)

                    Button("Delete") {
                        for id in selectedIds {
                            if id.starts(with: "view:"), let rawId = UInt64(id.dropFirst("view:".count)) {
                                store.deleteView(id: rawId)
                            }
                        }
                        selectedIds.removeAll()
                    }
                    .foregroundStyle(.red)
                    .disabled(!selectedIds.contains(where: { $0.starts(with: "view:") }))
                }
            } else {
                HStack(spacing: 20) {
                    Button("Add View") {
                        editingView = nil
                        viewName = ""
                        onlyNextActions = false
                        viewGroup = ""
                        addingView = true
                    }
                    .foregroundStyle(.white)
                    .font(.subheadline)
                    .accessibilityIdentifier("newSavedViewButton")

                    Button("Add Group") {
                        showingAddGroupAlert = true
                    }
                    .foregroundStyle(.white)
                    .font(.subheadline)
                    .accessibilityIdentifier("addGroupButton")
                }
            }
        }
        .padding(.horizontal, 16)
        .padding(.vertical, 12)
        .background(Color(red: 0.22, green: 0.23, blue: 0.24))
    }
}

