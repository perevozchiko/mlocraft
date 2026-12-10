import SwiftUI
import UIKit
import BackgroundTasks
import LocalAuthentication

@MainActor
final class SecurityManager: ObservableObject {
    static let shared = SecurityManager()

    private let biometricsEnabledKey = "mlocraft.security.biometrics_enabled"
    private let defaults: UserDefaults

    @Published var isBiometricsEnabled: Bool {
        didSet {
            defaults.set(isBiometricsEnabled, forKey: biometricsEnabledKey)
        }
    }

    @Published var isLocked: Bool = false
    @Published var biometricType: LABiometryType = .none
    @Published var errorMessage: String?

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        self.isBiometricsEnabled = defaults.bool(forKey: biometricsEnabledKey)
        checkBiometrics()
        let isTesting = ProcessInfo.processInfo.arguments.contains("-testing") ||
                        ProcessInfo.processInfo.arguments.contains("-ui-testing") ||
                        NSClassFromString("XCTestCase") != nil
        if isBiometricsEnabled && !isTesting {
            self.isLocked = true
        }
    }

    func checkBiometrics() {
        let context = LAContext()
        var error: NSError?
        if context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error) {
            self.biometricType = context.biometryType
        } else {
            self.biometricType = .none
        }
    }

    var biometryName: String {
        switch biometricType {
        case .faceID: return "Face ID"
        case .touchID: return "Touch ID"
        case .opticID: return "Optic ID"
        default: return "Biometrics / Passcode"
        }
    }

    var biometrySymbol: String {
        switch biometricType {
        case .faceID: return "faceid"
        case .touchID: return "touchid"
        case .opticID: return "opticid"
        default: return "lock.fill"
        }
    }

    func authenticate() {
        guard isLocked else { return }
        let context = LAContext()
        context.localizedCancelTitle = "Cancel"
        var error: NSError?
        let policy: LAPolicy = context.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &error)
            ? .deviceOwnerAuthenticationWithBiometrics
            : .deviceOwnerAuthentication

        context.evaluatePolicy(policy, localizedReason: "Unlock MLoCraft to access your workspace") { [weak self] success, err in
            Task { @MainActor [weak self] in
                guard let self else { return }
                if success {
                    self.isLocked = false
                    self.errorMessage = nil
                } else {
                    self.errorMessage = err?.localizedDescription ?? "Authentication failed"
                }
            }
        }
    }

    func handleScenePhaseChange(to phase: ScenePhase) {
        let isTesting = ProcessInfo.processInfo.arguments.contains("-testing") ||
                        ProcessInfo.processInfo.arguments.contains("-ui-testing") ||
                        NSClassFromString("XCTestCase") != nil
        if phase == .background && isBiometricsEnabled && !isTesting {
            isLocked = true
        }
    }
}

struct LockOverlayView: View {
    @ObservedObject var security: SecurityManager

    var body: some View {
        ZStack {
            Color(.systemBackground)
                .ignoresSafeArea()

            VStack(spacing: 24) {
                Spacer()

                Image(systemName: security.biometrySymbol)
                    .font(.system(size: 64))
                    .foregroundStyle(Color.accentColor)

                VStack(spacing: 8) {
                    Text("MLoCraft is Locked")
                        .font(.title2.weight(.bold))

                    Text("Unlock with \(security.biometryName) to access your tasks")
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 32)
                }

                if let error = security.errorMessage {
                    Text(error)
                        .font(.caption)
                        .foregroundStyle(.red)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal, 32)
                }

                Button {
                    security.authenticate()
                } label: {
                    Label("Unlock MLoCraft", systemImage: security.biometrySymbol)
                        .font(.headline)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 14)
                }
                .buttonStyle(.borderedProminent)
                .padding(.horizontal, 40)
                .padding(.top, 12)

                Spacer()
            }
        }
        .onAppear {
            security.authenticate()
        }
    }
}

enum HomeQuickAction: String, CaseIterable, Identifiable {
    case addToInbox = "org.mlocraft.ios.add-to-inbox"
    case addReminder = "org.mlocraft.ios.add-reminder"
    case openInbox = "org.mlocraft.ios.open-inbox"
    var id: String { rawValue }

    var title: String {
        switch self {
        case .addToInbox: "Add to Inbox"
        case .addReminder: "Add reminder"
        case .openInbox: "Open Inbox"
        }
    }

    var symbol: String {
        switch self {
        case .addToInbox: "tray.and.arrow.down"
        case .addReminder: "bell.badge"
        case .openInbox: "tray"
        }
    }

    static var savedOrder: [HomeQuickAction] {
        let stored = UserDefaults.standard.string(forKey: "homeQuickActionOrder") ?? ""
        let decoded = stored.split(separator: ",").compactMap { HomeQuickAction(rawValue: String($0)) }
        return decoded.count == allCases.count ? decoded : allCases
    }

