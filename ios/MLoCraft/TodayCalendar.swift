import SwiftUI
import UIKit
import EventKit

// MARK: - Calendar Integration (EventKit)

struct TodayCalendarEvent: Identifiable {
    let id: String
    let title: String
    let startDate: Date
    let endDate: Date
    let isAllDay: Bool
    let calendarTitle: String
    let calendarColor: Color

    var formattedTime: String {
        if isAllDay {
            return "All Day"
        }
        let formatter = DateFormatter()
        formatter.timeStyle = .short
        return "\(formatter.string(from: startDate)) – \(formatter.string(from: endDate))"
    }
}

@MainActor
final class CalendarEventsManager: ObservableObject {
    static let shared = CalendarEventsManager()

    @Published var events: [TodayCalendarEvent] = []
    @Published var isAuthorized: Bool = false
    @Published var authorizationChecked: Bool = false
    @Published var isCollapsed: Bool = false

    private let eventStore = EKEventStore()

    init() {
        checkStatus()
    }

    func checkStatus() {
        let status = EKEventStore.authorizationStatus(for: .event)
        if #available(iOS 17.0, *) {
            self.isAuthorized = (status == .fullAccess)
        } else {
            self.isAuthorized = (status == .authorized)
        }
        self.authorizationChecked = true
        if isAuthorized {
            fetchEvents()
        }
    }

    func requestAccess() {
        if #available(iOS 17.0, *) {
            eventStore.requestFullAccessToEvents { [weak self] granted, _ in
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    self.isAuthorized = granted
                    self.authorizationChecked = true
                    if granted {
                        self.fetchEvents()
                    }
                }
            }
        } else {
            eventStore.requestAccess(to: .event) { [weak self] granted, _ in
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    self.isAuthorized = granted
                    self.authorizationChecked = true
                    if granted {
                        self.fetchEvents()
                    }
                }
            }
        }
    }

    func fetchEvents() {
        guard isAuthorized else { return }
        let cal = Calendar.current
        let start = cal.startOfDay(for: Date())
        guard let end = cal.date(byAdding: .day, value: 1, to: start) else { return }

        let predicate = eventStore.predicateForEvents(withStart: start, end: end, calendars: nil)
        let ekEvents = eventStore.events(matching: predicate)

        self.events = ekEvents.map { ek in
            let c: Color
            if let cgColor = ek.calendar.cgColor {
                c = Color(cgColor: cgColor)
            } else {
                c = Color.blue
            }
            return TodayCalendarEvent(
                id: ek.eventIdentifier ?? UUID().uuidString,
                title: ek.title ?? "Event",
                startDate: ek.startDate,
                endDate: ek.endDate,
                isAllDay: ek.isAllDay,
                calendarTitle: ek.calendar.title,
                calendarColor: c
            )
        }.sorted { $0.startDate < $1.startDate }
    }
}

