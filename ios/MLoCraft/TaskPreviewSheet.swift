import SwiftUI
import UIKit

struct TaskPreviewSheet: View {
    @EnvironmentObject private var store: WorkspaceStore
    let onClose: () -> Void
    let allTaskIDs: [UInt64]
    @State private var currentTaskID: UInt64
    let sectionTitle: String
    @Binding var editingTask: TaskItem?
    @Binding var movingTask: TaskItem?
    @Binding var shareDocument: ShareDocument?
    private let green = Color(red: 0.35, green: 0.64, blue: 0.15)

    init(taskID: UInt64, allTaskIDs: [UInt64] = [], sectionTitle: String, editingTask: Binding<TaskItem?>, movingTask: Binding<TaskItem?>, shareDocument: Binding<ShareDocument?>, onClose: @escaping () -> Void) {
        self.allTaskIDs = allTaskIDs.isEmpty ? [taskID] : allTaskIDs
        self._currentTaskID = State(initialValue: taskID)
        self.sectionTitle = sectionTitle
        self._editingTask = editingTask
        self._movingTask = movingTask
        self._shareDocument = shareDocument
        self.onClose = onClose
    }

    private var task: TaskItem? {
        store.snapshot.byID[currentTaskID]
    }

    private var currentIndex: Int? {
        allTaskIDs.firstIndex(of: currentTaskID)
    }

    private var hasPrevious: Bool {
        guard let idx = currentIndex else { return false }
        return idx > 0
    }

    private var hasNext: Bool {
        guard let idx = currentIndex else { return false }
        return idx < allTaskIDs.count - 1
    }

    private func goToPrevious() {
        guard let idx = currentIndex, idx > 0 else { return }
        currentTaskID = allTaskIDs[idx - 1]
    }

    private func goToNext() {
        guard let idx = currentIndex, idx < allTaskIDs.count - 1 else { return }
        currentTaskID = allTaskIDs[idx + 1]
    }

    private var actionStatusInfo: (text: String, isAction: Bool, color: Color) {
        guard let task else { return ("Unknown", false, .secondary) }
        guard let blockers = task.actionBlockers else {
            return ("Action status unavailable", false, .secondary)
        }
        guard let blocker = blockers.first else { return ("Active Action", true, green) }
        let descriptions = [
            "project": "Project (Container)",
            "folder": "Folder (Container)",
            "deleted": "Inactive: In Trash",
            "hidden": "Inactive: Hidden in To-Do",
            "hidden_ancestor": "Inactive: Ancestor hidden in To-Do",
            "inactive": "Completed",
            "inactive_ancestor": "Inactive: Completed ancestor task",
            "start_date": "Inactive: Start date is in future",
            "dependencies": "Inactive: Prerequisites not completed",
            "missing_completion": "Inactive: Prerequisite completion date unavailable",
            "dependency_delay": "Inactive: Waiting after prerequisite completion",
            "delay_out_of_range": "Inactive: Prerequisite delay exceeds calendar range",
            "sequential": "Inactive: Previous subtask pending (Sequential project)",
            "closed_contexts": "Inactive: Contexts are closed"
        ]
        return (descriptions[blocker] ?? "Inactive", false, .secondary)
    }

