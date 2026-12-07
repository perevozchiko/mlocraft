import SwiftUI
import WidgetKit

struct TodayWidgetEntry: TimelineEntry {
    let date: Date
    let data: WidgetData
}

struct MLoCraftTimelineProvider: TimelineProvider {
    func placeholder(in context: Context) -> TodayWidgetEntry {
        TodayWidgetEntry(date: Date(), data: .placeholder)
    }

    func getSnapshot(in context: Context, completion: @escaping (TodayWidgetEntry) -> Void) {
        let data = WidgetDataManager.shared.loadWidgetData()
        completion(TodayWidgetEntry(date: Date(), data: data))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<TodayWidgetEntry>) -> Void) {
        let data = WidgetDataManager.shared.loadWidgetData()
        let entry = TodayWidgetEntry(date: Date(), data: data)
        let nextUpdate = Calendar.current.date(byAdding: .minute, value: 15, to: Date()) ?? Date().addingTimeInterval(900)
        let timeline = Timeline(entries: [entry], policy: .after(nextUpdate))
        completion(timeline)
    }
}

// MARK: - Widget Views

struct TodayWidgetSmallView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack {
                Image(systemName: "calendar")
                    .foregroundStyle(.green)
                    .font(.caption.bold())
                Text("Today")
                    .font(.caption.bold())
                    .foregroundStyle(.secondary)
                Spacer()
                if entry.data.overdueCount > 0 {
                    Text("\(entry.data.overdueCount)!")
                        .font(.caption2.bold())
                        .foregroundStyle(.white)
                        .padding(.horizontal, 5)
                        .padding(.vertical, 2)
                        .background(Capsule().fill(.red))
                }
            }

            Text("\(entry.data.todayCount)")
                .font(.system(size: 34, weight: .bold, design: .rounded))
                .foregroundStyle(entry.data.todayCount == 0 ? .secondary : .primary)

            Spacer()

            if let nextTask = entry.data.todayTasks.first {
                VStack(alignment: .leading, spacing: 2) {
                    Text(nextTask.title)
                        .font(.caption.weight(.medium))
                        .lineLimit(2)
                    if let firstContext = nextTask.contextNames.first {
                        Text(firstContext)
                            .font(.caption2)
                            .foregroundStyle(.green)
                    }
                }
            } else {
                Text("All tasks done")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
        .padding(12)
    }
}

struct TodayWidgetMediumView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 6) {
                Image(systemName: "calendar")
                    .foregroundStyle(.green)
                    .font(.subheadline.bold())
                Text("Today")
                    .font(.subheadline.bold())

                Text("\(entry.data.todayCount)")
                    .font(.caption.bold())
                    .foregroundStyle(.secondary)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Capsule().fill(Color(.systemGray5)))

                if entry.data.overdueCount > 0 {
                    HStack(spacing: 2) {
                        Image(systemName: "exclamationmark.circle.fill")
                            .font(.caption2)
                        Text("\(entry.data.overdueCount) overdue")
                            .font(.caption2.bold())
                    }
                    .foregroundStyle(.red)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Capsule().fill(Color.red.opacity(0.12)))
                }

                Spacer()

                Link(destination: URL(string: "mlocraft://quick-capture")!) {
                    Image(systemName: "plus.circle.fill")
                        .font(.subheadline)
                        .foregroundStyle(.green)
                }
            }

            Divider()

            if entry.data.todayTasks.isEmpty {
                VStack(spacing: 6) {
                    Spacer()
                    Image(systemName: "checkmark.circle")
                        .font(.title2)
                        .foregroundStyle(.green)
                    Text("No remaining tasks for today")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                }
                .frame(maxWidth: .infinity)
            } else {
                VStack(spacing: 6) {
                    ForEach(entry.data.todayTasks.prefix(3)) { task in
                        HStack(spacing: 8) {
                            Button(intent: CompleteTaskIntent(taskId: task.id, title: task.title)) {
                                Image(systemName: task.isCompleted ? "checkmark.circle.fill" : "circle")
                                    .foregroundStyle(task.isCompleted ? .green : .secondary)
                                    .font(.subheadline)
                            }
                            .buttonStyle(.plain)

                            Text(task.title)
                                .font(.caption.weight(.medium))
                                .strikethrough(task.isCompleted)
                                .lineLimit(1)

                            if task.starred {
                                Image(systemName: "star.fill")
                                    .font(.caption2)
                                    .foregroundStyle(.yellow)
                            }

                            Spacer()

                            if let context = task.contextNames.first {
                                Text(context)
                                    .font(.caption2)
                                    .foregroundStyle(.green)
                                    .padding(.horizontal, 4)
                                    .padding(.vertical, 1)
                                    .background(Capsule().fill(Color.green.opacity(0.1)))
                            }

                            if task.isOverdue {
                                Text("Overdue")
                                    .font(.caption2.bold())
                                    .foregroundStyle(.red)
                            }
                        }
                    }
                }
            }
        }
        .padding(12)
    }
}

