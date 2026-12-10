import SwiftUI
import UIKit

struct MoveTaskSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let taskIDs: [UInt64]

    init(taskIDs: [UInt64]) {
        self.taskIDs = taskIDs
    }

    init(task: TaskItem) {
        self.taskIDs = [task.id]
    }

    private var destinations: [TaskRow] {
        let snapshot = store.snapshot
        var excluded: Set<UInt64> = Set(taskIDs)
        var pending: [UInt64] = []
        for id in taskIDs {
            if let task = snapshot.byID[id] {
                pending.append(contentsOf: task.children)
            }
        }
        while let id = pending.popLast() {
            guard excluded.insert(id).inserted else { continue }
            pending.append(contentsOf: snapshot.byID[id]?.children ?? [])
        }
        return snapshot.rows(in: snapshot.roots, expandingChildren: true)
            .filter { !excluded.contains($0.id) && $0.task.kind != .task }
    }

    var body: some View {
        NavigationStack {
            List {
                Button("Top level") { move(to: nil) }
                    .accessibilityIdentifier("move-root")
                ForEach(destinations) { row in
                    Button { move(to: row.id) } label: {
                        HStack {
                            if row.id != store.snapshot.inbox && row.task.kind == .folder {
                                TaskFolderIcon()
                            } else {
                                Image(systemName: row.id == store.snapshot.inbox ? "tray" : "folder")
                            }
                            Text(row.id == store.snapshot.inbox ? String(localized: "Inbox") : row.task.title)
                        }
                        .padding(.leading, CGFloat(min(row.depth, 8)) * 16)
                    }
                    .accessibilityIdentifier("move-\(row.id)")
                }
            }
            .navigationTitle("Move")
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } } }
        }
    }

    private func move(to parent: UInt64?) {
        if taskIDs.count == 1, let firstID = taskIDs.first, let task = store.snapshot.byID[firstID] {
            if store.move(task, to: parent) { dismiss() }
        } else {
            if store.moveTasks(taskIDs, to: parent) { dismiss() }
        }
    }
}

/// Copies a task with its subtasks, for example a project that serves as a template.
struct CloneTaskSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    /// Nil leaves the dates as they are.
    @State private var anchor: TemplateAnchor?
    @State private var date: Date

    init(task: TaskItem) {
        self.task = task
        let anchor = Self.anchors(of: task).first
        _anchor = State(initialValue: anchor)
        _date = State(initialValue: anchor?.date(of: task) ?? .now)
    }

    private static func anchors(of task: TaskItem) -> [TemplateAnchor] {
        // The order in which the desktop app suggests them.
        [.due, .start, .review].filter { $0.date(of: task) != nil }
    }

    var body: some View {
        NavigationStack {
            Form {
                let anchors = Self.anchors(of: task)
                if !anchors.isEmpty {
                    Section {
                        Picker("Move dates by", selection: $anchor) {
                            Text("Keep dates").tag(TemplateAnchor?.none)
                            ForEach(anchors) { Text($0.title).tag(TemplateAnchor?.some($0)) }
                        }
                        .accessibilityIdentifier("cloneAnchor")
                        if anchor != nil {
                            DatePicker("New date", selection: $date, displayedComponents: .date)
                                .accessibilityIdentifier("cloneDate")
                        }
                    } footer: {
                        if anchor != nil { Text("All dates of the task and its subtasks move by the same number of days.") }
                    }
                }
                Section {
                    Text(task.title)
                } footer: {
                    Text("The copy includes the subtasks.")
                }
            }
            .onChange(of: anchor) { _, anchor in
                if let value = anchor?.date(of: task) { date = value }
            }
            .navigationTitle("Create copy")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Create") {
                        let id = anchor.map { store.cloneFromTemplate(task, anchor: $0, date: date) } ?? store.duplicate(task)
                        if id != nil { dismiss() }
                    }
                    .accessibilityIdentifier("createCopy")
                }
            }
        }
    }
}

