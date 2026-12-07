import SwiftUI
import UIKit

struct CaptureSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @State private var raw = ""
    @State private var preview: CapturePreview?
    @State private var title = ""
    @State private var parent: UInt64 = 0
    @State private var hasStart = false
    @State private var start = Date.now
    @State private var hasDue = false
    @State private var due = Date.now
    @State private var starred = false
    @State private var hasReminder: Bool
    @State private var reminder: Date
    @State private var addAnother = false
    @FocusState private var inputFocused: Bool

    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)
    private let parseButtonGreen = Color(red: 0.70, green: 0.82, blue: 0.54)

    init(reminderMode: Bool) {
        _hasReminder = State(initialValue: reminderMode)
        _reminder = State(initialValue: Date.now.addingTimeInterval(3600))
    }

    private var sheetTitle: String {
        if parent == 0 || parent == store.snapshot.inbox {
            return "Add to Inbox"
        } else if let item = store.snapshot.byID[parent] {
            return "Add to \(item.title)"
        } else {
            return "Add task"
        }
    }

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    TextField("", text: $raw, axis: .vertical)
                        .lineLimit(3...7)
                        .focused($inputFocused)
                        .tint(green)
                        .accessibilityIdentifier("captureInput")
                } header: {
                    Text("ADD NEW TASK")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                }

                if preview == nil {
                    Section {
                        Button {
                            parse()
                        } label: {
                            Text("Parse and preview task")
                                .font(.system(size: 17, weight: .medium))
                                .foregroundStyle(.white)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 12)
                                .background(parseButtonGreen, in: RoundedRectangle(cornerRadius: 6))
                        }
                        .buttonStyle(.plain)
                        .disabled(raw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        .opacity(raw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? 0.6 : 1.0)
                        .accessibilityIdentifier("captureParse")
                        .listRowInsets(EdgeInsets(top: 8, leading: 16, bottom: 12, trailing: 16))
                        .listRowBackground(Color.clear)

                        VStack(alignment: .leading, spacing: 14) {
                            Text("MLO can parse user's input and convert it to valid date or other task parameters.")
                                .font(.subheadline)
                                .foregroundStyle(.secondary)

                            VStack(alignment: .leading, spacing: 4) {
                                Text("Examples:")
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Text("Call Bob tomorrow 3:10 pm")
                                Text("Ask Marry remind in 3 days 3pm")
                                Text("Call John rmd in 10 min context @calls")
                                Text("Call Linda remind Friday 2pm")
                                Text("Ask Michael in 2 d remind in 3 h -i5 -star")
                            }
                            .font(.subheadline)
                            .foregroundStyle(.secondary)

                            VStack(alignment: .leading, spacing: 4) {
                                Text("Reserved words:")
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Text("* reminder or remind or rmd - to set reminder")
                                Text("* context - to set context(s)")
                                Text("* days of week")
                                Text("* tomorrow, in X days, in X d, in X min, in X h")
                                Text("* date and time in local format")
                            }
                            .font(.subheadline)
                            .foregroundStyle(.secondary)

                            VStack(alignment: .leading, spacing: 4) {
                                Text("Advanced options:")
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Text("-star to star a task")
                                Text("-s to set start date")
                                Text("-h to hide it in todo")
                                Text("-i1 to -i5 to set importance")
                                Text("-u1 to -u5 to set urgency")
                                Text("-p to set project")
                                Text("-f to set folder")
                                Text("-tofld to move to a folder")
                                Text("-toprj to move to a project")
                            }
                            .font(.subheadline)
                            .foregroundStyle(.secondary)

                            VStack(alignment: .leading, spacing: 4) {
                                Text("Use quotation to not parse the keywords:")
                                    .font(.subheadline.weight(.semibold))
                                    .foregroundStyle(.secondary)
                                Text("\"Call Bob tomorrow and remind about the meeting\" in 1 d remind")
                            }
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                        }
                        .padding(.vertical, 4)
                        .listRowInsets(EdgeInsets(top: 0, leading: 16, bottom: 20, trailing: 16))
                        .listRowBackground(Color.clear)
                    }
                } else if let preview {
                    Section {
                        HStack {
                            Text("Previewing Parsed Fields")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.secondary)
                            Spacer()
                            Button("Hide preview") {
                                withAnimation {
                                    self.preview = nil
                                }
                            }
                            .font(.caption)
                            .foregroundStyle(green)
                        }
                    }
                    .listRowBackground(Color.clear)

                    Section("Preview") {
                        TextField("Title", text: $title)
                            .accessibilityIdentifier("captureTitle")
                        LabeledContent("Type", value: preview.kind.title)
                        if !preview.contexts.isEmpty {
                            LabeledContent("Contexts", value: preview.contexts.joined(separator: ", "))
                        }
                        if preview.importance > 0 || preview.urgency > 0 {
                            LabeledContent("Priority", value: "\(preview.importance) / \(preview.urgency)")
                        }
                        Picker("Parent", selection: $parent) {
                            Text("Inbox / top level").tag(UInt64(0))
                            ForEach(store.snapshot.tasks.filter { !$0.deleted && $0.kind != .task }) { item in
                                Text(item.title).tag(item.id)
                            }
                        }
                        Toggle("Star", isOn: $starred)
                        Toggle("Start date", isOn: $hasStart)
                        if hasStart { DatePicker("Start", selection: $start, displayedComponents: .date) }
                        Toggle("Due date", isOn: $hasDue)
                        if hasDue { DatePicker("Due", selection: $due, displayedComponents: .date) }
                    }
                    Section {
                        Toggle("Remind me", isOn: $hasReminder)
                        if hasReminder {
                            DatePicker("At", selection: $reminder, displayedComponents: [.date, .hourAndMinute])
                            ScrollView(.horizontal, showsIndicators: false) {
                                HStack {
                                    preset("+5 min", component: .minute, value: 5)
                                    preset("+10 min", component: .minute, value: 10)
                                    preset("+1 hour", component: .hour, value: 1)
                                    preset("+4 hours", component: .hour, value: 4)
                                    preset("+1 day", component: .day, value: 1)
                                    preset("+1 week", component: .weekOfYear, value: 1)
                                }
                            }
                        }
                    } header: {
                        Text("Reminder")
                    } footer: {
                        Text("The reminder time is saved with the task. A local device alert will be scheduled.")
                    }
                    Section { Toggle("Add another after saving", isOn: $addAnother) }
                }
            }
            .navigationTitle(sheetTitle)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel") { dismiss() }
                        .foregroundStyle(green)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save") { save() }
                        .disabled(raw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                        .foregroundStyle(raw.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? .secondary : green)
                        .accessibilityIdentifier("captureSave")
                }
            }
            .onAppear { inputFocused = true }
        }
    }

    private func preset(_ label: String, component: Calendar.Component, value: Int) -> some View {
        Button(label) { reminder = Calendar.current.date(byAdding: component, value: value, to: .now) ?? .now }
            .buttonStyle(.bordered)
    }

    private func parse() {
        let trimmed = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, let result = store.previewCapture(trimmed) else { return }
        preview = result
        title = result.title.isEmpty ? trimmed : result.title
        hasStart = result.start != nil
        start = TaskItem.calendarDate(result.start) ?? .now
        hasDue = result.due != nil
        due = TaskItem.calendarDate(result.due) ?? .now
        starred = result.starred
        if let rem = result.reminderAt, let date = TaskItem.calendarDateTime(rem) {
            hasReminder = true
            reminder = date
        }
        inputFocused = false
    }

    private func save() {
        let trimmedRaw = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedRaw.isEmpty else { return }

        if preview == nil {
            // Direct save without needing to click preview:
            if let result = store.previewCapture(trimmedRaw) {
                let parsedStart = TaskItem.calendarDate(result.start)
                let parsedDue = TaskItem.calendarDate(result.due)
                let parsedReminder = result.reminderAt.flatMap { TaskItem.calendarDateTime($0) }
                let finalReminder = hasReminder ? (parsedReminder ?? reminder) : parsedReminder

                if store.createCapture(
                    raw: trimmedRaw,
                    title: result.title.isEmpty ? trimmedRaw : result.title,
                    parent: parent == 0 ? nil : parent,
                    start: parsedStart,
                    due: parsedDue,
                    starred: result.starred,
                    reminder: finalReminder
                ) {
                    if addAnother {
                        raw = ""
                        title = ""
                        preview = nil
                        inputFocused = true
                    } else {
                        dismiss()
                    }
                }
                return
            } else {
                // Fallback if preview capture returned nil, save raw directly as title
                if store.createCapture(
                    raw: trimmedRaw,
                    title: trimmedRaw,
                    parent: parent == 0 ? nil : parent,
                    start: hasStart ? start : nil,
                    due: hasDue ? due : nil,
                    starred: starred,
                    reminder: hasReminder ? reminder : nil
                ) {
                    if addAnother {
                        raw = ""
                        title = ""
                        preview = nil
                        inputFocused = true
                    } else {
                        dismiss()
                    }
                }
                return
            }
        }

        // Preview was open and possibly customized:
        let finalTitle = title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ? trimmedRaw : title
        if store.createCapture(
            raw: trimmedRaw,
            title: finalTitle,
            parent: parent == 0 ? nil : parent,
            start: hasStart ? start : nil,
            due: hasDue ? due : nil,
            starred: starred,
            reminder: hasReminder ? reminder : nil
        ) {
            if addAnother {
                raw = ""
                title = ""
                preview = nil
                inputFocused = true
            } else {
                dismiss()
            }
        }
    }
}