struct TodayWidgetLargeView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack(spacing: 6) {
                Image(systemName: "calendar")
                    .foregroundStyle(.green)
                    .font(.headline)
                Text("Today's Agenda")
                    .font(.headline)

                Text("\(entry.data.todayCount)")
                    .font(.caption.bold())
                    .foregroundStyle(.secondary)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Capsule().fill(Color(.systemGray5)))

                Spacer()

                if entry.data.overdueCount > 0 {
                    Text("\(entry.data.overdueCount) Overdue")
                        .font(.caption2.bold())
                        .foregroundStyle(.red)
                        .padding(.horizontal, 6)
                        .padding(.vertical, 2)
                        .background(Capsule().fill(Color.red.opacity(0.12)))
                }
            }

            Divider()

            if entry.data.todayTasks.isEmpty {
                VStack(spacing: 8) {
                    Spacer()
                    Image(systemName: "checkmark.circle.fill")
                        .font(.system(size: 40))
                        .foregroundStyle(.green)
                    Text("All planned tasks completed")
                        .font(.subheadline.bold())
                    Text("Enjoy your day or capture new items")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                }
                .frame(maxWidth: .infinity)
            } else {
                VStack(spacing: 8) {
                    ForEach(entry.data.todayTasks.prefix(6)) { task in
                        HStack(spacing: 8) {
                            Button(intent: CompleteTaskIntent(taskId: task.id, title: task.title)) {
                                Image(systemName: task.isCompleted ? "checkmark.circle.fill" : "circle")
                                    .foregroundStyle(task.isCompleted ? .green : .secondary)
                                    .font(.body)
                            }
                            .buttonStyle(.plain)

                            VStack(alignment: .leading, spacing: 1) {
                                HStack(spacing: 4) {
                                    Text(task.title)
                                        .font(.subheadline.weight(.medium))
                                        .strikethrough(task.isCompleted)
                                        .lineLimit(1)
                                    if task.starred {
                                        Image(systemName: "star.fill")
                                            .font(.caption2)
                                            .foregroundStyle(.yellow)
                                    }
                                }
                                if !task.notes.isEmpty {
                                    Text(task.notes)
                                        .font(.caption2)
                                        .foregroundStyle(.secondary)
                                        .lineLimit(1)
                                }
                            }

                            Spacer()

                            if let context = task.contextNames.first {
                                Text(context)
                                    .font(.caption2)
                                    .foregroundStyle(.green)
                                    .padding(.horizontal, 4)
                                    .padding(.vertical, 1)
                                    .background(Capsule().fill(Color.green.opacity(0.1)))
                            }

                            if task.isOverdue {
                                Text("Overdue")
                                    .font(.caption2.bold())
                                    .foregroundStyle(.red)
                            }
                        }
                    }
                }
            }
            Spacer()
        }
        .padding(14)
    }
}

// MARK: - Lock Screen Accessories

