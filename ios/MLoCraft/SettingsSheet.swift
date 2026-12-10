import SwiftUI
import UIKit

struct SettingsSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    @Environment(\.dismiss) private var dismiss
    @ObservedObject private var security = SecurityManager.shared

    @Binding var exportDocument: ShareDocument?
    @Binding var importing: Bool
    @Binding var backupPreview: WorkspaceFileSummary?

    @AppStorage("appLanguage") private var appLanguage = "system"
    @AppStorage("moveContextPolicy") private var moveContextPolicy = "ask"
    @AppStorage("snoozeDurationMinutes") private var snoozeDurationMinutes = 15
    @AppStorage("todayIncludesDueToday") private var todayIncludesDueToday = true
    @AppStorage("todayIncludesStartedToday") private var todayIncludesStartedToday = true
    @AppStorage("todayIncludesFlagged") private var todayIncludesFlagged = true
    @AppStorage("todayIncludesOverdue") private var todayIncludesOverdue = true
    @AppStorage("counterMode") private var counterMode = "active"
    @AppStorage("compactDensity") private var compactDensity = false
    @AppStorage("showTaskProgress") private var showTaskProgress = true

    @State private var cleanupMessage: String?
    @State private var showingCleanupAlert = false
    @State private var showingArchiveCriteria = false
    @State private var confirmingEmptyTrash = false
    @State private var showingStatisticsSheet = false

    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    var body: some View {
        NavigationStack {
            List {
                Section {
                    Toggle(isOn: $security.isBiometricsEnabled) {
                        Label {
                            Text("Require \(security.biometryName)")
                        } icon: {
                            Image(systemName: security.biometrySymbol)
                                .foregroundStyle(green)
                        }
                    }
                } header: {
                    Text("Security & Privacy")
                } footer: {
                    Text("Lock MLoCraft with \(security.biometryName) when leaving the application.")
                }

                Section("GENERAL") {
                    NavigationLink {
                        List {
                            Button { appLanguage = "system" } label: {
                                HStack {
                                    Text("System Default")
                                    Spacer()
                                    if appLanguage == "system" { Image(systemName: "checkmark") }
                                }
                            }
                            Button { appLanguage = "en" } label: {
                                HStack {
                                    Text("English")
                                    Spacer()
                                    if appLanguage == "en" { Image(systemName: "checkmark") }
                                }
                            }
                            Button { appLanguage = "ru" } label: {
                                HStack {
                                    Text("Русский")
                                    Spacer()
                                    if appLanguage == "ru" { Image(systemName: "checkmark") }
                                }
                            }
                        }
                        .navigationTitle("Language")
                    } label: {
                        LabeledContent("Language", value: languageTitle(appLanguage))
                    }

                    NavigationLink {
                        List {
                            Button { moveContextPolicy = "ask" } label: {
                                HStack {
                                    Text("Always ask")
                                    Spacer()
                                    if moveContextPolicy == "ask" { Image(systemName: "checkmark") }
                                }
                            }
                            Button { moveContextPolicy = "keep" } label: {
                                HStack {
                                    Text("Keep unchanged")
                                    Spacer()
                                    if moveContextPolicy == "keep" { Image(systemName: "checkmark") }
                                }
                            }
                            Button { moveContextPolicy = "copy" } label: {
                                HStack {
                                    Text("Copy to destination")
                                    Spacer()
                                    if moveContextPolicy == "copy" { Image(systemName: "checkmark") }
                                }
                            }
                            Button { moveContextPolicy = "move" } label: {
                                HStack {
                                    Text("Move to destination")
                                    Spacer()
                                    if moveContextPolicy == "move" { Image(systemName: "checkmark") }
                                }
                            }
                        }
                        .navigationTitle("Contexts on Move")
                    } label: {
                        LabeledContent("Contexts on move", value: movePolicyTitle(moveContextPolicy))
                    }

                    NavigationLink {
                        List {
                            ForEach([5, 10, 15, 30, 60, 1440], id: \.self) { mins in
                                Button { snoozeDurationMinutes = mins } label: {
                                    HStack {
                                        Text(snoozeTitle(mins))
                                        Spacer()
                                        if snoozeDurationMinutes == mins { Image(systemName: "checkmark") }
                                    }
                                }
                            }
                        }
                        .navigationTitle("Snooze Duration")
                    } label: {
                        LabeledContent("Default snooze", value: snoozeTitle(snoozeDurationMinutes))
                    }
                }

                Section("SYSTEM & WIDGETS") {
                    NavigationLink {
                        SyncSettingsView()
                    } label: {
                        Label("Synchronization", systemImage: "arrow.triangle.2.circlepath")
                    }

                    NavigationLink {
                        Touch3DSettingsView()
                    } label: {
                        Label("3D Touch", systemImage: "hand.tap")
                    }

                    NavigationLink {
                        WidgetSettingsView()
                    } label: {
                        Label("Widget", systemImage: "square.dashed.inset.filled")
                    }

                    NavigationLink {
                        SiriShortcutsSettingsView()
                    } label: {
                        Label("Siri & Shortcuts", systemImage: "mic.fill")
                    }
                }

                Section("VIEWS & APPEARANCE") {
                    NavigationLink {
                        TodayViewSettingsView()
                    } label: {
                        Text("Today view setup")
                    }

                    NavigationLink {
                        ViewCountersSettingsView()
                    } label: {
                        LabeledContent("Badge counters", value: counterMode == "active" ? "Active actions" : "All uncompleted")
                    }

                    NavigationLink {
                        ListAppearanceSettingsView()
                    } label: {
                        Text("List appearance")
                    }

                    NavigationLink {
                        PlacesView()
                    } label: {
                        Text("Places")
                    }
                    .accessibilityIdentifier("placesLink")

                    NavigationLink {
                        FormattingRulesView()
                    } label: {
                        Text("Formatting rules")
                    }
                    .accessibilityIdentifier("formattingRulesLink")

                    NavigationLink {
                        AutomationsView()
                    } label: {
                        Text("Automations")
                    }
                    .accessibilityIdentifier("automationsLink")
                }

                Section("DATA & MAINTENANCE") {
                    NavigationLink {
                        RemindersImportView()
                    } label: {
                        Label("Import from Reminders", systemImage: "checklist")
                    }
                    .accessibilityIdentifier("importRemindersLink")

                    Button {
                        showingStatisticsSheet = true
                    } label: {
                        HStack {
                            Label("Statistics", systemImage: "chart.bar.xaxis")
                            Spacer()
                            Image(systemName: "chevron.right")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(.tertiary)
                        }
                    }
                    .foregroundStyle(.primary)

                    NavigationLink {
                        List {
                            Section {
                                Button("Archive Completed Tasks") {
                                    showingArchiveCriteria = true
                                }
                                .foregroundStyle(.blue)

                                Button("Empty Trash", role: .destructive) {
                                    confirmingEmptyTrash = true
                                }
                            } footer: {
                                Text("Archiving removes completed tasks permanently from active workspace. Emptying trash permanently deletes items in the trash.")
                            }
                        }
                        .navigationTitle("Archive & Cleanup")
                        .sheet(isPresented: $showingArchiveCriteria) {
                            ArchiveCriteriaSheet(store: store) { count in
                                cleanupMessage = "Archived \(count) workspace records."
                                showingCleanupAlert = true
                            }
                        }
                        .confirmationDialog("Empty trash?", isPresented: $confirmingEmptyTrash, titleVisibility: .visible) {
                            Button("Empty Trash", role: .destructive) {
                                let count = store.emptyTrash()
                                cleanupMessage = "Permanently deleted \(count) trashed tasks."
                                showingCleanupAlert = true
                            }
                        }
                    } label: {
                        Text("Archive & Cleanup")
                    }

                    Button("Export Workspace JSON") {
                        dismiss()
                        do {
                            let url = try store.exportWorkspace()
                            exportDocument = ShareDocument(url: url)
                        } catch {
                            store.errorMessage = error.localizedDescription
                        }
                    }

                    Button("Import Workspace JSON") {
                        dismiss()
                        importing = true
                    }

                    if store.hasBackup {
                        Button("Restore from Backup") {
                            dismiss()
                            do {
                                backupPreview = try store.backupSummary()
                            } catch {
                                store.errorMessage = error.localizedDescription
                            }
                        }
                    }
                }
            }
            .navigationTitle("Settings")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button("Done") { dismiss() }
                }
            }
            .alert("Cleanup Complete", isPresented: $showingCleanupAlert) {
                Button("OK") { showingCleanupAlert = false }
            } message: {
                if let cleanupMessage {
                    Text(cleanupMessage)
                }
            }
            .sheet(isPresented: $showingStatisticsSheet) {
                WorkspaceStatisticsSheet(store: store)
            }
        }
    }

    private func languageTitle(_ code: String) -> String {
        switch code {
        case "en": "English"
        case "ru": "Русский"
        default: "System Default"
        }
    }

    private func movePolicyTitle(_ code: String) -> String {
        switch code {
        case "keep": "Keep unchanged"
        case "copy": "Copy to destination"
        case "move": "Move to destination"
        default: "Always ask"
        }
    }

    private func snoozeTitle(_ minutes: Int) -> String {
        switch minutes {
        case 60: "1 hour"
        case 1440: "1 day"
        default: "\(minutes) minutes"
        }
    }
}