struct NoteEditorSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    @State private var notes: String
    @FocusState private var isFocused: Bool
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(task: TaskItem) {
        self.task = task
        _notes = State(initialValue: task.notes)
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                TextEditor(text: $notes)
                    .focused($isFocused)
                    .padding(12)
                    .background(Color(uiColor: .systemBackground))
                    .overlay(
                        RoundedRectangle(cornerRadius: 10)
                            .stroke(Color.secondary.opacity(0.3), lineWidth: 1)
                    )
                    .padding(16)
            }
            .background(Color(uiColor: .secondarySystemBackground))
            .navigationTitle("Notes")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                        .foregroundStyle(green)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if store.update(task, title: task.title, notes: notes,
                                        start: task.startDate, due: task.dueDate,
                                        contexts: Set(task.contexts), flag: task.flag) {
                            dismiss()
                        }
                    }
                    .foregroundStyle(green)
                    .fontWeight(.semibold)
                }
            }
            .onAppear {
                isFocused = true
            }
        }
    }
}

struct StartAndDueSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    @State private var hasStart: Bool
    @State private var startDate: Date
    @State private var hasStartTime: Bool
    @State private var hasDue: Bool
    @State private var dueDate: Date
    @State private var hasDueTime: Bool
    @State private var inheritDates: Bool
    @State private var lockPeriod: Bool = false
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(task: TaskItem) {
        self.task = task
        let s = task.startMoment ?? .now
        let d = task.dueMoment ?? .now
        _hasStartTime = State(initialValue: task.startTime != nil)
        _hasDueTime = State(initialValue: task.dueTime != nil)
        // A task at the top level has no dates to inherit.
        _inheritDates = State(initialValue: task.inheritDates && task.parent != nil)
        _hasStart = State(initialValue: task.startDate != nil)
        _startDate = State(initialValue: s)
        _hasDue = State(initialValue: task.dueDate != nil)
        _dueDate = State(initialValue: d)
    }

    private var startDateBinding: Binding<Date> {
        Binding(get: { startDate }, set: { value in
            if lockPeriod && hasDue {
                let days = Calendar.current.dateComponents([.day], from: Calendar.current.startOfDay(for: startDate), to: Calendar.current.startOfDay(for: value)).day ?? 0
                dueDate = Calendar.current.date(byAdding: .day, value: days, to: dueDate) ?? dueDate
            }
            startDate = value
        })
    }

    private var dueDateBinding: Binding<Date> {
        Binding(get: { dueDate }, set: { value in
            if lockPeriod && hasStart {
                let days = Calendar.current.dateComponents([.day], from: Calendar.current.startOfDay(for: dueDate), to: Calendar.current.startOfDay(for: value)).day ?? 0
                startDate = Calendar.current.date(byAdding: .day, value: days, to: startDate) ?? startDate
            }
            dueDate = value
        })
    }

    var body: some View {
        NavigationStack {
            Form {
                if task.parent != nil && task.recurrence == nil {
                    Section {
                        Toggle("Inherit dates from parent", isOn: $inheritDates)
                            .accessibilityIdentifier("inheritDatesToggle")
                    } footer: {
                        if inheritDates { Text("The dates follow the nearest parent that has them.") }
                    }
                }
                if !inheritDates { dateSections }
            }
            .navigationTitle("Start and Due")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }.foregroundStyle(green)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if store.update(task, title: task.title, notes: task.notes,
                                        start: hasStart ? startDate : nil,
                                        due: hasDue ? dueDate : nil,
                                        startTime: .init(startDate, isOn: hasStartTime),
                                        dueTime: .init(dueDate, isOn: hasDueTime),
                                        inheritDates: inheritDates,
                                        contexts: Set(task.contexts), flag: task.flag) {
                            dismiss()
                        }
                    }
                    .foregroundStyle(green)
                    .fontWeight(.semibold)
                }
            }
        }
    }

    @ViewBuilder private var dateSections: some View {
        let inherited = task.inheritedDates(in: store.snapshot.tasks)
        if inherited.start != nil || inherited.due != nil {
            Section {
                Button("Copy ancestor dates") {
                    lockPeriod = false
                    if let start = inherited.start { hasStart = true; startDate = start }
                    if let due = inherited.due { hasDue = true; dueDate = due }
                }
                .accessibilityIdentifier("copyAncestorDates")
            } footer: {
                Text("Copies available dates once; later ancestor edits do not change this task.")
            }
        }
        if hasStart && hasDue {
            Section {
                Toggle("Lock period", isOn: $lockPeriod)
                    .accessibilityIdentifier("lockPeriodToggle")
            }
        }
        Section("Start") {
            Toggle("Has start date", isOn: $hasStart)
            if hasStart {
                Toggle("Start time", isOn: $hasStartTime)
                    .accessibilityIdentifier("startTimeToggle")
                DatePicker("Start", selection: startDateBinding, displayedComponents: hasStartTime ? [.date, .hourAndMinute] : .date)
                    .datePickerStyle(.graphical)
            }
        }
        Section("Due") {
            Toggle("Has due date", isOn: $hasDue)
            if hasDue {
                Toggle("Due time", isOn: $hasDueTime)
                    .accessibilityIdentifier("dueTimeToggle")
                DatePicker("Due", selection: dueDateBinding, displayedComponents: hasDueTime ? [.date, .hourAndMinute] : .date)
                    .datePickerStyle(.graphical)
            }
        }
    }
}

