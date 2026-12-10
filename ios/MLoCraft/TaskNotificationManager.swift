import Foundation
import UserNotifications
import AudioToolbox
import UIKit

final class TaskNotificationManager: NSObject, UNUserNotificationCenterDelegate {
    static let shared = TaskNotificationManager()
    @MainActor private var pendingOpenTaskID: UInt64?

    @MainActor
    func takePendingOpenTaskID() -> UInt64? {
        defer { pendingOpenTaskID = nil }
        return pendingOpenTaskID
    }

    func configure() {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        let center = UNUserNotificationCenter.current()
        center.delegate = self

        let completeAction = UNNotificationAction(identifier: "COMPLETE_ACTION", title: "Complete", options: [])
        let snoozeAction = UNNotificationAction(identifier: "SNOOZE_ACTION", title: "Snooze", options: [])
        let category = UNNotificationCategory(
            identifier: "TASK_REMINDER",
            actions: [completeAction, snoozeAction],
            intentIdentifiers: [],
            options: []
        )
        center.setNotificationCategories([category])
    }

    func requestAuthorization() {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        configure()
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
    }

    /// Carries out the actions of automations that are up to the app. Changes to the
    /// task are already made. Commands and links are for Desktop: a synced file should
    /// not open anything on the phone by itself.
    func carryOut(_ actions: [ExecutedAutomationAction]) {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        for executed in actions {
            switch executed.action {
            case .showNotification(let message):
                let content = UNMutableNotificationContent()
                content.title = executed.ruleName
                content.body = message
                UNUserNotificationCenter.current().add(
                    UNNotificationRequest(identifier: "automation-\(UUID().uuidString)", content: content, trigger: nil)
                )
            case .playSound:
                // The system's "complete" sound: the names are Desktop's.
                AudioServicesPlaySystemSound(1407)
            default:
                break
            }
        }
    }

    func scheduleNotification(for task: TaskItem) {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        guard let reminderAt = task.reminderAt,
              let targetDate = TaskItem.calendarDateTime(reminderAt),
              targetDate > .now else {
            cancelNotification(for: task.id)
            return
        }
        let content = UNMutableNotificationContent()
        content.title = task.title
        if !task.notes.isEmpty {
            content.body = task.notes
        }
        content.sound = .default
        content.categoryIdentifier = "TASK_REMINDER"
        content.userInfo = ["taskId": task.id, "taskTitle": task.title]

        let components = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute, .second], from: targetDate)
        let trigger = UNCalendarNotificationTrigger(dateMatching: components, repeats: false)
        let request = UNNotificationRequest(identifier: "task-\(task.id)", content: content, trigger: trigger)

        UNUserNotificationCenter.current().add(request)
    }

    func snoozeNotification(taskId: UInt64, title: String, notes: String?) {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        let minutes = UserDefaults.standard.integer(forKey: "snoozeDurationMinutes")
        let durationMinutes = minutes > 0 ? minutes : 15
        let triggerDate = Date().addingTimeInterval(TimeInterval(durationMinutes * 60))

        let content = UNMutableNotificationContent()
        content.title = title
        if let notes = notes, !notes.isEmpty {
            content.body = notes
        }
        content.sound = .default
        content.categoryIdentifier = "TASK_REMINDER"
        content.userInfo = ["taskId": taskId, "taskTitle": title]

        let components = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute, .second], from: triggerDate)
        let trigger = UNCalendarNotificationTrigger(dateMatching: components, repeats: false)
        let request = UNNotificationRequest(identifier: "task-\(taskId)", content: content, trigger: trigger)

        UNUserNotificationCenter.current().add(request)
    }

    func cancelNotification(for taskID: UInt64) {
        guard !ProcessInfo.processInfo.arguments.contains("-ui-testing") else { return }
        UNUserNotificationCenter.current().removePendingNotificationRequests(withIdentifiers: ["task-\(taskID)"])
    }

    // MARK: - UNUserNotificationCenterDelegate
    func userNotificationCenter(_ center: UNUserNotificationCenter,
                                willPresent notification: UNNotification,
                                withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        completionHandler([.banner, .sound, .badge])
    }

    func userNotificationCenter(_ center: UNUserNotificationCenter,
                                didReceive response: UNNotificationResponse,
                                withCompletionHandler completionHandler: @escaping () -> Void) {
        let userInfo = response.notification.request.content.userInfo
        let taskId = userInfo["taskId"] as? UInt64
        let title = (userInfo["taskTitle"] as? String) ?? response.notification.request.content.title
        let notes = response.notification.request.content.body

        switch response.actionIdentifier {
        case "SNOOZE_ACTION":
            if let taskId = taskId {
                snoozeNotification(taskId: taskId, title: title, notes: notes)
            }
        case "COMPLETE_ACTION":
            if let taskId = taskId {
                Task { @MainActor in
                    _ = WidgetDataManager.shared.completeTask(id: taskId)
                    completionHandler()
                }
                return
            }
        case UNNotificationDefaultActionIdentifier:
            if let taskId = taskId {
                Task { @MainActor in
                    self.pendingOpenTaskID = taskId
                    NotificationCenter.default.post(name: .openTaskFromNotification, object: nil)
                    completionHandler()
                }
                return
            }
        default:
            break
        }
        completionHandler()
    }
}

extension Notification.Name {
    static let openTaskFromNotification = Notification.Name("openTaskFromNotification")
    static let selectInboxNavigation = Notification.Name("selectInboxNavigation")
    static let selectTodayNavigation = Notification.Name("selectTodayNavigation")
    static let openQuickCaptureFromShortcut = Notification.Name("openQuickCaptureFromShortcut")
}