struct TodayCalendarEventsView: View {
    @ObservedObject var calendarManager: CalendarEventsManager
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    var body: some View {
        Section {
            if calendarManager.isAuthorized {
                if calendarManager.events.isEmpty {
                    HStack(spacing: 10) {
                        Image(systemName: "calendar")
                            .foregroundStyle(.secondary)
                        Text("No calendar events scheduled for today")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                        Spacer()
                        Button {
                            calendarManager.fetchEvents()
                        } label: {
                            Image(systemName: "arrow.clockwise")
                                .font(.caption)
                                .foregroundStyle(green)
                        }
                        .buttonStyle(.borderless)
                        .accessibilityLabel("Refresh calendar events")
                    }
                    .padding(.vertical, 4)
                } else if !calendarManager.isCollapsed {
                    ForEach(calendarManager.events) { event in
                        HStack(spacing: 12) {
                            RoundedRectangle(cornerRadius: 2)
                                .fill(event.calendarColor)
                                .frame(width: 4, height: 32)

                            VStack(alignment: .leading, spacing: 2) {
                                Text(event.title)
                                    .font(.subheadline.weight(.medium))
                                    .lineLimit(1)
                                HStack(spacing: 4) {
                                    Text(event.formattedTime)
                                    Text("•")
                                    Text(event.calendarTitle)
                                }
                                .font(.caption)
                                .foregroundStyle(.secondary)
                            }
                            Spacer()
                        }
                        .padding(.vertical, 2)
                    }
                }
            } else {
                HStack(spacing: 12) {
                    Image(systemName: "calendar.badge.plus")
                        .font(.title2)
                        .foregroundStyle(green)
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Sync with iOS Calendar")
                            .font(.subheadline.weight(.medium))
                        Text("See schedule events alongside today's tasks")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                    Spacer()
                    Button("Connect") {
                        calendarManager.requestAccess()
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                    .tint(green)
                }
                .padding(.vertical, 4)
            }
        } header: {
            HStack {
                Label("Today's Schedule", systemImage: "calendar")
                    .font(.caption.weight(.semibold))
                Spacer()
                if calendarManager.isAuthorized && !calendarManager.events.isEmpty {
                    Text("\(calendarManager.events.count)")
                        .font(.caption2.bold())
                        .padding(.horizontal, 6)
                        .padding(.vertical, 2)
                        .background(Color.secondary.opacity(0.2), in: Capsule())

                    Button {
                        withAnimation {
                            calendarManager.isCollapsed.toggle()
                        }
                    } label: {
                        Image(systemName: calendarManager.isCollapsed ? "chevron.down" : "chevron.up")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    .buttonStyle(.borderless)
                }
            }
        }
    }
}

struct TodayWorkloadChartView: View {
    let tasks: [TaskItem]
    @ObservedObject var calendarManager: CalendarEventsManager
    @AppStorage("todayChartMaxValue") private var todayChartMaxValue: Double = 30.0
    @AppStorage("todayCountEventsInChart") private var todayCountEventsInChart: Bool = true
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    static func taskMinutes(in tasks: [TaskItem]) -> Int {
        var seen = Set<UInt64>()
        return tasks.filter { !$0.deleted && $0.status == .active && seen.insert($0.id).inserted }
            .reduce(0) { $0 + Int($1.timeRequiredMinutes ?? 0) }
    }

    static func eventMinutes(in events: [TodayCalendarEvent], today: Date = Date(), calendar: Calendar = .current) -> Int {
        let start = calendar.startOfDay(for: today)
        guard let end = calendar.date(byAdding: .day, value: 1, to: start) else { return 0 }
        return events.filter { !$0.isAllDay }.reduce(0) { total, event in
            total + max(0, Int(min(end, event.endDate).timeIntervalSince(max(start, event.startDate)) / 60))
        }
    }

    var taskMinutes: Int { Self.taskMinutes(in: tasks) }
    var eventMinutes: Int {
        guard todayCountEventsInChart && calendarManager.isAuthorized else { return 0 }
        return Self.eventMinutes(in: calendarManager.events)
    }

    var totalMinutes: Int { taskMinutes + eventMinutes }
    var maxMinutes: Int { max(1, Int(todayChartMaxValue * 60)) }
    var progressRatio: Double { min(1.0, Double(totalMinutes) / Double(maxMinutes)) }

    var workloadColor: Color {
        let ratio = Double(totalMinutes) / Double(maxMinutes)
        if ratio > 1.0 { return .red }
        if ratio >= 0.8 { return .orange }
        return green
    }

    private func formatDuration(_ minutes: Int) -> String {
        let h = minutes / 60
        let m = minutes % 60
        if h == 0 { return "\(m)m" }
        if m == 0 { return "\(h)h" }
        return "\(h)h \(m)m"
    }

    var body: some View {
        Section {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Label("Workload", systemImage: "chart.bar.fill")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.secondary)
                    Spacer()
                    Text("\(formatDuration(totalMinutes)) / \(Int(todayChartMaxValue))h")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(totalMinutes > maxMinutes ? .red : .primary)
                }

                GeometryReader { geo in
                    ZStack(alignment: .leading) {
                        Capsule()
                            .fill(Color(uiColor: .tertiarySystemFill))
                            .frame(height: 8)
                        Capsule()
                            .fill(workloadColor)
                            .frame(width: geo.size.width * CGFloat(progressRatio), height: 8)
                    }
                }
                .frame(height: 8)

                HStack(spacing: 12) {
                    HStack(spacing: 4) {
                        Circle().fill(green).frame(width: 6, height: 6)
                        Text("Tasks: \(formatDuration(taskMinutes))")
                            .font(.caption2)
                            .foregroundStyle(.secondary)
                    }
                    if todayCountEventsInChart && calendarManager.isAuthorized && eventMinutes > 0 {
                        HStack(spacing: 4) {
                            Circle().fill(Color.blue).frame(width: 6, height: 6)
                            Text("Events: \(formatDuration(eventMinutes))")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        }
                    }
                    Spacer()
                    Text("\(Int((Double(totalMinutes) / Double(maxMinutes)) * 100))%")
                        .font(.caption2.weight(.medium))
                        .foregroundStyle(.secondary)
                }
            }
            .padding(.vertical, 4)
        }
    }
}