struct SyncSettingsView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @State private var serverAddress = ""
    @State private var username = ""
    @State private var password = ""
    @State private var createAccount = false
    @State private var confirmingDiscard = false

    var body: some View {
        Form {
            Section("STATUS") {
                LabeledContent("Connection", value: store.syncStatus)
                LabeledContent("Pending changes", value: "\(store.syncPendingCount)")
                if let date = store.syncLastRun {
                    LabeledContent("Last synchronized", value: date.formatted(date: .abbreviated, time: .shortened))
                }
                if store.syncConnected {
                    LabeledContent("Server", value: store.syncServerAddress)
                    Button("Sync now") { Task { await store.syncNow() } }
                        .disabled(store.syncIsRunning)
                        .accessibilityIdentifier("syncNowButton")
                    Button("Disconnect", role: .destructive) { store.disconnectSync() }
                }
            }
            if !store.syncRejectedChanges.isEmpty {
                Section {
                    ForEach(store.syncRejectedChanges) { change in
                        VStack(alignment: .leading, spacing: 2) {
                            Text(change.title ?? change.subjectLabel)
                            Text("\(change.subjectLabel) · \(change.actionLabel)")
                                .font(.footnote)
                                .foregroundStyle(.secondary)
                        }
                    }
                    Button("Use the server's version", role: .destructive) { confirmingDiscard = true }
                        .disabled(store.syncIsRunning)
                        .accessibilityIdentifier("discardRejectedChanges")
                        .confirmationDialog("Use the server's version?", isPresented: $confirmingDiscard, titleVisibility: .visible) {
                            Button("Use the server's version", role: .destructive) {
                                Task { await store.discardRejectedChanges() }
                            }
                        } message: {
                            Text("The changes in this list will be undone on this device.")
                        }
                } header: {
                    Text("NOT ACCEPTED BY THE SERVER")
                } footer: {
                    Text("These changes are only on this device. They are sent again at every synchronization.")
                }
            }
            if !store.syncConnected {
                Section {
                    TextField("Server URL", text: $serverAddress)
                        .textInputAutocapitalization(.never)
                        .keyboardType(.URL)
                        .autocorrectionDisabled()
                    TextField("Username", text: $username)
                        .textInputAutocapitalization(.never)
                        .autocorrectionDisabled()
                    SecureField("Password", text: $password)
                    Toggle("Create new account", isOn: $createAccount)
                    Button(createAccount ? "Create account and connect" : "Sign in and connect") {
                        Task {
                            await store.connectSync(serverAddress: serverAddress, username: username,
                                                    password: password, register: createAccount)
                            password = ""
                        }
                    }
                    .disabled(store.syncIsRunning || username.isEmpty || password.isEmpty)
                    .accessibilityIdentifier("syncConnectButton")
                } header: {
                    Text("ACCOUNT")
                } footer: {
                    Text("A new account uploads this device's workspace. Signing in to an existing account joins its workspace when this device is empty.")
                }
            }
            if store.syncConnected {
                Section("DEVICES") {
                    ForEach(store.syncDevices) { device in
                        LabeledContent(device.device_name, value: device.revoked ? "Revoked" : "Active")
                    }
                }
            }
        }
        .navigationTitle("Synchronization")
        .onAppear {
            if store.syncConnected { serverAddress = store.syncServerAddress }
            Task { await store.loadSyncDevices() }
        }
    }
}

