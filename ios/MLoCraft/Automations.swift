import SwiftUI

/// The rules that act on tasks when something happens to them.
struct AutomationsView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @State private var editing: AutomationRule?

    private var rules: [AutomationRule] { store.snapshot.automations ?? [] }

    var body: some View {
        List {
            ForEach(rules) { rule in
                HStack {
                    Button { editing = rule } label: {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(rule.name)
                            Text(AutomationEvent.title(rule.event)).font(.caption).foregroundStyle(.secondary)
                        }
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    Toggle(rule.name, isOn: Binding(
                        get: { rule.enabled },
                        set: { enabled in
                            store.saveAutomations(rules.map {
                                var changed = $0
                                if changed.id == rule.id { changed.enabled = enabled }
                                return changed
                            })
                        }
                    ))
                    .labelsHidden()
                }
                .accessibilityIdentifier("automation-\(rule.id)")
            }
            .onDelete { offsets in
                var changed = rules
                changed.remove(atOffsets: offsets)
                store.saveAutomations(changed)
            }
        }
        .overlay {
            if rules.isEmpty { ContentUnavailableView("No automations", systemImage: "gearshape.2") }
        }
        .navigationTitle("Automations")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button { editing = AutomationRule() } label: { Image(systemName: "plus") }
                    .accessibilityLabel("New automation")
                    .accessibilityIdentifier("newAutomation")
            }
        }
        .sheet(item: $editing) { rule in
            AutomationEditor(rule: rule).environmentObject(store)
        }
    }
}

private enum AutomationEvent {
    static let all = ["task_completed", "project_completed", "task_created", "task_reviewed"]

    static func title(_ event: String) -> LocalizedStringKey {
        switch event {
        case "task_completed": "Task completed"
        case "project_completed": "Project completed"
        case "task_created": "Task created"
        case "task_reviewed": "Task reviewed"
        default: LocalizedStringKey(event)
        }
    }
}

private struct AutomationEditor: View {
    /// An action with an identity for the list, because two may be equal.
    private struct Step: Identifiable {
        let id = UUID()
        var action: AutomationAction
    }

    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State private var rule: AutomationRule
    @State private var steps: [Step]
    @State private var saveError: String?

    init(rule: AutomationRule) {
        _rule = State(initialValue: rule)
        _steps = State(initialValue: rule.actions.map { Step(action: $0) })
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Name", text: $rule.name)
                        .accessibilityIdentifier("automationName")
                    Toggle("Enabled", isOn: $rule.enabled)
                    Picker("When", selection: $rule.event) {
                        ForEach(AutomationEvent.all, id: \.self) { Text(AutomationEvent.title($0)).tag($0) }
                    }
                }
                conditionSection
                actionSection
            }
            .navigationTitle(rule.id == 0 ? "New automation" : "Automation")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                        .disabled(rule.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        .accessibilityIdentifier("saveAutomation")
                }
            }
            .alert("Could not save the automation", isPresented: Binding(
                get: { saveError != nil }, set: { if !$0 { saveError = nil } }
            )) {
                Button("OK", role: .cancel) {}
            } message: {
                Text(saveError ?? "")
            }
        }
    }

    private var conditionSection: some View {
        Section {
            Picker("Kind", selection: $rule.condition.isProject) {
                Text("Any").tag(Bool?.none)
                Text("Only projects").tag(Bool?.some(true))
                Text("Not projects").tag(Bool?.some(false))
            }
            Picker("Flag", selection: $rule.condition.hasFlag) {
                Text("Any").tag(UInt64?.none)
                ForEach(store.snapshot.flags) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
            Picker("Context", selection: $rule.condition.hasContext) {
                Text("Any").tag(UInt64?.none)
                ForEach(store.snapshot.contexts) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
            TextField("Title contains", text: Binding(
                get: { rule.condition.titleContains ?? "" },
                set: { rule.condition.titleContains = $0.isEmpty ? nil : $0 }
            ))
            MinimumRow(title: "Minimum importance", value: $rule.condition.minImportance)
            MinimumRow(title: "Minimum urgency", value: $rule.condition.minUrgency)
        } header: {
            Text("Conditions")
        } footer: {
            Text("The task has to match all of them.")
        }
    }

    private var actionSection: some View {
        Section {
            ForEach($steps) { $step in actionRow($step.action) }
                .onDelete { steps.remove(atOffsets: $0) }
                .onMove { steps.move(fromOffsets: $0, toOffset: $1) }
            Menu("Add action") {
                Button("Star") { add(.setStarred(starred: true)) }
                Button("Remove star") { add(.setStarred(starred: false)) }
                Button("Set flag") { add(.setFlag(flag: store.snapshot.flags.first?.id)) }
                if let context = store.snapshot.contexts.first {
                    Button("Add context") { add(.addContext(context: context.id)) }
                    Button("Remove context") { add(.removeContext(context: context.id)) }
                }
                Button("Show notification") { add(.showNotification(message: "{title}")) }
                Button("Play sound") { add(.playSound(soundName: "Chime")) }
            }
            .accessibilityIdentifier("addAutomationAction")
        } header: {
            Text("Actions")
        } footer: {
            Text("In a message, {title} is the name of the task. Links and commands run only on Desktop.")
        }
    }

    private func add(_ action: AutomationAction) { steps.append(Step(action: action)) }

    @ViewBuilder private func actionRow(_ action: Binding<AutomationAction>) -> some View {
        switch action.wrappedValue {
        case .setStarred(let starred):
            Text(starred ? "Star" : "Remove star")
        case .setFlag(let flag):
            Picker("Set flag", selection: Binding(get: { flag }, set: { action.wrappedValue = .setFlag(flag: $0) })) {
                Text("None").tag(UInt64?.none)
                ForEach(store.snapshot.flags) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
        case .addContext(let context):
            contextPicker("Add context", context) { action.wrappedValue = .addContext(context: $0) }
        case .removeContext(let context):
            contextPicker("Remove context", context) { action.wrappedValue = .removeContext(context: $0) }
        case .showNotification(let message):
            textRow("Show notification", message) { action.wrappedValue = .showNotification(message: $0) }
        case .playSound(let name):
            LabeledContent("Play sound", value: name)
        case .openURL(let url):
            textRow("Open link", url) { action.wrappedValue = .openURL(url: $0) }
        case .executeCommand(let command):
            textRow("Run command", command) { action.wrappedValue = .executeCommand(command: $0) }
        }
    }

    private func contextPicker(_ title: LocalizedStringKey, _ context: UInt64, change: @escaping (UInt64) -> Void) -> some View {
        Picker(title, selection: Binding(get: { context }, set: change)) {
            ForEach(store.snapshot.contexts) { Text($0.name).tag($0.id) }
        }
    }

    private func textRow(_ title: LocalizedStringKey, _ text: String, change: @escaping (String) -> Void) -> some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(title).font(.caption).foregroundStyle(.secondary)
            TextField(title, text: Binding(get: { text }, set: change))
        }
    }

    private func save() {
        var edited = rule
        edited.actions = steps.map(\.action)
        var rules = store.snapshot.automations ?? []
        if edited.id == 0 {
            rules.append(edited)
        } else if let index = rules.firstIndex(where: { $0.id == edited.id }) {
            rules[index] = edited
        }
        if store.saveAutomations(rules) {
            dismiss()
        } else {
            saveError = store.errorMessage
            store.errorMessage = nil
        }
    }
}