    var body: some View {
        NavigationStack {
            Group {
                if let task {
                    ScrollView {
                        VStack(alignment: .leading, spacing: 16) {
                            HStack(alignment: .center, spacing: 12) {
                                Button {
                                    store.complete(task)
                                } label: {
                                    Group {
                                        if task.kind == .folder {
                                            TaskFolderIcon()
                                        } else {
                                            Image(systemName: task.kind == .task ? "square" : "square.stack")
                                                .foregroundStyle(.primary)
                                        }
                                    }
                                    .font(.title2)
                                }
                                .disabled(task.kind == .folder)

                                Text(task.title)
                                    .font(.title3.bold())
                                    .frame(maxWidth: .infinity, alignment: .leading)

                                Button {
                                    store.star(task)
                                } label: {
                                    Image(systemName: task.starred ? "star.fill" : "star")
                                        .foregroundStyle(task.starred ? .yellow : .secondary)
                                        .font(.title3)
                                }
                            }
                            .padding(.horizontal)
                            .padding(.top, 12)

                            Divider()

                            if task.kind == .project {
                                HStack(spacing: 24) {
                                    VStack(alignment: .leading, spacing: 4) {
                                        HStack(spacing: 6) {
                                            Image(systemName: "folder")
                                                .foregroundStyle(.secondary)
                                            Text("Project Status")
                                                .font(.subheadline.bold())
                                        }
                                        Text(task.status == .completed ? "Completed" : ((task.progress ?? 0) > 0 ? "In Progress" : "Not Started"))
                                            .font(.subheadline)
                                            .foregroundStyle(.secondary)
                                    }

                                    Spacer()

                                    VStack(alignment: .leading, spacing: 4) {
                                        Text("Project Completion")
                                            .font(.subheadline.bold())
                                        Text("\(Int((task.progress ?? 0) * 100))%")
                                            .font(.subheadline)
                                            .foregroundStyle(.secondary)
                                    }
                                }
                                .padding(.horizontal)

                                Divider()
                            }

                            VStack(alignment: .leading, spacing: 4) {
                                Text("Action Status")
                                    .font(.subheadline.bold())
                                let info = actionStatusInfo
                                HStack(spacing: 6) {
                                    Circle()
                                        .fill(info.color)
                                        .frame(width: 8, height: 8)
                                    Text(info.text)
                                        .font(.subheadline)
                                        .foregroundStyle(info.color)
                                }
                            }
                            .padding(.horizontal)

                            Divider()

                            VStack(alignment: .leading, spacing: 12) {
                                HStack(alignment: .top, spacing: 12) {
                                    Image(systemName: "info.circle")
                                        .font(.title3)
                                        .foregroundStyle(.secondary)

                                    VStack(alignment: .leading, spacing: 12) {
                                        HStack(spacing: 40) {
                                            VStack(alignment: .leading, spacing: 2) {
                                                Text("Created").font(.subheadline.bold())
                                                Text(task.createdAt?.replacingOccurrences(of: "T", with: " ") ?? "—")
                                                    .font(.caption)
                                                    .foregroundStyle(.secondary)
                                            }
                                            VStack(alignment: .leading, spacing: 2) {
                                                Text("Modified").font(.subheadline.bold())
                                                Text(task.modifiedAt?.replacingOccurrences(of: "T", with: " ") ?? "—")
                                                    .font(.caption)
                                                    .foregroundStyle(.secondary)
                                            }
                                        }

                                        VStack(alignment: .leading, spacing: 2) {
                                            Text("Full Path").font(.subheadline.bold())
                                            Text(task.fullPath(in: store.snapshot))
                                                .font(.caption)
                                                .foregroundStyle(.secondary)
                                        }
                                    }
                                }
                            }
                            .padding(.horizontal)

                            Divider()

                            Button {
                                movingTask = task
                            } label: {
                                HStack(spacing: 12) {
                                    Image(systemName: "arrow.up.and.down.and.arrow.left.and.right")
                                        .font(.title3)
                                    Text("Move Task...")
                                        .font(.body)
                                    Spacer()
                                }
                                .foregroundStyle(.primary)
                                .padding(.horizontal)
                                .padding(.vertical, 8)
                            }

                            Divider()

                            Button {
                                if let url = try? store.exportWorkspace() {
                                    shareDocument = ShareDocument(url: url)
                                }
                            } label: {
                                HStack(spacing: 12) {
                                    Image(systemName: "square.and.arrow.up")
                                        .font(.title3)
                                    Text("Share...")
                                        .font(.body)
                                    Spacer()
                                }
                                .foregroundStyle(.primary)
                                .padding(.horizontal)
                                .padding(.vertical, 8)
                            }

                            Divider()
                        }
                    }
                } else {
                    ContentUnavailableView("Task not found", systemImage: "questionmark.circle")
                }
            }
            .navigationTitle("Task Preview")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(action: onClose) {
                        HStack(spacing: 4) {
                            Image(systemName: "chevron.left")
                            Text(sectionTitle)
                        }
                        .foregroundStyle(green)
                    }
                }
                ToolbarItem(placement: .confirmationAction) {
                    if let task {
                        Button("Edit") {
                            onClose()
                            editingTask = task
                        }
                        .foregroundStyle(green)
                        .fontWeight(.semibold)
                    }
                }
            }
            .safeAreaInset(edge: .bottom) {
                HStack {
                    Button(action: goToPrevious) {
                        Image(systemName: "chevron.up")
                            .font(.headline)
                            .frame(width: 44, height: 44)
                    }
                    .disabled(!hasPrevious)
                    .accessibilityLabel("Previous task")
                    .accessibilityIdentifier("previewPrevTask")

                    Spacer()

                    if let idx = currentIndex {
                        Text("\(idx + 1) of \(allTaskIDs.count)")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }

                    Spacer()

                    Button(action: goToNext) {
                        Image(systemName: "chevron.down")
                            .font(.headline)
                            .frame(width: 44, height: 44)
                    }
                    .disabled(!hasNext)
                    .accessibilityLabel("Next task")
                    .accessibilityIdentifier("previewNextTask")
                }
                .foregroundStyle(green)
                .padding(.horizontal, 24)
                .frame(height: 50)
                .background(Color(uiColor: .secondarySystemBackground))
            }
        }
    }
}