struct Touch3DSettingsView: View {
    @State private var isEditing = false
    @State private var shortcuts = HomeQuickAction.savedOrder

    var body: some View {
        List {
            Section {
                ForEach(shortcuts) { shortcut in
                    VStack(alignment: .leading, spacing: 3) {
                        Text(shortcut.title).font(.body)
                        Text(shortcut == .openInbox ? "Open \"Inbox\" view in profile \"My Tasks\"" :
                             shortcut == .addReminder ? "Add reminder to profile \"My Tasks\"" :
                             "Add task to profile \"My Tasks\"")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                    }
                    .padding(.vertical, 2)
                }
                .onMove { source, destination in
                    shortcuts.move(fromOffsets: source, toOffset: destination)
                    UserDefaults.standard.set(shortcuts.map(\.rawValue).joined(separator: ","), forKey: "homeQuickActionOrder")
                    HomeQuickAction.installShortcuts()
                }
            } footer: {
                Text("To access these quick actions force touch MLO app icon on the iPhone Home screen. Only top 4 actions will be displayed.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .padding(.top, 4)
            }
        }
        .navigationTitle("3D Touch")
        .navigationBarTitleDisplayMode(.inline)
        .environment(\.editMode, .constant(isEditing ? .active : .inactive))
        .toolbar {
            ToolbarItem(placement: .topBarTrailing) {
                Button(isEditing ? "Done" : "Edit") {
                    isEditing.toggle()
                }
                .foregroundStyle(Color(red: 0.35, green: 0.64, blue: 0.15))
            }
        }
    }
}

struct WidgetSettingsView: View {
    @EnvironmentObject private var store: WorkspaceStore
    @State private var selectedPreviewTab = 0
    @State private var refreshedToast = false