struct AccessoryCircularView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        Gauge(value: Double(entry.data.todayCount), in: 0...max(Double(entry.data.todayCount), 10)) {
            Image(systemName: "calendar")
        } currentValueLabel: {
            Text("\(entry.data.todayCount)")
                .font(.headline)
        }
        .gaugeStyle(.accessoryCircular)
    }
}

struct AccessoryRectangularView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 1) {
            HStack(spacing: 4) {
                Image(systemName: "calendar")
                    .font(.caption2)
                Text("MLoCraft • Today (\(entry.data.todayCount))")
                    .font(.caption2.bold())
            }
            if let first = entry.data.todayTasks.first {
                Text(first.title)
                    .font(.caption.weight(.medium))
                    .lineLimit(1)
                if let ctx = first.contextNames.first {
                    Text(ctx)
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }
            } else {
                Text("All tasks completed")
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }
}

struct AccessoryInlineView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        Text("MLoCraft: \(entry.data.todayCount) due today")
    }
}

// MARK: - Inbox Widget

struct InboxWidgetMediumView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(spacing: 6) {
                Image(systemName: "tray")
                    .foregroundStyle(.blue)
                    .font(.subheadline.bold())
                Text("Inbox")
                    .font(.subheadline.bold())

                Text("\(entry.data.inboxCount)")
                    .font(.caption.bold())
                    .foregroundStyle(.secondary)
                    .padding(.horizontal, 6)
                    .padding(.vertical, 2)
                    .background(Capsule().fill(Color(.systemGray5)))

                Spacer()

                Link(destination: URL(string: "mlocraft://quick-capture?inbox=true")!) {
                    Image(systemName: "plus.circle.fill")
                        .font(.subheadline)
                        .foregroundStyle(.blue)
                }
            }

            Divider()

            if entry.data.inboxTasks.isEmpty {
                VStack(spacing: 6) {
                    Spacer()
                    Image(systemName: "tray.fill")
                        .font(.title2)
                        .foregroundStyle(.secondary)
                    Text("Inbox is empty")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Spacer()
                }
                .frame(maxWidth: .infinity)
            } else {
                VStack(spacing: 6) {
                    ForEach(entry.data.inboxTasks.prefix(3)) { task in
                        HStack(spacing: 8) {
                            Button(intent: CompleteTaskIntent(taskId: task.id, title: task.title)) {
                                Image(systemName: task.isCompleted ? "checkmark.circle.fill" : "circle")
                                    .foregroundStyle(task.isCompleted ? .blue : .secondary)
                                    .font(.subheadline)
                            }
                            .buttonStyle(.plain)

                            Text(task.title)
                                .font(.caption.weight(.medium))
                                .lineLimit(1)

                            Spacer()

                            if task.starred {
                                Image(systemName: "star.fill")
                                    .font(.caption2)
                                    .foregroundStyle(.yellow)
                            }
                        }
                    }
                }
            }
        }
        .padding(12)
    }
}

// MARK: - Quick Actions Widget (IMG_0233.PNG)

struct QuickActionsWidgetView: View {
    let entry: TodayWidgetEntry

    var body: some View {
        HStack(spacing: 16) {
            Link(destination: URL(string: "mlocraft://quick-capture?inbox=true")!) {
                VStack(spacing: 8) {
                    ZStack {
                        Circle()
                            .stroke(Color.green, lineWidth: 2)
                            .frame(width: 54, height: 54)
                        Image(systemName: "plus")
                            .font(.title2.bold())
                            .foregroundStyle(.green)
                    }
                    Text("Add to\nInbox")
                        .font(.caption.bold())
                        .multilineTextAlignment(.center)
                        .foregroundStyle(.primary)
                }
            }
            .frame(maxWidth: .infinity)

            Link(destination: URL(string: "mlocraft://quick-capture?reminder=true")!) {
                VStack(spacing: 8) {
                    ZStack {
                        Circle()
                            .stroke(Color.green, lineWidth: 2)
                            .frame(width: 54, height: 54)
                        Image(systemName: "bell.badge")
                            .font(.title3.bold())
                            .foregroundStyle(.green)
                    }
                    Text("Add\nreminder")
                        .font(.caption.bold())
                        .multilineTextAlignment(.center)
                        .foregroundStyle(.primary)
                }
            }
            .frame(maxWidth: .infinity)

            Link(destination: URL(string: "mlocraft://inbox")!) {
                VStack(spacing: 8) {
                    ZStack {
                        Circle()
                            .stroke(Color.green, lineWidth: 2)
                            .frame(width: 54, height: 54)
                        Image(systemName: "square.stack.3d.up")
                            .font(.title3.bold())
                            .foregroundStyle(.green)
                    }
                    Text("Open Inbox\nview")
                        .font(.caption.bold())
                        .multilineTextAlignment(.center)
                        .foregroundStyle(.primary)
                }
            }
            .frame(maxWidth: .infinity)
        }
        .padding(12)
    }
}

