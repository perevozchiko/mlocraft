import SwiftUI

/// What the editor opens with: an existing view, or nil for a new one.
struct SavedViewEditorRoute: Identifiable {
    let id = UUID()
    let view: SavedView?
    let group: String
}

struct SavedViewEditor: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss

    private let view: SavedView?
    @State private var name: String
    @State private var group: String
    @State private var filter: ViewFilter
    @State private var saveError: String?

    init(route: SavedViewEditorRoute) {
        view = route.view
        _name = State(initialValue: route.view?.name ?? "")
        _group = State(initialValue: route.view?.group ?? route.group)
        var filter = route.view?.filter ?? ViewFilter()
        // The single flag is an older form of the flag list.
        if let flag = filter.flag, filter.flags.isEmpty {
            filter.flags = [flag]
            filter.flag = nil
        }
        _filter = State(initialValue: filter)
    }

    private var trimmedName: String { name.trimmingCharacters(in: .whitespacesAndNewlines) }

    var body: some View {
        NavigationStack {
            Form {
                Section("View Details") {
                    TextField("Name", text: $name)
                        .accessibilityIdentifier("savedViewNameInput")
                    TextField("Group (optional)", text: $group)
                }
                actionSection
                taskSection
                displaySection
                dateSection
                contextSection
                if !store.snapshot.flags.isEmpty { flagSection }
                if let view {
                    Section {
                        Button("Delete View", role: .destructive) {
                            if store.deleteView(id: view.id) { dismiss() }
                        }
                        .accessibilityIdentifier("deleteSavedViewButton")
                    }
                }
            }
            .navigationTitle(view == nil ? "New Saved View" : "Edit Saved View")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                        .disabled(trimmedName.isEmpty)
                        .accessibilityIdentifier("saveSavedViewButton")
                }
            }
            .alert("Could not save the view", isPresented: Binding(
                get: { saveError != nil }, set: { if !$0 { saveError = nil } }
            )) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(saveError ?? "")
            }
        }
    }

    private var actionSection: some View {
        Section("Filter Options") {
            Toggle("Only Next Actions", isOn: Binding(
                get: { filter.onlyNextActions },
                set: {
                    filter.onlyNextActions = $0
                    // An action mode takes precedence over this switch.
                    if $0 { filter.actionMode = nil }
                }
            ))
            .accessibilityIdentifier("onlyNextActionsToggle")
            Picker("Show actions", selection: Binding(
                get: { filter.actionMode },
                set: {
                    filter.actionMode = $0
                    if $0 != nil { filter.onlyNextActions = false }
                }
            )) {
                Text("All").tag(String?.none)
                Text("Active").tag(String?.some("active"))
                Text("Available").tag(String?.some("available"))
                Text("Next Actions").tag(String?.some("next"))
                Text("Completed").tag(String?.some("completed"))
            }
            .accessibilityIdentifier("viewActionModePicker")
            Picker("Status", selection: Binding(
                get: { statusChoice },
                set: { filter.statuses = $0 == "any" ? nil : $0.split(separator: ",").map(String.init) }
            )) {
                Text("Any").tag("any")
                Text("Active").tag("active")
                Text("Completed").tag("completed")
                Text("Suspended").tag("canceled")
                if !["any", "active", "completed", "canceled"].contains(statusChoice) {
                    Text("Several statuses").tag(statusChoice)
                }
            }
        }
    }

    private var statusChoice: String { filter.statuses?.joined(separator: ",") ?? "any" }

    private var taskSection: some View {
        Section("Tasks") {
            TextField("Contains text", text: Binding(
                get: { filter.text ?? "" },
                set: { filter.text = $0.isEmpty ? nil : $0 }
            ))
            .autocorrectionDisabled()
            .accessibilityIdentifier("viewTextInput")
            if filter.text != nil {
                Picker("Search in", selection: $filter.textScope) {
                    Text("Title and notes").tag("title_and_notes")
                    Text("Title").tag("title")
                    Text("Notes").tag("notes")
                    Text("Contexts").tag("contexts")
                }
            }
            Picker("Starred", selection: $filter.starred) {
                Text("Any").tag(Bool?.none)
                Text("Yes").tag(Bool?.some(true))
                Text("No").tag(Bool?.some(false))
            }
            Picker("Goal", selection: $filter.goal) {
                Text("Any").tag(String?.none)
                Text("No goal").tag(String?.some("none"))
                Text("This week").tag(String?.some("week"))
                Text("This month").tag(String?.some("month"))
                Text("This year").tag(String?.some("year"))
            }
            Toggle("Include projects", isOn: $filter.includeProjects)
            Toggle("Include folders", isOn: $filter.includeFolders)
        }
    }

    private var displaySection: some View {
        Section {
            Picker("Sort by", selection: $filter.sortBy) {
                Text("Default order").tag("default")
                sortChoices { $0 }
            }
            Picker("Then by", selection: $filter.secondarySortBy) {
                Text("None").tag(String?.none)
                sortChoices { String?.some($0) }
            }
            Picker("Group by", selection: $filter.groupBy) {
                Text("None").tag("none")
                Text("Context").tag("context")
                Text("Project").tag("project")
                Text("Folder").tag("folder")
                Text("Flag").tag("flag")
                Text("Goal").tag("goal")
                Text("Project status").tag("project_status")
            }
            .accessibilityIdentifier("viewGroupByPicker")
            Toggle("Show hierarchy", isOn: Binding(
                get: { filter.hierarchy == "tree" },
                set: { filter.hierarchy = $0 ? "tree" : "flat" }
            ))
        } header: {
            Text("Display")
        } footer: {
            Text("The hierarchy is shown in the default order, without grouping.")
        }
    }

    private func sortChoices<Value: Hashable>(_ tag: @escaping (String) -> Value) -> some View {
        ForEach(ViewFilter.sortChoices, id: \.id) { choice in
            Text(LocalizedStringKey(choice.title)).tag(tag(choice.id))
        }
    }

    private var dateSection: some View {
        Section("Dates") {
            OptionalDateRow(title: "Start from", value: $filter.startFrom)
            OptionalDateRow(title: "Start to", value: $filter.startTo)
            OptionalDateRow(title: "Due from", value: $filter.dueFrom)
            OptionalDateRow(title: "Due to", value: $filter.dueTo)
            Toggle("Hide undated tasks", isOn: $filter.hideUndated)
        }
    }

    private var contextSection: some View {
        Section("Contexts") {
            if !store.snapshot.contexts.isEmpty {
                Picker("Match", selection: $filter.contextMode) {
                    Text("All selected").tag("all")
                    Text("Any selected").tag("any")
                }
            }
            ForEach(store.snapshot.contexts) { context in
                choiceRow(context.name, isOn: filter.contexts.contains(context.id)) {
                    toggle(context.id, in: &filter.contexts)
                }
            }
            Toggle("No context", isOn: $filter.contextNone)
            Toggle("Include closed contexts", isOn: $filter.includeClosedContexts)
        }
    }

    private var flagSection: some View {
        Section("Flags") {
            ForEach(store.snapshot.flags) { flag in
                choiceRow(flag.name, isOn: filter.flags.contains(flag.id)) {
                    toggle(flag.id, in: &filter.flags)
                }
            }
            Toggle("No flag", isOn: $filter.flagNone)
        }
    }

    private func choiceRow(_ title: String, isOn: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack {
                Text(title).foregroundStyle(.primary)
                Spacer()
                if isOn { Image(systemName: "checkmark").foregroundStyle(.tint) }
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(isOn ? .isSelected : [])
    }

    private func toggle(_ id: UInt64, in ids: inout [UInt64]) {
        if let index = ids.firstIndex(of: id) { ids.remove(at: index) } else { ids.append(id) }
    }

    private func save() {
        let trimmedGroup = group.trimmingCharacters(in: .whitespacesAndNewlines)
        let saved = store.saveView(
            id: view?.id,
            name: trimmedName,
            onlyNextActions: filter.onlyNextActions,
            group: trimmedGroup.isEmpty ? nil : trimmedGroup,
            filter: filter
        )
        if saved == nil {
            saveError = store.errorMessage
            store.errorMessage = nil
        } else {
            dismiss()
        }
    }
}

/// A date that can be left out, kept as the `yyyy-MM-dd` text the core uses.
private struct OptionalDateRow: View {
    @EnvironmentObject private var store: WorkspaceStore
    let title: LocalizedStringKey
    @Binding var value: String?

    var body: some View {
        Toggle(title, isOn: Binding(
            get: { value != nil },
            set: { value = $0 ? store.dateString(.now) : nil }
        ))
        if value != nil {
            DatePicker(title, selection: Binding(
                get: { TaskItem.calendarDate(value) ?? .now },
                set: { value = store.dateString($0) }
            ), displayedComponents: .date)
        }
    }
}