    var body: some View {
        List {
            Section {
                HStack(spacing: 20) {
                    VStack(spacing: 8) {
                        ZStack {
                            Circle()
                                .stroke(Color(red: 0.35, green: 0.64, blue: 0.15), lineWidth: 2)
                                .frame(width: 58, height: 58)
                            Image(systemName: "plus")
                                .font(.title2.bold())
                                .foregroundStyle(Color(red: 0.35, green: 0.64, blue: 0.15))
                        }
                        Text("Add to\nInbox")
                            .font(.caption.bold())
                            .multilineTextAlignment(.center)
                    }
                    .frame(maxWidth: .infinity)

                    VStack(spacing: 8) {
                        ZStack {
                            Circle()
                                .stroke(Color(red: 0.35, green: 0.64, blue: 0.15), lineWidth: 2)
                                .frame(width: 58, height: 58)
                            Image(systemName: "bell.badge")
                                .font(.title3.bold())
                                .foregroundStyle(Color(red: 0.35, green: 0.64, blue: 0.15))
                        }
                        Text("Add\nreminder")
                            .font(.caption.bold())
                            .multilineTextAlignment(.center)
                    }
                    .frame(maxWidth: .infinity)

                    VStack(spacing: 8) {
                        ZStack {
                            Circle()
                                .stroke(Color(red: 0.35, green: 0.64, blue: 0.15), lineWidth: 2)
                                .frame(width: 58, height: 58)
                            Image(systemName: "square.stack.3d.up")
                                .font(.title3.bold())
                                .foregroundStyle(Color(red: 0.35, green: 0.64, blue: 0.15))
                        }
                        Text("Open Inbox\nview")
                            .font(.caption.bold())
                            .multilineTextAlignment(.center)
                    }
                    .frame(maxWidth: .infinity)
                }
                .padding(.vertical, 8)
            } footer: {
                Text("Press the MLO icon on the Home screen to access these actions. The top 4 actions will be displayed.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            Section("LIVE WIDGET PREVIEW") {
                Picker("Preview", selection: $selectedPreviewTab) {
                    Text("Today").tag(0)
                    Text("Inbox").tag(1)
                    Text("Quick Actions").tag(2)
                }
                .pickerStyle(.segmented)

                VStack {
                    let entry = TodayWidgetEntry(date: Date(), data: WidgetDataManager.shared.loadWidgetData())
                    if selectedPreviewTab == 0 {
                        TodayWidgetMediumView(entry: entry)
                    } else if selectedPreviewTab == 1 {
                        InboxWidgetMediumView(entry: entry)
                    } else {
                        QuickActionsWidgetView(entry: entry)
                    }
                }
                .padding(8)
                .background(Color(.secondarySystemGroupedBackground))
                .clipShape(RoundedRectangle(cornerRadius: 16))
            }

            Section("ACTIONS") {
                Button("Update Widget Timelines Now") {
                    WidgetDataManager.shared.update(from: store.snapshot)
                    refreshedToast = true
                }
                .foregroundStyle(Color(red: 0.35, green: 0.64, blue: 0.15))
            }
        }
        .navigationTitle("Widget")
        .navigationBarTitleDisplayMode(.inline)
        .alert("Widgets Updated", isPresented: $refreshedToast) {
            Button("OK") { refreshedToast = false }
        } message: {
            Text("Latest task counts and actions were refreshed for Home Screen and Lock Screen widgets.")
        }
    }
}

struct SiriShortcutsSettingsView: View {
    var body: some View {
        List {
            Section("VOICE PHRASES") {
                Label("Hey Siri, Add task in MLoCraft", systemImage: "mic.fill")
                Label("Hey Siri, Open inbox in MLoCraft", systemImage: "mic.fill")
                Label("Hey Siri, Show today in MLoCraft", systemImage: "mic.fill")
                Label("Hey Siri, Quick capture in MLoCraft", systemImage: "bolt.fill")
            }

            Section("APP INTENTS & SHORTCUTS") {
                Text("MLoCraft integrates with iOS Shortcuts and Siri. You can create custom automated workflows, add tasks from other apps via Share Sheet, or trigger Quick Capture with the Action Button on iPhone 15 Pro, 16, and 17.")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }
        }
        .navigationTitle("Siri & Shortcuts")
    }
}

// MARK: - List Appearance Settings with Live Preview (IMG_0231)

struct ListAppearanceSettingsView: View {
    @AppStorage("taskTitleMaxLines") private var taskTitleMaxLines = 2
    @AppStorage("notePreviewLines") private var notePreviewLines = 1
    @AppStorage("propertiesLineMode") private var propertiesLineMode = "both"
    @AppStorage("projectProgressStyle") private var projectProgressStyle = "bar"
    @AppStorage("compactDensity") private var compactDensity = false
    @AppStorage("showTaskProgress") private var showTaskProgress = true

    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    var body: some View {
        Form {
            Section {
                VStack(alignment: .leading, spacing: 6) {
                    HStack(alignment: .top, spacing: 8) {
                        Image(systemName: "square")
                            .font(.title3)
                            .foregroundStyle(.secondary)
                            .frame(width: 24, height: 24)

                        VStack(alignment: .leading, spacing: 4) {
                            Text("Sample Project: Quarterly Roadmap & Strategy")
                                .font(.system(size: compactDensity ? 14 : 16, weight: .medium))
                                .lineLimit(taskTitleMaxLines)
                                .foregroundStyle(.primary)

                            if notePreviewLines > 0 {
                                Text("Consolidate team requests, review cloud infrastructure estimates, and prepare slide deck for executive committee.")
                                    .font(.caption)
                                    .foregroundStyle(.secondary)
                                    .lineLimit(notePreviewLines)
                            }

                            if propertiesLineMode != "none" {
                                HStack(spacing: 8) {
                                    if propertiesLineMode == "both" || propertiesLineMode == "contexts" {
                                        Text("@Office  @Strategy")
                                            .font(.caption2.weight(.medium))
                                            .foregroundStyle(Color.blue)
                                    }
                                    if propertiesLineMode == "both" || propertiesLineMode == "date" {
                                        Text("Due Today, 18:00")
                                            .font(.caption2)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                            }

                            if showTaskProgress && projectProgressStyle != "none" {
                                switch projectProgressStyle {
                                case "pie":
                                    HStack(spacing: 6) {
                                        ZStack {
                                            Circle()
                                                .stroke(Color.secondary.opacity(0.3), lineWidth: 2)
                                            Circle()
                                                .trim(from: 0, to: 0.65)
                                                .stroke(green, lineWidth: 2)
                                                .rotationEffect(.degrees(-90))
                                        }
                                        .frame(width: 14, height: 14)
                                        Text("65%").font(.caption2).foregroundStyle(.secondary)
                                    }
                                case "percent":
                                    Text("65% completed")
                                        .font(.caption2.bold())
                                        .foregroundStyle(green)
                                default:
                                    ProgressView(value: 0.65)
                                        .tint(green)
                                }
                            }
                        }

                        Spacer()

                        Image(systemName: "flag.fill")
                            .foregroundStyle(.orange)
                        Image(systemName: "star.fill")
                            .foregroundStyle(.yellow)
                    }
                    .padding(10)
                    .background(Color(uiColor: .secondarySystemGroupedBackground))
                    .clipShape(RoundedRectangle(cornerRadius: 10))
                }
            } header: {
                Text("LIVE TASK PREVIEW")
            } footer: {
                Text("This preview reflects how task rows in the outline will appear based on the settings below.")
            }

            Section("TITLE & NOTES") {
                Picker("Title max lines", selection: $taskTitleMaxLines) {
                    Text("1 line").tag(1)
                    Text("2 lines").tag(2)
                    Text("3 lines").tag(3)
                }

                Picker("Notes preview lines", selection: $notePreviewLines) {
                    Text("None").tag(0)
                    Text("1 line").tag(1)
                    Text("2 lines").tag(2)
                    Text("3 lines").tag(3)
                }
            }

            Section("PROPERTIES & DATES") {
                Picker("Properties line", selection: $propertiesLineMode) {
                    Text("Date & Contexts").tag("both")
                    Text("Date only").tag("date")
                    Text("Contexts only").tag("contexts")
                    Text("None").tag("none")
                }
            }

            Section("PROJECT PROGRESS") {
                Toggle("Show project progress", isOn: $showTaskProgress)
                if showTaskProgress {
                    Picker("Progress indicator style", selection: $projectProgressStyle) {
                        Text("Bar").tag("bar")
                        Text("Pie chart").tag("pie")
                        Text("Percent text").tag("percent")
                    }
                }
            }

            Section("ROW DENSITY") {
                Toggle("Compact row density", isOn: $compactDensity)
            }
        }
        .navigationTitle("List Appearance")
        .navigationBarTitleDisplayMode(.inline)
    }
}

// MARK: - Per-View Counter Settings (IMG_0241)

struct ViewCountersSettingsView: View {
    @AppStorage("counterMode") private var defaultCounterMode = "active"
    @AppStorage("viewCounterOverrides") private var viewCounterOverridesRaw = "{}"

    private var overrides: [String: String] {
        get {
            guard let data = viewCounterOverridesRaw.data(using: .utf8),
                  let dict = try? JSONDecoder().decode([String: String].self, from: data) else {
                return [:]
            }
            return dict
        }
        nonmutating set {
            if let data = try? JSONEncoder().encode(newValue),
               let str = String(data: data, encoding: .utf8) {
                viewCounterOverridesRaw = str
            }
        }
    }

    private let views: [(id: String, name: String)] = [
        ("inbox", "Inbox"),
        ("today", "Today"),
        ("starred", "Starred"),
        ("all", "All Tasks"),
        ("projects", "Projects"),
        ("active", "Active Actions"),
        ("goals", "Goals"),
        ("review", "Review")
    ]

    var body: some View {
        List {
            Section("DEFAULT COUNTER MODE") {
                Button { defaultCounterMode = "active" } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("Active actions only")
                            Text("Shows count of tasks ready for execution").font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        if defaultCounterMode == "active" { Image(systemName: "checkmark").foregroundStyle(.blue) }
                    }
                }
                .foregroundStyle(.primary)

                Button { defaultCounterMode = "all" } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text("All uncompleted tasks")
                            Text("Shows total non-deleted uncompleted items").font(.caption).foregroundStyle(.secondary)
                        }
                        Spacer()
                        if defaultCounterMode == "all" { Image(systemName: "checkmark").foregroundStyle(.blue) }
                    }
                }
                .foregroundStyle(.primary)
            }

