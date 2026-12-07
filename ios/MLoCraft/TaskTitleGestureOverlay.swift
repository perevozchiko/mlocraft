import SwiftUI
import UIKit

struct TaskTitleGestureOverlay: UIViewRepresentable {
    var onTap: () -> Void
    var onDoubleTap: () -> Void
    var onLongPress: () -> Void

    func makeCoordinator() -> Coordinator {
        Coordinator(onTap: onTap, onDoubleTap: onDoubleTap, onLongPress: onLongPress)
    }

    func makeUIView(context: Context) -> UIView {
        let view = UIView()
        view.backgroundColor = .clear
        view.isAccessibilityElement = false

        let tap = UITapGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.tap))
        let longPress = UILongPressGestureRecognizer(target: context.coordinator, action: #selector(Coordinator.longPress(_:)))
        longPress.minimumPressDuration = 0.5
        tap.require(toFail: longPress)
        view.addGestureRecognizer(tap)
        view.addGestureRecognizer(longPress)
        return view
    }

    func updateUIView(_ uiView: UIView, context: Context) {
        context.coordinator.onTap = onTap
        context.coordinator.onDoubleTap = onDoubleTap
        context.coordinator.onLongPress = onLongPress
    }

    final class Coordinator: NSObject {
        var onTap: () -> Void
        var onDoubleTap: () -> Void
        var onLongPress: () -> Void
        private var lastTap: Date?

        init(onTap: @escaping () -> Void, onDoubleTap: @escaping () -> Void, onLongPress: @escaping () -> Void) {
            self.onTap = onTap
            self.onDoubleTap = onDoubleTap
            self.onLongPress = onLongPress
        }

        @objc func tap() {
            let now = Date()
            if let lastTap, now.timeIntervalSince(lastTap) < 0.35 {
                self.lastTap = nil
                onDoubleTap()
            } else {
                lastTap = now
                onTap()
            }
        }
        @objc func longPress(_ recognizer: UILongPressGestureRecognizer) {
            if recognizer.state == .began {
                lastTap = nil
                onLongPress()
            }
        }
    }
}

