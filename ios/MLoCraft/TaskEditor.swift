import SwiftUI
import UIKit

struct ShareSheet: UIViewControllerRepresentable {
    let url: URL
    func makeUIViewController(context: Context) -> UIActivityViewController {
        UIActivityViewController(activityItems: [url], applicationActivities: nil)
    }
    func updateUIViewController(_ controller: UIActivityViewController, context: Context) {}
}

struct NewTaskSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State private var title = ""
    @State private var kind: TaskKind = .project
    let parent: UInt64

    var body: some View {
        NavigationStack {
            Form {
                TextField("Title", text: $title)
                Picker("Type", selection: $kind) {
                    ForEach(TaskKind.allCases, id: \.self) { Text($0.title).tag($0) }
                }
            }
            .navigationTitle("New task")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { if store.create(title: title, kind: kind, parent: parent) { dismiss() } }
                        .disabled(title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
        }
    }
}

struct MLOPrioritySlider: View {
    let title: String
    @Binding var score: UInt8
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    private static let levels: [(label: String, value: UInt8, color: Color)] = [
        ("Min", 0, .secondary),
        ("Little", 15, .blue),
        ("Less", 30, .teal),
        ("Normal", 50, Color(red: 0.35, green: 0.64, blue: 0.15)),
        ("More", 70, .orange),
        ("A lot", 85, Color(red: 0.9, green: 0.45, blue: 0.1)),
        ("Max", 100, .red)
    ]

    private var currentLevelIndex: Int {
        let val = Int(score)
        var closestIdx = 0
        var closestDist = 999
        for (i, lvl) in Self.levels.enumerated() {
            let dist = abs(Int(lvl.value) - val)
            if dist < closestDist {
                closestDist = dist
                closestIdx = i
            }
        }
        return closestIdx
    }

    private var levelBinding: Binding<Double> {
        Binding(
            get: { Double(currentLevelIndex) },
            set: { newIdx in
                let idx = min(max(Int(round(newIdx)), 0), 6)
                score = Self.levels[idx].value
            }
        )
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Text(title)
                    .font(.body)
                Spacer()
                let current = Self.levels[currentLevelIndex]
                Text(current.label)
                    .font(.subheadline.bold())
                    .foregroundStyle(current.color)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 2)
                    .background(current.color.opacity(0.12), in: Capsule())
            }

            Slider(value: levelBinding, in: 0...6, step: 1)
                .tint(Self.levels[currentLevelIndex].color)

            HStack {
                Text("Min").font(.caption2).foregroundStyle(.secondary)
                Spacer()
                Text("Normal").font(.caption2).foregroundStyle(.secondary)
                Spacer()
                Text("Max").font(.caption2).foregroundStyle(.secondary)
            }
        }
        .padding(.vertical, 4)
    }
}