struct ReminderSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    @State private var hasReminder: Bool
    @State private var reminderDate: Date
    @State private var selectedTab: Int = 0
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(task: TaskItem) {
        self.task = task
        _hasReminder = State(initialValue: task.reminderAt != nil)
        _reminderDate = State(initialValue: task.reminderDate ?? .now.addingTimeInterval(3600))
    }

    private var formattedDateTime: String {
        let formatter = DateFormatter()
        formatter.dateStyle = .medium
        formatter.timeStyle = .short
        return formatter.string(from: reminderDate)
    }

    private var tonightDate: Date {
        let calendar = Calendar.current
        var comps = calendar.dateComponents([.year, .month, .day], from: .now)
        comps.hour = 20
        comps.minute = 0
        return calendar.date(from: comps) ?? .now.addingTimeInterval(3600 * 2)
    }

    private var tomorrowMorningDate: Date {
        let calendar = Calendar.current
        guard let tomorrow = calendar.date(byAdding: .day, value: 1, to: .now) else { return .now.addingTimeInterval(86400) }
        var comps = calendar.dateComponents([.year, .month, .day], from: tomorrow)
        comps.hour = 9
        comps.minute = 0
        return calendar.date(from: comps) ?? tomorrow
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                HStack {
                    Text(hasReminder ? formattedDateTime : "No reminder")
                        .font(.headline)
                    Spacer()
                    Toggle("", isOn: $hasReminder)
                        .labelsHidden()
                        .accessibilityIdentifier("reminderToggle")
                }
                .padding()
                .background(Color(uiColor: .systemBackground))

                Divider()

                if hasReminder {
                    TabView(selection: $selectedTab) {
                        quickSetupGrid
                            .tabItem {
                                Label("Quick setup", systemImage: "bolt.fill")
                            }
                            .tag(0)

                        dateTimePicker
                            .tabItem {
                                Label("Date/Time", systemImage: "calendar")
                            }
                            .tag(1)
                    }
                    .tint(green)
                } else {
                    Spacer()
                    Text("Turn on the toggle to set a reminder.")
                        .foregroundStyle(.secondary)
                    Spacer()
                }
            }
            .background(Color(uiColor: .secondarySystemBackground))
            .navigationTitle("Reminder")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }.foregroundStyle(green)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if store.update(task, title: task.title, notes: task.notes,
                                        start: task.startDate, due: task.dueDate,
                                        contexts: Set(task.contexts), flag: task.flag,
                                        reminder: hasReminder ? reminderDate : nil,
                                        clearReminder: !hasReminder) {
                            dismiss()
                        }
                    }
                    .foregroundStyle(green)
                    .fontWeight(.semibold)
                }
            }
        }
    }

    private var quickSetupGrid: some View {
        Grid(horizontalSpacing: 1, verticalSpacing: 1) {
            GridRow {
                presetCell("NOW", subtitle: "") { reminderDate = .now.addingTimeInterval(60) }
                presetCell("TONIGHT", subtitle: "20:00") { reminderDate = tonightDate }
                presetCell("TOMORROW", subtitle: "09:00") { reminderDate = tomorrowMorningDate }
            }
            GridRow {
                presetCell("+1", subtitle: "DAY") { reminderDate = Calendar.current.date(byAdding: .day, value: 1, to: .now) ?? .now }
                presetCell("+1", subtitle: "WEEK") { reminderDate = Calendar.current.date(byAdding: .weekOfYear, value: 1, to: .now) ?? .now }
                presetCell("+1", subtitle: "HOUR") { reminderDate = Calendar.current.date(byAdding: .hour, value: 1, to: .now) ?? .now }
            }
            GridRow {
                presetCell("+2", subtitle: "HOURS") { reminderDate = Calendar.current.date(byAdding: .hour, value: 2, to: .now) ?? .now }
                presetCell("+5", subtitle: "MINUTES") { reminderDate = Calendar.current.date(byAdding: .minute, value: 5, to: .now) ?? .now }
                presetCell("+30", subtitle: "MINUTES") { reminderDate = Calendar.current.date(byAdding: .minute, value: 30, to: .now) ?? .now }
            }
        }
        .background(Color.secondary.opacity(0.2))
        .padding()
    }

    private func presetCell(_ title: String, subtitle: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            VStack(spacing: 2) {
                Text(title)
                    .font(.title2.bold())
                    .foregroundStyle(title == "NOW" ? green : .primary)
                if !subtitle.isEmpty {
                    Text(subtitle)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .padding(.vertical, 20)
            .background(Color(uiColor: .systemBackground))
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("reminderPreset-\(title.lowercased())-\(subtitle.lowercased())")
    }

    private var dateTimePicker: some View {
        DatePicker("Reminder time", selection: $reminderDate, displayedComponents: [.date, .hourAndMinute])
            .datePickerStyle(.graphical)
            .padding()
    }
}

struct FlagPickerSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem

    var body: some View {
        NavigationStack {
            List {
                Button("No flag") { choose(nil) }
                if store.snapshot.flags.isEmpty {
                    Button("Add default flags") { store.addDefaultFlags() }
                }
                ForEach(store.snapshot.flags.filter { !$0.hidden || $0.id == task.flag }) { flag in
                    Button {
                        choose(flag.id)
                    } label: {
                        HStack {
                            Image(systemName: "flag.fill").foregroundStyle(flagColor(flag.color))
                            Text(flag.name)
                            Spacer()
                            if task.flag == flag.id { Image(systemName: "checkmark") }
                        }
                    }
                }
            }
            .navigationTitle("Flag")
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } } }
        }
    }

    private func choose(_ flag: UInt64?) {
        if store.update(task, title: task.title, notes: task.notes, start: task.startDate,
                        due: task.dueDate, contexts: Set(task.contexts), flag: flag) {
            dismiss()
        }
    }
}

