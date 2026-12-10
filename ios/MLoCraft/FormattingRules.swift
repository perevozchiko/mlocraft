import SwiftUI

/// The rules that style the titles of the tasks they match.
struct FormattingRulesView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @State private var editing: FormattingRule?

    private var rules: [FormattingRule] { store.snapshot.formattingRules ?? [] }

    var body: some View {
        List {
            Section {
                ForEach(rules) { rule in
                    HStack {
                        Button { editing = rule } label: {
                            FormattingSample(title: rule.name, style: rule.style)
                                .frame(maxWidth: .infinity, alignment: .leading)
                                .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        Toggle(rule.name, isOn: Binding(
                            get: { rule.enabled },
                            set: { enabled in
                                store.saveFormattingRules(rules.map {
                                    var changed = $0
                                    if changed.id == rule.id { changed.enabled = enabled }
                                    return changed
                                })
                            }
                        ))
                        .labelsHidden()
                    }
                    .accessibilityIdentifier("formattingRule-\(rule.id)")
                }
                .onDelete { offsets in
                    var changed = rules
                    changed.remove(atOffsets: offsets)
                    store.saveFormattingRules(changed)
                }
                .onMove { source, destination in
                    var changed = rules
                    changed.move(fromOffsets: source, toOffset: destination)
                    store.saveFormattingRules(changed)
                }
            } footer: {
                Text("A title gets the styles of every rule that matches, and the color of the first one.")
            }
        }
        .overlay {
            if rules.isEmpty { ContentUnavailableView("No formatting rules", systemImage: "paintbrush") }
        }
        .navigationTitle("Formatting rules")
        .navigationBarTitleDisplayMode(.inline)
        .toolbar {
            ToolbarItem { EditButton() }
            ToolbarItem(placement: .primaryAction) {
                Button { editing = FormattingRule() } label: { Image(systemName: "plus") }
                    .accessibilityLabel("New rule")
                    .accessibilityIdentifier("newFormattingRule")
            }
        }
        .sheet(item: $editing) { rule in
            FormattingRuleEditor(rule: rule).environmentObject(store)
        }
    }
}

private struct FormattingSample: View {
    let title: String
    let style: TaskTextStyle

    var body: some View {
        Text(title)
            .bold(style.bold)
            .italic(style.italic)
            .strikethrough(style.strikethrough)
            .foregroundStyle(style.color ?? .primary)
    }
}

private struct FormattingRuleEditor: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State var rule: FormattingRule
    @State private var saveError: String?

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("Name", text: $rule.name)
                        .accessibilityIdentifier("formattingRuleName")
                    Toggle("Enabled", isOn: $rule.enabled)
                }
                Section("Style") {
                    FormattingSample(title: rule.name.isEmpty ? String(localized: "Sample") : rule.name, style: rule.style)
                    Toggle("Bold", isOn: $rule.style.bold)
                    Toggle("Italic", isOn: $rule.style.italic)
                    Toggle("Strikethrough", isOn: $rule.style.strikethrough)
                    Toggle("Text color", isOn: Binding(
                        get: { rule.style.colorRGB != nil },
                        set: { rule.style.colorRGB = $0 ? [239, 68, 68] : nil }
                    ))
                    if let color = rule.style.color {
                        ColorPicker("Color", selection: Binding(
                            get: { color },
                            set: { rule.style.colorRGB = Self.rgb($0) }
                        ), supportsOpacity: false)
                    }
                }
                conditionSection
            }
            .navigationTitle(rule.id == 0 ? "New rule" : "Edit rule")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                        .disabled(rule.name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        .accessibilityIdentifier("saveFormattingRule")
                }
            }
            .alert("Could not save the rule", isPresented: Binding(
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
            Picker("Due date", selection: $rule.condition.due) {
                Text("Any").tag(String?.none)
                Text("Overdue").tag(String?.some("overdue"))
                Text("Due today").tag(String?.some("due_today"))
                Text("Due tomorrow").tag(String?.some("due_tomorrow"))
                Text("Next 7 days").tag(String?.some("due_next7_days"))
                Text("No due date").tag(String?.some("no_due_date"))
            }
            Picker("Status", selection: $rule.condition.status) {
                Text("Any").tag(String?.none)
                Text("Active").tag(String?.some("active"))
                Text("Completed").tag(String?.some("completed"))
                Text("Suspended").tag(String?.some("canceled"))
            }
            Picker("Kind", selection: $rule.condition.kind) {
                Text("Any").tag(String?.none)
                Text("Task").tag(String?.some("task"))
                Text("Project").tag(String?.some("project"))
                Text("Folder").tag(String?.some("folder"))
            }
            Picker("Starred", selection: $rule.condition.starred) {
                Text("Any").tag(Bool?.none)
                Text("Yes").tag(Bool?.some(true))
                Text("No").tag(Bool?.some(false))
            }
            Picker("Flag", selection: $rule.condition.flag) {
                Text("Any").tag(UInt64?.none)
                ForEach(store.snapshot.flags) { Text($0.name).tag(UInt64?.some($0.id)) }
            }
            Picker("Context", selection: $rule.condition.context) {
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

    private func save() {
        var rules = store.snapshot.formattingRules ?? []
        if rule.id == 0 {
            rules.append(rule)
        } else if let index = rules.firstIndex(where: { $0.id == rule.id }) {
            rules[index] = rule
        }
        if store.saveFormattingRules(rules) {
            dismiss()
        } else {
            saveError = store.errorMessage
            store.errorMessage = nil
        }
    }

    private static func rgb(_ color: Color) -> [UInt8] {
        var (red, green, blue): (CGFloat, CGFloat, CGFloat) = (0, 0, 0)
        UIColor(color).getRed(&red, green: &green, blue: &blue, alpha: nil)
        // Wide colors reach outside 0...1.
        return [red, green, blue].map { UInt8((min(max($0, 0), 1) * 255).rounded()) }
    }
}

/// A minimum that a condition may leave out.
struct MinimumRow: View {
    let title: LocalizedStringKey
    @Binding var value: Int32?

    var body: some View {
        Toggle(title, isOn: Binding(
            get: { value != nil },
            set: { value = $0 ? 50 : nil }
        ))
        if let current = value {
            Stepper("\(current)", value: Binding(get: { current }, set: { value = $0 }), in: 0...100, step: 5)
        }
    }
}