            Section("PER-VIEW OVERRIDES") {
                ForEach(views, id: \.id) { view in
                    HStack {
                        Text(view.name)
                        Spacer()
                        Picker("", selection: binding(for: view.id)) {
                            Text("Default").tag("default")
                            Text("Active").tag("active")
                            Text("All").tag("all")
                            Text("None").tag("none")
                        }
                        .labelsHidden()
                    }
                }
            }
        }
        .navigationTitle("View Counters")
        .navigationBarTitleDisplayMode(.inline)
    }

    private func binding(for viewID: String) -> Binding<String> {
        Binding(
            get: { overrides[viewID] ?? "default" },
            set: { val in
                var dict = overrides
                if val == "default" {
                    dict.removeValue(forKey: viewID)
                } else {
                    dict[viewID] = val
                }
                overrides = dict
            }
        )
    }
}

struct TodayViewSettingsView: View {
    @AppStorage("todayShowTodayView") private var todayShowTodayView = true
    @AppStorage("todayChartMaxValue") private var todayChartMaxValue: Double = 30.0
    @AppStorage("todayShowEvents") private var todayShowEvents = true
    @AppStorage("todayCountEventsInChart") private var todayCountEventsInChart = true
    @AppStorage("todayIncludesDueToday") private var todayIncludesDueToday = true
    @AppStorage("todayIncludesStartedToday") private var todayIncludesStartedToday = true
    @AppStorage("todayIncludesFlagged") private var todayIncludesFlagged = true
    @AppStorage("todayIncludesOverdue") private var todayIncludesOverdue = true

