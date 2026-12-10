import SwiftUI

struct WorkspaceSidebar: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Binding var selectedSection: String
    @Binding var selectedID: UInt64?
    @Binding var menuOpen: Bool
    @Binding var searchText: String
    @Binding var sidebarSearch: String
    @Binding var showingSavedViews: Bool
    @Binding var showingSettings: Bool
    @Binding var showingStatistics: Bool
    @Binding var dashboardRoute: DashboardRoute?
    @Binding var importing: Bool
    @Binding var captureRoute: CaptureRoute?
    @Binding var shareDocument: ShareDocument?
    @Binding var backupPreview: WorkspaceFileSummary?
    @ObservedObject var viewsConfig: ViewsConfigManager
    let todayTaskIDs: [UInt64]
    let green: Color

    @AppStorage("counterMode") private var defaultCounterMode = "active"
    @AppStorage("viewCounterOverrides") private var viewCounterOverridesRaw = "{}"
    @AppStorage("todayShowTodayView") private var todayShowTodayView = true

    private func effectiveCounterMode(for key: String) -> String {
        guard let data = viewCounterOverridesRaw.data(using: .utf8),
              let dict = try? JSONDecoder().decode([String: String].self, from: data),
              let mode = dict[key], mode != "default" else {
            return defaultCounterMode
        }
        return mode
    }

    private func badgeCount(for key: String, active: Int, all: Int) -> Int? {
        let mode = effectiveCounterMode(for: key)
        switch mode {
        case "none": return nil
        case "all": return all
        default: return active
        }
    }

    var body: some View {
        VStack(spacing: 0) {
        ScrollView {
            VStack(alignment: .leading, spacing: 6) {
                HStack {
                    Image(systemName: "checkmark.square.fill")
                        .foregroundStyle(green)
                        .font(.title2)
                    Text("MLoCraft").font(.title2.bold())
                    Spacer()
                    Button {
                        do { try store.reloadFromDiskIfChanged() }
                        catch { store.errorMessage = error.localizedDescription }
                    } label: {
                        Image(systemName: "arrow.clockwise")
                            .foregroundStyle(.gray)
                    }
                }
                .padding(.bottom, 16)

                HStack(spacing: 6) {
                    Image(systemName: "magnifyingglass").foregroundStyle(.gray)
                    TextField("Search", text: $sidebarSearch)
                        .textInputAutocapitalization(.never)
                        .submitLabel(.search)
                        .onSubmit {
                            selectedSection = "all"
                            searchText = sidebarSearch
                            menuOpen = false
                        }
                        .accessibilityIdentifier("sidebarSearch")
                }
                .padding(8)
                .background(Color.white.opacity(0.1), in: RoundedRectangle(cornerRadius: 5))
                .padding(.bottom, 8)

                HStack(spacing: 8) {
                    sidebarQuickTile("Inbox", icon: "tray.and.arrow.down", count: badgeCount(for: "inbox", active: store.snapshot.activeActions.filter { store.snapshot.byID[$0]?.parent == store.snapshot.inbox }.count, all: store.snapshot.inboxCount), key: "inbox")
                    sidebarQuickTile("Starred", icon: "star.fill", count: badgeCount(for: "starred", active: store.snapshot.activeActions.filter { store.snapshot.byID[$0]?.starred == true }.count, all: store.snapshot.starredCount), key: "starred")
                    if todayShowTodayView {
                        sidebarQuickTile("Today", icon: "sun.max.fill", count: badgeCount(for: "today", active: todayTaskIDs.filter { store.snapshot.activeActions.contains($0) }.count, all: todayTaskIDs.count), key: "today")
                    }
                }
                .padding(.bottom, 14)

                ForEach(viewsConfig.groups(in: store.snapshot), id: \.self) { group in
                    Text(group.uppercased()).font(.caption.bold()).foregroundStyle(.gray).padding(.top, 14)
                    ForEach(viewsConfig.items(in: group, snapshot: store.snapshot).filter { viewsConfig.isVisible($0.id) }) { item in
                        sidebarButton(item.name, icon: item.icon, count: count(for: item), key: item.id)
                    }
                }

                Text("RECENT").font(.caption.bold()).foregroundStyle(.gray).padding(.top, 14)
                sidebarButton("Completed Recently", icon: "checkmark.square", count: store.snapshot.completedCount, key: "completed")
                sidebarButton("Modified Recently", icon: "square.on.square", key: "modified")

                if !store.snapshot.contexts.isEmpty {
                    Text("CONTEXTS").font(.caption.bold()).foregroundStyle(.gray).padding(.top, 14)
                    if store.snapshot.contexts.contains(where: { $0.place != nil }) {
                        sidebarButton(String(localized: "Nearby"), icon: "location", key: "nearby")
                    }
                    ForEach(store.snapshot.contexts) { context in
                        sidebarButton(context.name, icon: "at", count: store.snapshot.count(forContext: context.id), key: "context:\(context.id)")
                    }
                }

                if !store.snapshot.flags.isEmpty {
                    Text("FLAGS").font(.caption.bold()).foregroundStyle(.gray).padding(.top, 14)
                    ForEach(store.snapshot.flags.filter { !$0.hidden }) { flag in
                        sidebarButton(flag.name, icon: "flag.fill", iconColor: flagColor(flag.color), count: store.snapshot.count(forFlag: flag.id), key: "flag:\(flag.id)")
                    }
                }

                HStack {
                    Text("DASHBOARDS").font(.caption.bold()).foregroundStyle(.gray)
                    Spacer()
                    Button {
                        menuOpen = false
                        dashboardRoute = DashboardRoute(id: 0)
                    } label: {
                        Image(systemName: "plus").foregroundStyle(.gray)
                    }
                    .accessibilityLabel("New dashboard")
                    .accessibilityIdentifier("newDashboard")
                }
                .padding(.top, 14)
                ForEach(store.snapshot.dashboards ?? []) { dashboard in
                    Button {
                        menuOpen = false
                        dashboardRoute = DashboardRoute(id: dashboard.id)
                    } label: {
                        HStack(spacing: 10) {
                            Image(systemName: "square.grid.2x2").frame(width: 20)
                            Text(dashboard.name).font(.subheadline)
                            Spacer()
                        }
                        .padding(.vertical, 9)
                        .padding(.horizontal, 8)
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("dashboard-\(dashboard.id)")
                }
            }
            .padding(16)
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(maxHeight: .infinity)
            HStack(spacing: 12) {
                Button("Edit") {
                    menuOpen = false
                    showingSavedViews = true
                }
                .foregroundStyle(.gray)
                .font(.subheadline)
                .accessibilityIdentifier("editSavedViewsButton")

                Spacer()

                Button {
                    menuOpen = false
                    selectedSection = "inbox"
                    captureRoute = CaptureRoute(reminderMode: false)
                } label: {
                    HStack(spacing: 6) {
                        Image(systemName: "tray.and.arrow.down")
                        Text("Add to Inbox")
                    }
                    .font(.caption.bold())
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .background(Color.blue, in: Capsule())
                    .foregroundStyle(.white)
                }

                Spacer()

                Menu {
                    Button("Settings", systemImage: "gearshape") {
                        menuOpen = false
                        showingSettings = true
                    }
                    Button("Statistics", systemImage: "chart.bar.xaxis") {
                        menuOpen = false
                        showingStatistics = true
                    }
                    Button("Quick capture", systemImage: "text.badge.plus") {
                        menuOpen = false
                        captureRoute = CaptureRoute(reminderMode: false)
                    }
                    Button("Add reminder", systemImage: "bell.badge") {
                        menuOpen = false
                        captureRoute = CaptureRoute(reminderMode: true)
                    }
                    Button("Import", systemImage: "square.and.arrow.down") {
                        menuOpen = false
                        importing = true
                    }
                    Button("Export", systemImage: "square.and.arrow.up") {
                        menuOpen = false
                        do { shareDocument = ShareDocument(url: try store.exportWorkspace()) }
                        catch { store.errorMessage = error.localizedDescription }
                    }
                    if store.hasBackup {
                        Button("Restore Backup", systemImage: "clock.arrow.circlepath") {
                            menuOpen = false
                            do { backupPreview = try store.backupSummary() }
                            catch { store.errorMessage = error.localizedDescription }
                        }
                    }
                } label: {
                    Image(systemName: "gearshape")
                        .foregroundStyle(.gray)
                        .font(.title3)
                }
                .accessibilityIdentifier("settingsMenuButton")
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 12)
            .background(Color(red: 0.11, green: 0.13, blue: 0.15))
        }
        .background(Color(red: 0.13, green: 0.15, blue: 0.17))
        .foregroundStyle(.white)
    }

    private func count(for item: EditViewRowItem) -> Int? {
        let snapshot = store.snapshot
        let tasks = snapshot.tasks.filter { !$0.deleted && $0.status == .active }
        let ids: [UInt64]
        if let view = item.savedView { ids = view.taskIDs }
        else {
            let days = item.id.contains("30") ? 30 : 7
            let today = Calendar.current.startOfDay(for: Date())
            let end = Calendar.current.date(byAdding: .day, value: days, to: today) ?? today
            switch item.id {
            case "all": ids = tasks.map(\.id)
            case "projects": ids = tasks.filter { $0.kind == .project }.map(\.id)
            case "goals", "active_goals": ids = tasks.filter { $0.goal != "none" }.map(\.id)
            case "review": ids = snapshot.pendingReviews ?? []
            case "active": ids = snapshot.activeActions
            case "active_context": ids = tasks.filter { !$0.contexts.isEmpty }.map(\.id)
            case "active_project": ids = snapshot.activeActions.filter { id in
                guard let parent = snapshot.byID[id]?.parent else { return false }
                return snapshot.byID[parent]?.kind != .task
            }
            case "active_flag": ids = tasks.filter { $0.flag != nil }.map(\.id)
            case "active_starred": ids = tasks.filter(\.starred).map(\.id)
            case "start_7_days", "start_30_days": ids = tasks.filter { ($0.startDate ?? .distantFuture) <= end }.map(\.id)
            case "due_7_days", "due_30_days": ids = tasks.filter { ($0.dueDate ?? .distantFuture) <= end }.map(\.id)
            case "overdue": ids = snapshot.overdueTasks.map(\.id)
            default: ids = []
            }
        }
        let active = Set(snapshot.activeActions)
        let visibleIDs = snapshot.visible(ids).map(\.id)
        return badgeCount(for: item.id, active: visibleIDs.filter(active.contains).count, all: visibleIDs.count)
    }

    private func sidebarQuickTile(_ title: String, icon: String, count: Int?, key: String) -> some View {
        Button {
            selectedSection = key
            selectedID = nil
            searchText = ""
            menuOpen = false
        } label: {
            VStack(spacing: 4) {
                Image(systemName: icon)
                    .font(.title3)
                    .foregroundStyle(selectedSection == key ? green : .white)
                Text(title)
                    .font(.caption2)
                    .lineLimit(1)
                if let count {
                    Text("\(count)")
                        .font(.caption2.bold())
                        .foregroundStyle(.secondary)
                }
            }
            .frame(maxWidth: .infinity)
            .padding(.vertical, 10)
            .background(selectedSection == key ? green.opacity(0.25) : Color.white.opacity(0.08), in: RoundedRectangle(cornerRadius: 8))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("section-\(key)")
    }

    private func sidebarButton(_ title: String, icon: String, iconColor: Color? = nil, count: Int? = nil, key: String) -> some View {
        Button {
            selectedSection = key
            selectedID = nil
            searchText = ""
            menuOpen = false
        } label: {
            HStack(spacing: 10) {
                Image(systemName: icon)
                    .frame(width: 20)
                    .foregroundStyle(iconColor ?? (selectedSection == key ? green : .white))
                Text(title)
                    .font(.subheadline)
                Spacer()
                if let count {
                    Text("\(count)")
                        .font(.caption2.bold())
                        .foregroundStyle(.secondary)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 2)
                        .background(Color.white.opacity(0.12), in: Capsule())
                }
            }
            .padding(.vertical, 9)
            .padding(.horizontal, 8)
            .background(selectedSection == key ? green.opacity(0.35) : .clear, in: RoundedRectangle(cornerRadius: 7))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier("section-\(key)")
    }
}
