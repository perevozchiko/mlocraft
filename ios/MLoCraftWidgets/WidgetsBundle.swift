import SwiftUI
import WidgetKit

@main
struct MLoCraftWidgetsBundle: WidgetBundle {
    var body: some Widget {
        MLoCraftTodayWidget()
        MLoCraftInboxWidget()
        MLoCraftQuickActionsWidget()
    }
}