struct TaskEditor: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    let task: TaskItem
    @State private var title: String
    @State private var notes: String
    @State private var hasStartDate: Bool
    @State private var startDate: Date
    @State private var hasStartTime: Bool
    @State private var hasDueDate: Bool
    @State private var dueDate: Date
    @State private var hasDueTime: Bool
    @State private var inheritDates: Bool
    @State private var lockPeriod: Bool = false
    @State private var contexts: Set<UInt64>
    @State private var flag: UInt64?
    @State private var addingContext = false
    @State private var newContextName = ""

    // Recurrence
    @State private var repeats: Bool
    @State private var recurrenceFreq: String
    @State private var recurrenceEvery: UInt32
    @State private var recurrenceWeekdays: Set<Int>
    @State private var recurrenceEndType: String
    @State private var recurrenceEndOccurrences: UInt32
    @State private var recurrenceEndDate: Date
    @State private var recurrenceSubtaskResetMode: String
    @State private var recurrenceTrigger: String
    @State private var recurrenceCreateCompletedCopy: Bool

    // Dependencies
    @State private var dependencies: Set<UInt64>
    @State private var dependencyMode: String
    @State private var dependencyDelayDays: UInt32

    // Project & Scoring
    @State private var isProject: Bool
    @State private var starred: Bool
    @State private var importance: UInt8
    @State private var urgency: UInt8
    @State private var hasEffort: Bool
    @State private var effortPoints: UInt32
    @State private var goal: String
    @State private var hideInActions: Bool
    @State private var isFolder: Bool
    @State private var subtasksInOrder: Bool
    @State private var textTags: [String]
    @State private var newTagText: String = ""
    @State private var hasTimeRequired: Bool
    @State private var timeRequiredMinutes: UInt32
    // GTD Review (IMG_0221)
    @State private var hasReview: Bool
    @State private var reviewDate: Date
    @State private var hasReviewInterval: Bool
    @State private var reviewIntervalDays: UInt32
    @AppStorage("hideDefaultsInEditor") private var hideDefaults = false
    @State private var moving = false
    @State private var showingProjectSettings = false
    @State private var confirmingTrash = false
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(task: TaskItem) {
        self.task = task
        _title = State(initialValue: task.title)
        _notes = State(initialValue: task.notes)
        _hasStartDate = State(initialValue: task.startDate != nil)
        _startDate = State(initialValue: task.startMoment ?? .now)
        _hasStartTime = State(initialValue: task.startTime != nil)
        _hasDueDate = State(initialValue: task.dueDate != nil)
        _dueDate = State(initialValue: task.dueMoment ?? .now)
        _hasDueTime = State(initialValue: task.dueTime != nil)
        // A task at the top level has no dates to inherit.
        _inheritDates = State(initialValue: task.inheritDates && task.parent != nil)
        _contexts = State(initialValue: Set(task.contexts))
        _flag = State(initialValue: task.flag)

        _repeats = State(initialValue: task.recurrence != nil)
        _recurrenceFreq = State(initialValue: task.recurrence?.frequency ?? "daily")
        _recurrenceEvery = State(initialValue: task.recurrence?.every ?? 1)
        _recurrenceWeekdays = State(initialValue: Set(task.recurrence?.weekdays ?? []))
        _recurrenceEndType = State(initialValue: task.recurrence?.endType ?? "none")
        _recurrenceEndOccurrences = State(initialValue: task.recurrence?.endOccurrences ?? 5)
        _recurrenceEndDate = State(initialValue: TaskItem.calendarDate(task.recurrence?.endDate) ?? .now.addingTimeInterval(86400 * 30))
        _recurrenceSubtaskResetMode = State(initialValue: task.recurrence?.subtaskResetMode ?? "none")
        _recurrenceTrigger = State(initialValue: task.recurrence?.trigger ?? "on_parent_completion")
        _recurrenceCreateCompletedCopy = State(initialValue: task.recurrence?.createCompletedCopy ?? false)

        _dependencies = State(initialValue: Set(task.dependencies))
        _dependencyMode = State(initialValue: task.dependencyMode)
        _dependencyDelayDays = State(initialValue: task.dependencyDelayDays)

        _isProject = State(initialValue: task.kind == .project)
        _starred = State(initialValue: task.starred)
        _importance = State(initialValue: task.importance ?? 0)
        _urgency = State(initialValue: task.urgency ?? 0)
        _hasEffort = State(initialValue: task.effortPoints != nil)
        _effortPoints = State(initialValue: task.effortPoints ?? 10)
        _goal = State(initialValue: task.goal)
        _hideInActions = State(initialValue: task.hideInActions)
        _isFolder = State(initialValue: task.kind == .folder)
        _subtasksInOrder = State(initialValue: task.projectMode == "sequential")
        _textTags = State(initialValue: task.textTags)
        _hasTimeRequired = State(initialValue: task.timeRequiredMinutes != nil)
        _timeRequiredMinutes = State(initialValue: task.timeRequiredMinutes ?? 30)
        _hasReview = State(initialValue: task.reviewDate != nil)
        _reviewDate = State(initialValue: task.nextReviewDate ?? .now)
        _hasReviewInterval = State(initialValue: task.reviewIntervalDays != nil)
        _reviewIntervalDays = State(initialValue: task.reviewIntervalDays ?? 7)
    }

    private var startDateBinding: Binding<Date> {
        Binding(get: { startDate }, set: { value in
            if lockPeriod && hasDueDate {
                let days = Calendar.current.dateComponents([.day], from: Calendar.current.startOfDay(for: startDate), to: Calendar.current.startOfDay(for: value)).day ?? 0
                dueDate = Calendar.current.date(byAdding: .day, value: days, to: dueDate) ?? dueDate
            }
            startDate = value
        })
    }

    private var dueDateBinding: Binding<Date> {
        Binding(get: { dueDate }, set: { value in
            if lockPeriod && hasStartDate {
                let days = Calendar.current.dateComponents([.day], from: Calendar.current.startOfDay(for: dueDate), to: Calendar.current.startOfDay(for: value)).day ?? 0
                startDate = Calendar.current.date(byAdding: .day, value: days, to: startDate) ?? startDate
            }
            dueDate = value
        })
    }

    private func addNewTag() {
        let tag = newTagText.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !tag.isEmpty else { return }
        if !textTags.contains(tag) {
            textTags.append(tag)
        }
        newTagText = ""
    }

    @ViewBuilder private var datesSection: some View {
        Section("Dates") {
            if task.parent != nil && !repeats {
                Toggle("Inherit dates from parent", isOn: $inheritDates)
                    .accessibilityIdentifier("inheritDatesToggle")
            }
            if inheritDates && !repeats {
                Text("The dates follow the nearest parent that has them.")
                    .font(.caption).foregroundStyle(.secondary)
            } else {
                dateFields
            }
        }
    }

    @ViewBuilder private var dateFields: some View {
        let inherited = task.inheritedDates(in: store.snapshot.tasks)
        if inherited.start != nil || inherited.due != nil {
            Button("Copy ancestor dates") {
                lockPeriod = false
                if let start = inherited.start { hasStartDate = true; startDate = start }
                if let due = inherited.due { hasDueDate = true; dueDate = due }
            }
            .accessibilityIdentifier("copyAncestorDates")
            Text("Copies available dates from ancestors once. Later changes to ancestor dates are not applied automatically.")
                .font(.caption).foregroundStyle(.secondary)
        }
        Toggle("Start date", isOn: $hasStartDate)
            .accessibilityIdentifier("startDateToggle")
        if hasStartDate {
            DatePicker("Start date", selection: startDateBinding, displayedComponents: hasStartTime ? [.date, .hourAndMinute] : .date)
            Toggle("Start time", isOn: $hasStartTime)
                .accessibilityIdentifier("startTimeToggle")
        }
        Toggle("Due date", isOn: $hasDueDate)
            .accessibilityIdentifier("dueDateToggle")
        if hasDueDate {
            DatePicker("Due date", selection: dueDateBinding, displayedComponents: hasDueTime ? [.date, .hourAndMinute] : .date)
            Toggle("Due time", isOn: $hasDueTime)
                .accessibilityIdentifier("dueTimeToggle")
        }
        if hasStartDate && hasDueDate {
            Toggle("Lock period", isOn: $lockPeriod)
                .accessibilityIdentifier("lockPeriodToggle")
        }
    }

    private var weekdayChips: some View {
        HStack(spacing: 4) {
            ForEach(RecurrenceRuleItem.weekdayOrder, id: \.self) { day in
                let selected = recurrenceWeekdays.contains(day)
                Button {
                    if selected { recurrenceWeekdays.remove(day) } else { recurrenceWeekdays.insert(day) }
                } label: {
                    Text(RecurrenceRuleItem.weekdayName(day))
                        .font(.caption.weight(.medium))
                        .lineLimit(1)
                        .minimumScaleFactor(0.6)
                        .frame(maxWidth: .infinity, minHeight: 36)
                        .foregroundStyle(selected ? Color.white : .primary)
                        .background(selected ? green : Color(uiColor: .tertiarySystemFill), in: Capsule())
                }
                // A plain style keeps the buttons of one Form row separate.
                .buttonStyle(.plain)
                .accessibilityAddTraits(selected ? .isSelected : [])
                .accessibilityIdentifier("repeatDay-\(day)")
            }
        }
    }

    @ViewBuilder private var repeatSection: some View {
        Section("Repeat") {
            Toggle("Repeats", isOn: $repeats)
                .accessibilityIdentifier("repeatsToggle")
            if repeats {
                Picker("Frequency", selection: $recurrenceFreq) {
                    Text("Daily").tag("daily")
                    Text("Weekly").tag("weekly")
                    Text("Monthly").tag("monthly")
                    Text("Yearly").tag("yearly")
                    Text("After completion").tag("after_completion")
                }

                let unitName: String = {
                    switch recurrenceFreq {
                    case "weekly": return recurrenceEvery == 1 ? "week" : "weeks"
                    case "monthly": return recurrenceEvery == 1 ? "month" : "months"
                    case "yearly": return recurrenceEvery == 1 ? "year" : "years"
                    default: return recurrenceEvery == 1 ? "day" : "days"
                    }
                }()
                Stepper("Every \(recurrenceEvery) \(unitName)", value: $recurrenceEvery, in: 1...365)
                if recurrenceFreq == "weekly" { weekdayChips }

                Picker("End condition", selection: $recurrenceEndType) {
                    Text("Never").tag("none")
                    Text("After count").tag("occurrences")
                    Text("Until date").tag("until_date")
                }
                if recurrenceEndType == "occurrences" {
                    Stepper("Count: \(recurrenceEndOccurrences)", value: $recurrenceEndOccurrences, in: 1...100)
                } else if recurrenceEndType == "until_date" {
                    DatePicker("Until", selection: $recurrenceEndDate, displayedComponents: .date)
                }

                Picker("Reset subtasks", selection: $recurrenceSubtaskResetMode) {
                    Text("Keep status").tag("none")
                    Text("Reset all subtasks").tag("reset_all")
                    Text("Reset if all completed").tag("reset_if_all_completed")
                }

                Toggle("Create completed copy", isOn: $recurrenceCreateCompletedCopy)

                if task.children.count > 0 || task.kind == .project {
                    Picker("Recurrence trigger", selection: $recurrenceTrigger) {
                        Text("On parent completion").tag("on_parent_completion")
                        Text("On any subtask completed").tag("on_any_subtask_completed")
                        Text("On all subtasks completed").tag("on_all_subtasks_completed")
                    }
                }
            }
        }
    }

    @ViewBuilder private var reviewSection: some View {
        Section("Review") {
            Toggle("Review Date", isOn: $hasReview)
                .accessibilityIdentifier("reviewDateToggle")
            if hasReview {
                DatePicker("Next Review", selection: $reviewDate, displayedComponents: .date)
                    .accessibilityIdentifier("reviewDatePicker")
                Toggle("Recurring Review", isOn: $hasReviewInterval)
                if hasReviewInterval {
                    Picker("Review Interval", selection: $reviewIntervalDays) {
                        if ![7, 14, 30, 90, 180, 365].contains(reviewIntervalDays) {
                            Text("Every \(reviewIntervalDays) days").tag(reviewIntervalDays)
                        }
                        Text("Every 1 week").tag(UInt32(7))
                        Text("Every 2 weeks").tag(UInt32(14))
                        Text("Every month").tag(UInt32(30))
                        Text("Every 3 months").tag(UInt32(90))
                        Text("Every 6 months").tag(UInt32(180))
                        Text("Every year").tag(UInt32(365))
                    }
                }
            }
        }
    }

    @ViewBuilder private var dependenciesSection: some View {
        NavigationLink {
            List {
                Section("Rule") {
                    Picker("Mode", selection: $dependencyMode) {
                        Text("All prerequisites").tag("all")
                        Text("Any prerequisite").tag("any")
                    }
                    Stepper("Delay days: \(dependencyDelayDays)", value: $dependencyDelayDays, in: 0...365)
                }
                Section("Prerequisites") {
                    ForEach(store.snapshot.tasks.filter { $0.id != task.id && !$0.deleted && $0.status == .active }) { item in
                        Button {
                            if dependencies.contains(item.id) {
                                dependencies.remove(item.id)
                            } else {
                                dependencies.insert(item.id)
                            }
                        } label: {
                            HStack {
                                Text(item.title)
                                Spacer()
                                if dependencies.contains(item.id) { Image(systemName: "checkmark") }
                            }
                        }
                        .accessibilityIdentifier("dep-\(item.id)")
                    }
                }
            }
            .navigationTitle("Dependencies")
        } label: {
            LabeledContent("Dependencies", value: "\(dependencies.count)")
        }
        .accessibilityIdentifier("editDependencies")
    }

    @ViewBuilder private var contextsSection: some View {
        NavigationLink {
            List {
                ForEach(store.snapshot.contexts) { context in
                    Button {
                        if !contexts.insert(context.id).inserted { contexts.remove(context.id) }
                    } label: {
                        HStack {
                            Text(context.name)
                            Spacer()
                            if contexts.contains(context.id) { Image(systemName: "checkmark") }
                        }
                    }
                    .accessibilityIdentifier("context-\(context.id)")
                }
            }
            .navigationTitle("Contexts")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button { addingContext = true } label: { Image(systemName: "plus") }
                        .accessibilityLabel("New context")
                        .accessibilityIdentifier("newContext")
                }
            }
            .alert("New context", isPresented: $addingContext) {
                TextField("Name", text: $newContextName)
                Button("Create") {
                    let name = newContextName.trimmingCharacters(in: .whitespacesAndNewlines)
                    if let id = store.createContext(name: name) { contexts.insert(id) }
                    newContextName = ""
                }
                Button("Cancel", role: .cancel) { newContextName = "" }
            }
            .overlay {
                if store.snapshot.contexts.isEmpty {
                    ContentUnavailableView("No contexts", systemImage: "at")
                }
            }
        } label: {
            LabeledContent("Contexts", value: "\(contexts.count)")
        }
        .accessibilityIdentifier("editContexts")
    }

    @ViewBuilder private var flagSection: some View {
        NavigationLink {
            List {
                Button("No flag") { flag = nil }
                    .accessibilityIdentifier("flag-none")
                if store.snapshot.flags.isEmpty {
                    Button("Add default flags") { store.addDefaultFlags() }
                }
                ForEach(store.snapshot.flags.filter { !$0.hidden || $0.id == flag }) { item in
                    Button {
                        flag = item.id
                    } label: {
                        HStack {
                            Image(systemName: "flag.fill").foregroundStyle(flagColor(item.color))
                            Text(item.name)
                            Spacer()
                            if flag == item.id { Image(systemName: "checkmark") }
                        }
                    }
                    .accessibilityIdentifier("flag-\(item.id)")
                }
            }
            .navigationTitle("Flag")
        } label: {
            LabeledContent("Flag", value: store.snapshot.flags.first(where: { $0.id == flag })?.name ?? String(localized: "No flag"))
        }
        .accessibilityIdentifier("editFlag")
    }

    @ViewBuilder private var prioritySection: some View {
        Section("Priority & Scoring") {
            Toggle("Starred", isOn: $starred)
                .accessibilityIdentifier("starredToggle")
            MLOPrioritySlider(title: "Importance", score: $importance)
                .accessibilityIdentifier("importanceSlider")
            MLOPrioritySlider(title: "Urgency", score: $urgency)
                .accessibilityIdentifier("urgencySlider")
            Toggle("Effort points", isOn: $hasEffort)
            if hasEffort {
                Stepper("Points: \(effortPoints)", value: $effortPoints, in: 0...1000)
            }
        }
    }

    private var workspaceTags: [String] {
        let allTags = store.snapshot.tasks.flatMap(\.textTags)
        var seen = Set<String>()
        var unique: [String] = []
        for t in allTags {
            if seen.insert(t).inserted { unique.append(t) }
        }
        return unique.sorted().filter { !textTags.contains($0) }
    }

    @ViewBuilder private var timeRequiredSection: some View {
        Section("Time Required") {
            Toggle("Time required", isOn: $hasTimeRequired)
                .accessibilityIdentifier("timeRequiredToggle")
            if hasTimeRequired {
                Stepper("\(timeRequiredMinutes) min (\(String(format: "%.1f", Double(timeRequiredMinutes) / 60.0)) h)", value: $timeRequiredMinutes, in: 5...1440, step: 15)
                    .accessibilityIdentifier("timeRequiredStepper")
            }
        }
    }

    @ViewBuilder private var tagsSection: some View {
        Section("Text Tags") {
            HStack {
                TextField("New tag", text: $newTagText)
                    .accessibilityIdentifier("newTextTagField")
                    .submitLabel(.done)
                    .onSubmit(addNewTag)
                Button(action: addNewTag) {
                    Image(systemName: "plus.circle.fill")
                        .foregroundStyle(green)
                }
                .disabled(newTagText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                .accessibilityIdentifier("addTextTagButton")
            }
            if !workspaceTags.isEmpty {
                VStack(alignment: .leading, spacing: 6) {
                    Text("Existing tags:")
                        .font(.caption2.bold())
                        .foregroundStyle(.secondary)
                    ScrollView(.horizontal, showsIndicators: false) {
                        HStack(spacing: 8) {
                            ForEach(workspaceTags, id: \.self) { tag in
                                Button {
                                    if !textTags.contains(tag) {
                                        textTags.append(tag)
                                    }
                                } label: {
                                    HStack(spacing: 4) {
                                        Image(systemName: "tag.fill")
                                            .font(.caption2)
                                        Text(tag)
                                            .font(.caption)
                                    }
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 5)
                                    .background(Color.secondary.opacity(0.12), in: Capsule())
                                    .foregroundStyle(.primary)
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                }
                .padding(.vertical, 4)
            }
            if !textTags.isEmpty {
                ForEach(textTags, id: \.self) { tag in
                    HStack {
                        Text(tag)
                        Spacer()
                        Button {
                            textTags.removeAll { $0 == tag }
                        } label: {
                            Image(systemName: "xmark.circle.fill").foregroundStyle(.secondary)
                        }
                    }
                }
            }
        }
    }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Title", text: $title)
                    .accessibilityIdentifier("editTaskTitle")
                NavigationLink("Notes") {
                    TextEditor(text: $notes)
                        .padding(8)
                        .navigationTitle("Notes")
                        .accessibilityIdentifier("taskNotes")
                }
                if !hideDefaults || hasStartDate || hasDueDate || inheritDates { datesSection }
                if !hideDefaults || repeats { repeatSection }
                if !hideDefaults || hasReview { reviewSection }
                if !hideDefaults || !dependencies.isEmpty { dependenciesSection }
                if !hideDefaults || !contexts.isEmpty { contextsSection }
                if !hideDefaults || flag != nil { flagSection }
                if !hideDefaults || starred || importance > 0 || urgency > 0 || hasEffort { prioritySection }
                if !hideDefaults || hasTimeRequired { timeRequiredSection }
                if !hideDefaults || !textTags.isEmpty { tagsSection }

                Section("Organization") {
                    Toggle("Folder", isOn: $isFolder)
                        .accessibilityIdentifier("folderToggle")
                        .disabled(task.id == store.snapshot.inbox)
                        .onChange(of: isFolder) { _, folder in
                            if folder { isProject = false }
                            else if !task.children.isEmpty { isProject = true }
                        }
                    Toggle("Subtasks in order", isOn: $subtasksInOrder)
                        .accessibilityIdentifier("subtasksInOrderToggle")
                        .disabled(!isProject || isFolder)
                    Picker("Goal", selection: $goal) {
                        Text("None").tag("none")
                        Text("This week").tag("week")
                        Text("This month").tag("month")
                        Text("This year").tag("year")
                    }
                    Toggle("Hide branch in To-Do", isOn: $hideInActions)
                    Button { showingProjectSettings = true } label: {
                        HStack {
                            Text("Project")
                            Spacer()
                            Text(isProject ? String(localized: "Yes") : String(localized: "No"))
                                .foregroundStyle(.secondary)
                            Image(systemName: "chevron.right").foregroundStyle(.secondary)
                        }
                    }
                    .accessibilityIdentifier("projectSettingsButton")
                    .disabled(task.id == store.snapshot.inbox)
                    Button("Move Task...") { moving = true }
                        .accessibilityIdentifier("moveTaskButton")
                }

                Section {
                    Toggle("Hide Defaults", isOn: $hideDefaults)
                        .accessibilityIdentifier("hideDefaultsToggle")
                }

                LabeledContent("Type", value: (isFolder ? TaskKind.folder : (isProject ? .project : .task)).title)
                    .accessibilityIdentifier("taskKindValue")
                Button("Move to Trash", role: .destructive) { confirmingTrash = true }
            }
            .navigationTitle("Edit Task")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        let recItem: RecurrenceRuleItem? = repeats ? RecurrenceRuleItem(
                            frequency: recurrenceFreq,
                            every: max(1, recurrenceEvery),
                            endType: recurrenceEndType,
                            endOccurrences: recurrenceEndType == "occurrences" ? recurrenceEndOccurrences : nil,
                            endDate: recurrenceEndType == "until_date" ? store.dateString(recurrenceEndDate) : nil,
                            subtaskResetMode: recurrenceSubtaskResetMode != "none" ? recurrenceSubtaskResetMode : nil,
                            trigger: recurrenceTrigger != "on_parent_completion" ? recurrenceTrigger : nil,
                            createCompletedCopy: recurrenceCreateCompletedCopy ? true : nil,
                            weekdays: recurrenceFreq == "weekly" && !recurrenceWeekdays.isEmpty ? recurrenceWeekdays.sorted() : nil
                        ) : nil

                        let startArg = hasStartDate ? startDate : nil
                        let dueArg = hasDueDate ? dueDate : nil
                        let effortArg = hasEffort ? effortPoints : nil
                        let clearEffortArg = !hasEffort && task.effortPoints != nil
                        let projectModeArg = isProject && !isFolder ? (subtasksInOrder ? "sequential" : "parallel") : nil
                        let clearRecurrenceArg = !repeats && task.recurrence != nil
                        let depsArg = Array(dependencies)
                        let newKind: TaskKind = isFolder ? .folder : (isProject ? .project : .task)
                        let timeReqArg = hasTimeRequired ? timeRequiredMinutes : nil
                        let clearTimeReq = !hasTimeRequired && task.timeRequiredMinutes != nil
                        let reviewDateArg = hasReview ? reviewDate : nil
                        let clearReviewDateArg = !hasReview && task.reviewDate != nil
                        let reviewIntervalArg = (hasReview && hasReviewInterval) ? reviewIntervalDays : nil
                        let clearReviewIntervalArg = (!hasReview || !hasReviewInterval) && task.reviewIntervalDays != nil

                        if store.update(
                            task,
                            title: title,
                            notes: notes,
                            start: startArg,
                            due: dueArg,
                            startTime: .init(startDate, isOn: hasStartTime),
                            dueTime: .init(dueDate, isOn: hasDueTime),
                            inheritDates: inheritDates && !repeats,
                            contexts: contexts,
                            flag: flag,
                            importance: importance,
                            urgency: urgency,
                            starred: starred,
                            effortPoints: effortArg,
                            clearEffort: clearEffortArg,
                            projectMode: projectModeArg,
                            recurrence: recItem,
                            clearRecurrence: clearRecurrenceArg,
                            dependencies: depsArg,
                            dependencyMode: dependencyMode,
                            dependencyDelayDays: dependencyDelayDays,
                            goal: goal,
                            hideInActions: hideInActions,
                            textTags: textTags,
                            timeRequiredMinutes: timeReqArg,
                            clearTimeRequired: clearTimeReq,
                            reviewDate: reviewDateArg,
                            clearReviewDate: clearReviewDateArg,
                            reviewIntervalDays: reviewIntervalArg,
                            clearReviewInterval: clearReviewIntervalArg,
                            kind: newKind
                        ) {
                            dismiss()
                        }
                    }
                    .disabled(title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    .accessibilityIdentifier("saveTaskDetails")
                }
            }
            .sheet(isPresented: $moving) { MoveTaskSheet(task: task) }
            .sheet(isPresented: $showingProjectSettings) {
                ProjectSettingsSheet(isProject: $isProject, hasChildren: !task.children.isEmpty)
            }
            .onChange(of: isProject) { _, project in
                if project { isFolder = false }
            }
            .confirmationDialog("Move task to trash?", isPresented: $confirmingTrash) {
                Button("Trash", role: .destructive) {
                    store.trash(task)
                    dismiss()
                }
            }
        }
    }

}

struct ProjectSettingsSheet: View {
    @Environment(\.dismiss) private var dismiss
    @Binding private var isProject: Bool
    @State private var draftIsProject: Bool
    let hasChildren: Bool

    init(isProject: Binding<Bool>, hasChildren: Bool) {
        _isProject = isProject
        _draftIsProject = State(initialValue: isProject.wrappedValue)
        self.hasChildren = hasChildren
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    Toggle("Is Project", isOn: $draftIsProject)
                        .accessibilityIdentifier("isProjectToggle")
                        .disabled(isProject && hasChildren)
                } footer: {
                    if isProject && hasChildren {
                        Text("A task with subtasks must remain a project or a folder.")
                    }
                }
            }
            .navigationTitle("Project")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") {
                        isProject = draftIsProject
                        dismiss()
                    }
                    .accessibilityIdentifier("saveProjectSettings")
                }
            }
        }
    }
}