// MARK: - Entry Views

struct TodayWidgetEntryView: View {
    @Environment(\.widgetFamily) var family
    let entry: TodayWidgetEntry

    var body: some View {
        switch family {
        case .systemSmall:
            TodayWidgetSmallView(entry: entry)
        case .systemMedium:
            TodayWidgetMediumView(entry: entry)
        case .systemLarge:
            TodayWidgetLargeView(entry: entry)
        case .accessoryCircular:
            AccessoryCircularView(entry: entry)
        case .accessoryRectangular:
            AccessoryRectangularView(entry: entry)
        case .accessoryInline:
            AccessoryInlineView(entry: entry)
        default:
            TodayWidgetMediumView(entry: entry)
        }
    }
}

struct InboxWidgetEntryView: View {
    @Environment(\.widgetFamily) var family
    let entry: TodayWidgetEntry

    var body: some View {
        switch family {
        case .systemSmall:
            VStack(alignment: .leading, spacing: 6) {
                HStack {
                    Image(systemName: "tray")
                        .foregroundStyle(.blue)
                        .font(.caption.bold())
                    Text("Inbox")
                        .font(.caption.bold())
                        .foregroundStyle(.secondary)
                }
                Text("\(entry.data.inboxCount)")
                    .font(.system(size: 34, weight: .bold, design: .rounded))
                Spacer()
                if let next = entry.data.inboxTasks.first {
                    Text(next.title)
                        .font(.caption.weight(.medium))
                        .lineLimit(2)
                }
            }
            .padding(12)
        default:
            InboxWidgetMediumView(entry: entry)
        }
    }
}

// MARK: - Widget Configurations

struct MLoCraftTodayWidget: Widget {
    let kind: String = "org.mlocraft.ios.widget.today"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: MLoCraftTimelineProvider()) { entry in
            TodayWidgetEntryView(entry: entry)
                .containerBackground(Color(.systemBackground), for: .widget)
        }
        .configurationDisplayName("Today Tasks")
        .description("View and complete your today tasks and next actions.")
        .supportedFamilies([
            .systemSmall,
            .systemMedium,
            .systemLarge,
            .accessoryCircular,
            .accessoryRectangular,
            .accessoryInline
        ])
    }
}

struct MLoCraftInboxWidget: Widget {
    let kind: String = "org.mlocraft.ios.widget.inbox"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: MLoCraftTimelineProvider()) { entry in
            InboxWidgetEntryView(entry: entry)
                .containerBackground(Color(.systemBackground), for: .widget)
        }
        .configurationDisplayName("Inbox")
        .description("Quick access to unprocessed tasks.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}

struct MLoCraftQuickActionsWidget: Widget {
    let kind: String = "org.mlocraft.ios.widget.quick-actions"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: MLoCraftTimelineProvider()) { entry in
            QuickActionsWidgetView(entry: entry)
                .containerBackground(Color(.systemBackground), for: .widget)
        }
        .configurationDisplayName("Quick Actions")
        .description("Quickly capture tasks and reminders from your Home Screen.")
        .supportedFamilies([.systemMedium])
    }
}
