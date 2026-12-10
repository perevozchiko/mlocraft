import EventKit
import SwiftUI

/// Reads the reminders that are not completed. It changes nothing in Reminders.
@MainActor
final class RemindersReader: ObservableObject {
    struct List: Identifiable, Equatable {
        let id: String
        let name: String
        let reminders: [ImportedReminder]
    }

    enum State: Equatable {
        case idle, loading, denied
        case loaded([List])
        case failed(String)
    }

    @Published private(set) var state = State.idle
    private let eventStore = EKEventStore()

    func load() async {
        state = .loading
        do {
            guard try await eventStore.requestFullAccessToReminders() else {
                state = .denied
                return
            }
        } catch {
            state = .failed(error.localizedDescription)
            return
        }
        let predicate = eventStore.predicateForIncompleteReminders(withDueDateStarting: nil, ending: nil, calendars: nil)
        let found: [(list: String, reminder: ImportedReminder)] = await withCheckedContinuation { continuation in
            eventStore.fetchReminders(matching: predicate) { reminders in
                continuation.resume(returning: (reminders ?? []).compactMap { reminder in
                    guard let calendar = reminder.calendar else { return nil }
                    return (calendar.calendarIdentifier, ImportedReminder(reminder))
                })
            }
        }
        state = .loaded(eventStore.calendars(for: .reminder).map { calendar in
            List(id: calendar.calendarIdentifier, name: calendar.title,
                 reminders: found.filter { $0.list == calendar.calendarIdentifier }.map(\.reminder))
        }.filter { !$0.reminders.isEmpty })
    }
}

extension ImportedReminder {
    init(_ reminder: EKReminder) {
        let due = reminder.dueDateComponents
        self.init(
            id: reminder.calendarItemIdentifier,
            title: reminder.title ?? "",
            notes: reminder.notes ?? "",
            due: due.flatMap { ($0.calendar ?? .current).date(from: $0) },
            dueHasTime: due?.hour != nil,
            alarm: reminder.alarms?.compactMap(\.absoluteDate).min()
        )
    }
}

struct RemindersImportView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @StateObject private var reader = RemindersReader()
    /// The reminders that were imported before, so that they are not added twice.
    @AppStorage("importedReminderIDs") private var importedIDs = ""
    @State private var excludedLists: Set<String> = []
    @State private var importedCount: Int?

    private var known: Set<String> { Set(importedIDs.split(separator: "\n").map(String.init)) }

    private func new(_ list: RemindersReader.List) -> [ImportedReminder] {
        let known = known
        return list.reminders.filter { !known.contains($0.id) }
    }

    var body: some View {
        Form {
            switch reader.state {
            case .idle:
                Section {
                    Button("Show reminders") { Task { await reader.load() } }
                        .accessibilityIdentifier("loadReminders")
                } footer: {
                    Text("Copies reminders that are not completed to the Inbox. Nothing changes in Reminders.")
                }
            case .loading:
                ProgressView()
            case .denied:
                Section {
                    Link("Open Settings", destination: URL(string: UIApplication.openSettingsURLString)!)
                } footer: {
                    Text("MLoCraft has no access to Reminders.")
                }
            case .failed(let message):
                Text(message)
            case .loaded(let lists):
                loaded(lists)
            }
        }
        .navigationTitle("Import from Reminders")
        .navigationBarTitleDisplayMode(.inline)
    }

    @ViewBuilder private func loaded(_ lists: [RemindersReader.List]) -> some View {
        let chosen = lists.filter { !excludedLists.contains($0.id) }.flatMap(new)
        Section {
            if lists.isEmpty { Text("No reminders") }
            ForEach(lists) { list in
                Toggle(isOn: Binding(
                    get: { !excludedLists.contains(list.id) },
                    set: { if $0 { excludedLists.remove(list.id) } else { excludedLists.insert(list.id) } }
                )) {
                    LabeledContent(list.name, value: "\(new(list).count)")
                }
            }
        } footer: {
            if let importedCount {
                Text("Imported: \(importedCount)")
            } else {
                Text("The number of reminders that were not imported yet.")
            }
        }
        Section {
            Button("Import") {
                let added = store.importReminders(chosen)
                importedIDs = known.union(added).sorted().joined(separator: "\n")
                importedCount = added.count
            }
            .disabled(chosen.isEmpty)
            .accessibilityIdentifier("importReminders")
        }
    }
}
