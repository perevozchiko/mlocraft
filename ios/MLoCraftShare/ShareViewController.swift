import SwiftUI
import UIKit
import UniformTypeIdentifiers

/// The sheet that other apps show for sharing to MLoCraft.
@objc(ShareViewController)
final class ShareViewController: UIViewController {
    override func viewDidLoad() {
        super.viewDidLoad()
        view.backgroundColor = .systemBackground
        Task { show(await sharedItem()) }
    }

    private func show(_ item: SharedItem) {
        let host = UIHostingController(rootView: ShareForm(
            item: item,
            onCancel: { [weak self] in
                self?.extensionContext?.cancelRequest(withError: CocoaError(.userCancelled))
            },
            onSaved: { [weak self] in
                self?.extensionContext?.completeRequest(returningItems: nil)
            }
        ))
        addChild(host)
        host.view.frame = view.bounds
        host.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(host.view)
        host.didMove(toParent: self)
    }

    private func sharedItem() async -> SharedItem {
        var title: String?
        var texts: [String] = []
        var links: [String] = []
        for input in extensionContext?.inputItems.compactMap({ $0 as? NSExtensionItem }) ?? [] {
            title = title ?? input.attributedTitle?.string
            var attached: [String] = []
            for provider in input.attachments ?? [] {
                if provider.hasItemConformingToTypeIdentifier(UTType.url.identifier) {
                    let url = try? await provider.loadItem(forTypeIdentifier: UTType.url.identifier) as? URL
                    // A link to a file of the other app would not work later.
                    if let url, !url.isFileURL { links.append(url.absoluteString) }
                } else if provider.hasItemConformingToTypeIdentifier(UTType.plainText.identifier) {
                    let text = try? await provider.loadItem(forTypeIdentifier: UTType.plainText.identifier) as? String
                    if let text { attached.append(text) }
                }
            }
            // Apps may give the same text in both ways.
            if attached.isEmpty, let text = input.attributedContentText?.string { attached = [text] }
            texts += attached
        }
        return SharedItem.make(title: title, texts: texts, links: links)
    }
}

private struct ShareForm: View {
    @State var item: SharedItem
    let onCancel: () -> Void
    let onSaved: () -> Void
    @State private var failed = false

    init(item: SharedItem, onCancel: @escaping () -> Void, onSaved: @escaping () -> Void) {
        _item = State(initialValue: item)
        self.onCancel = onCancel
        self.onSaved = onSaved
    }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Title", text: $item.title, axis: .vertical)
                Section("Notes") {
                    TextField("Notes", text: $item.notes, axis: .vertical).lineLimit(3...12)
                }
            }
            .navigationTitle("Add to Inbox")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", action: onCancel)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Add") { save() }
                        .disabled(item.title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                }
            }
            .alert("Could not add the task", isPresented: $failed) {
                Button("OK", role: .cancel) {}
            }
        }
    }

    private func save() {
        guard let inbox = SharedInbox(), (try? inbox.add(item)) != nil else {
            failed = true
            return
        }
        onSaved()
    }
}