    @MainActor
    static func installShortcuts() {
        UIApplication.shared.shortcutItems = savedOrder.map {
            UIApplicationShortcutItem(type: $0.rawValue, localizedTitle: $0.title,
                                      localizedSubtitle: nil, icon: UIApplicationShortcutIcon(systemImageName: $0.symbol),
                                      userInfo: nil)
        }
    }
}

@MainActor
final class QuickActionState: ObservableObject {
    static let shared = QuickActionState()
    @Published private(set) var pendingAction: HomeQuickAction?

    func offer(_ action: HomeQuickAction?) { pendingAction = action }

    func takePendingAction() -> HomeQuickAction? {
        if pendingAction == nil {
            let arguments = ProcessInfo.processInfo.arguments
            if arguments.contains("-ui-testing"),
               let index = arguments.firstIndex(of: "-ui-testing-shortcut"),
               arguments.indices.contains(index + 1) {
                pendingAction = HomeQuickAction(rawValue: arguments[index + 1])
            }
        }
        let action = pendingAction
        pendingAction = nil
        return action
    }
}

final class QuickActionSceneDelegate: NSObject, UIWindowSceneDelegate {

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession,
               options connectionOptions: UIScene.ConnectionOptions) {
        if let shortcut = connectionOptions.shortcutItem {
            QuickActionState.shared.offer(HomeQuickAction(rawValue: shortcut.type))
        }
        // The UI test hook enters through the same pending-action route as UIKit.
        let arguments = ProcessInfo.processInfo.arguments
        if arguments.contains("-ui-testing"),
           let index = arguments.firstIndex(of: "-ui-testing-shortcut"),
           arguments.indices.contains(index + 1) {
            QuickActionState.shared.offer(HomeQuickAction(rawValue: arguments[index + 1]))
        }
    }

    func windowScene(_ windowScene: UIWindowScene, performActionFor shortcutItem: UIApplicationShortcutItem,
                     completionHandler: @escaping (Bool) -> Void) {
        guard let action = HomeQuickAction(rawValue: shortcutItem.type) else {
            completionHandler(false)
            return
        }
        QuickActionState.shared.offer(action)
        completionHandler(true)
    }
}

final class QuickActionAppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey : Any]? = nil) -> Bool {
        TaskNotificationManager.shared.configure()
        HomeQuickAction.installShortcuts()
        return true
    }

    func application(_ application: UIApplication,
                     configurationForConnecting connectingSceneSession: UISceneSession,
                     options: UIScene.ConnectionOptions) -> UISceneConfiguration {
        let configuration = UISceneConfiguration(name: nil, sessionRole: connectingSceneSession.role)
        if connectingSceneSession.role == .windowApplication {
            configuration.delegateClass = QuickActionSceneDelegate.self
        }
        return configuration
    }
}

@main
struct MLoCraftApp: App {
    @Environment(\.scenePhase) private var scenePhase
    @UIApplicationDelegateAdaptor(QuickActionAppDelegate.self) private var appDelegate
    @StateObject private var store = WorkspaceStore()
    @StateObject private var security = SecurityManager.shared
    @AppStorage("appLanguage") private var appLanguage = "system"

    var body: some Scene {
        WindowGroup {
            ZStack {
                ContentView()
                    .environmentObject(store)
                    .environmentObject(QuickActionState.shared)
                    .environmentObject(security)
                    .environment(\.locale, appLanguage == "system" ? .current : Locale(identifier: appLanguage))
                    .onChange(of: scenePhase) { _, phase in
                        security.handleScenePhaseChange(to: phase)
                        if phase == .active {
                            do { try store.reloadFromDiskIfChanged() }
                            catch { store.errorMessage = error.localizedDescription }
                            store.addSharedItems()
                            if store.syncConnected { Task { await store.syncNow() } }
                        } else if phase == .background, store.syncConnected {
                            scheduleBackgroundSync()
                        }
                    }
                    .alert("Workspace error", isPresented: Binding(
                        get: { store.errorMessage != nil },
                        set: { if !$0 { store.errorMessage = nil } }
                    )) {
                        Button("OK") { store.errorMessage = nil }
                    } message: {
                        Text(store.errorMessage ?? "")
                    }

                if security.isLocked {
                    LockOverlayView(security: security)
                        .transition(.opacity)
                        .zIndex(999)
                }
            }
            .animation(.easeInOut(duration: 0.25), value: security.isLocked)
        }
        .backgroundTask(.appRefresh("org.mlocraft.ios.sync")) {
            await store.syncNow()
            scheduleBackgroundSync()
        }
    }

}

private func scheduleBackgroundSync() {
    let request = BGAppRefreshTaskRequest(identifier: "org.mlocraft.ios.sync")
    request.earliestBeginDate = Date(timeIntervalSinceNow: 20 * 60)
    try? BGTaskScheduler.shared.submit(request)
}