struct ContextsSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    @State private var contexts: Set<UInt64>
    @State private var newContextName = ""
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(task: TaskItem) {
        self.task = task
        _contexts = State(initialValue: Set(task.contexts))
    }

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                HStack {
                    TextField("Add new context", text: $newContextName)
                    if !newContextName.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                        Button("Add") {
                            let name = newContextName.trimmingCharacters(in: .whitespacesAndNewlines)
                            if let id = store.createContext(name: name) {
                                contexts.insert(id)
                            }
                            newContextName = ""
                        }
                        .foregroundStyle(green)
                    }
                }
                .padding()
                .background(Color(uiColor: .systemBackground))

                Divider()

                List {
                    ForEach(store.snapshot.contexts) { context in
                        Button {
                            if !contexts.insert(context.id).inserted {
                                contexts.remove(context.id)
                            }
                        } label: {
                            HStack {
                                Text(context.name)
                                Spacer()
                                if contexts.contains(context.id) {
                                    Image(systemName: "checkmark")
                                        .foregroundStyle(green)
                                }
                            }
                        }
                        .foregroundStyle(.primary)
                    }
                }
                .listStyle(.plain)
                .overlay {
                    if store.snapshot.contexts.isEmpty {
                        VStack(spacing: 16) {
                            Text("No contexts").foregroundStyle(.secondary)
                            Button("Create default contexts") {
                                _ = store.createContext(name: "Home")
                                _ = store.createContext(name: "Office")
                                _ = store.createContext(name: "Errands")
                                _ = store.createContext(name: "Calls")
                            }
                            .buttonStyle(.borderedProminent)
                            .tint(Color.blue)
                        }
                    }
                }
            }
            .navigationTitle("Contexts")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }.foregroundStyle(green)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        if store.update(task, title: task.title, notes: task.notes,
                                        start: task.startDate, due: task.dueDate,
                                        contexts: contexts, flag: task.flag) {
                            dismiss()
                        }
                    }
                    .foregroundStyle(green)
                    .fontWeight(.semibold)
                }
            }
        }
    }
}