    @ObservedObject private var calendarManager = CalendarEventsManager.shared

    var body: some View {
        Form {
            Section {
                Toggle("Show Today View", isOn: $todayShowTodayView)
                Stepper("Chart Max Value: \(Int(todayChartMaxValue))", value: $todayChartMaxValue, in: 1...100, step: 1)
            }

            Section {
                Toggle("Show Events", isOn: $todayShowEvents)
            }

            Section("CALENDARS:") {
                if calendarManager.isAuthorized {
                    HStack {
                        Image(systemName: "checkmark.circle.fill")
                            .foregroundStyle(.green)
                        Text("iOS Calendar Connected")
                            .font(.subheadline)
                    }
                } else {
                    HStack {
                        Image(systemName: "calendar.badge.exclamationmark")
                            .foregroundStyle(.secondary)
                        Text("Calendar access not granted")
                            .font(.subheadline)
                            .foregroundStyle(.secondary)
                        Spacer()
                        Button("Allow") {
                            calendarManager.requestAccess()
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                    }
                }
            }

            Section {
                Toggle("Count Events in Chart", isOn: $todayCountEventsInChart)
            }

            Section("INCLUDED TASKS") {
                Toggle("Include tasks due today", isOn: $todayIncludesDueToday)
                Toggle("Include tasks started today", isOn: $todayIncludesStartedToday)
                Toggle("Include flagged tasks", isOn: $todayIncludesFlagged)
                Toggle("Include overdue tasks", isOn: $todayIncludesOverdue)
            }
        }
        .navigationTitle("Today View")
        .navigationBarTitleDisplayMode(.inline)
    }
}

