# MLoCraft

[![CI](https://github.com/perevozchiko/mlocraft/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/perevozchiko/mlocraft/actions/workflows/ci.yml)

> **Advanced, keyboard-driven hierarchical task manager and outliner built from scratch in Rust.**

MLoCraft is an independent, local-first desktop productivity application designed for deep thinkers and Getting Things Done (GTD) practitioners who need powerful task hierarchies, computed next actions, granular dependency tracking, and keyboard efficiency.

Built with Rust and the lightweight `egui` immediate-mode graphical toolkit, MLoCraft delivers instant launch times, a minimal memory footprint, and responsive cross-platform performance without relying on web views or heavy runtime environments.

![MLoCraft outline with the task inspector](docs/screenshots/outline-dark.png)

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/active-actions-light.png" alt="Active Actions view in the light theme"></td>
    <td width="50%"><img src="docs/screenshots/actions-by-context-dark.png" alt="Active actions grouped by context"></td>
  </tr>
  <tr>
    <td align="center"><sub>Computed next actions across all projects (light theme)</sub></td>
    <td align="center"><sub>Active actions grouped by context</sub></td>
  </tr>
</table>

---

## Key Features (Implemented and Verified)

### 1. Hierarchical Outline & Workspaces
- **Unlimited Tree Nesting**: Organize your work into flexible hierarchies of Folders, Projects, and Leaf Tasks.
- **Dedicated `<Inbox>`**: Safe staging area for capturing unprocessed items without cluttering active project outlines.
- **Drag-and-Drop Reordering**: Intuitive visual reparenting and sibling reordering with branch movement.
- **Outliner Keyboard Ergonomics**: Promote (`Alt+Shift+Left`), demote (`Alt+Shift+Right`), move up/down, and navigate efficiently with keyboard shortcuts.
- **Multi-Selection & Batch Inspector**: Select multiple tasks (`Cmd/Ctrl+Click`, `Shift+Click`), batch edit flags, contexts, dates, and priorities.
- **Undo/Redo**: Up to 100 snapshots of history for editing confidence (`Cmd/Ctrl+Z` and `Cmd/Ctrl+Shift+Z`).
- **Safe Archiving & Trash**: Soft deletion with a recoverable Trash container and crash-resilient archiving to external archive files (`File → Archive...`).

### 2. GTD Next Actions & Smart Prioritization
- **Action Query Modes**: Instantly switch between `Active`, `Available`, `Next`, `Completed`, and `All` task modes.
- **Computed Relevance Score**: Transparent mathematical prioritization combining due dates, start dates, urgency, importance, and ancestor weights.
- **Sequential vs. Parallel Projects**: Sequential projects enforce order by exposing only the immediate first unfinished action.
- **Context DAG & Time Schedules**: Assign multiple contexts (`@work`, `@computer`, `@errands`) with hierarchical inclusion and opening hour schedules that dynamically gate task visibility.
- **Action Blocker Explanation**: Real-time diagnostic tooltips explaining why a task is blocked (e.g. future start date, pending dependencies, closed context schedule, or inactive ancestor).

### 3. Dependencies & Scheduling
- **Granular Task Dependencies**: Connect tasks with `ALL` or `ANY` prerequisite rules and optional completion delay periods.
- **Cycle Prevention**: Dependency and hierarchy circularities are strictly verified and rejected by the core model.
- **Recurrence Engine**: Recurrence rules for daily, weekly, monthly, yearly, and after-completion intervals with explicit leap-day and short-month policies.
- **Advanced Recurrence Options**: Recurrence occurrence limits, subtask reset policies, and automatic completed-copy archiving.
- **Reminders & Snooze**: Timed reminders with in-app alert toasts, custom snooze options (5m, 15m, 1h, tomorrow), and an active reminders management window.

### 4. Customizable Views, Dashboards & Automation
- **Multi-Tab Workspace**: Open multiple independent outliner tabs with saved views, custom filters, and tab pinning.
- **Saved Views & Multi-Sort**: Filter by text, contexts, flags, dates, and statuses with primary and secondary sorting across 11 criteria.
- **Multi-Pane Dashboards**: Configurable 1 to 4 column views featuring Daily Overview, Kanban board, and Eisenhower matrix presets.
- **Auto-Formatting Rules**: Conditional text styling (RGB colors, bold, italic, strikeout) based on deadlines, priorities, or keywords.
- **Event-Driven Automations**: Lightweight event triggers (`TaskCreated`, `TaskCompleted`, `ProjectCompleted`) with configurable actions.
- **Rich Reporting**: Export workspaces or specific branches to HTML (with print styling), Markdown, formatted Plain Text, CSV, and JSON.

### 5. Headless Command-Line Interface (`mlocraft-cli`)
- Full CLI tool with subcommands: `info`, `list`, `find`, `add`, `complete`, `reopen`, `delete`, `export`, and `archive`.
- Inline quick-entry syntax (`@context`, `due:YYYY-MM-DD`, `start:YYYY-MM-DD`, `!star`, `imp:N`, `urg:N`).
- Global `--json` mode for easy shell scripting, automated backups, and pipeline integration.

---

## Supported Platforms

| Platform | Architecture | Verification Status |
| :--- | :--- | :--- |
| **macOS** | Apple Silicon (ARM64) | **Verified** — Local interactive testing and test suite execution |
| **macOS** | Intel (x86_64) | **Unverified** — Target configured in CI workflow; pending initial CI run |
| **Linux** | x86_64 (X11 / Wayland) | **Unverified** — Dependencies and CI workflow configured; pending initial CI run |
| **Windows** | x86_64 | **Unverified** — Target configured in CI workflow; pending initial CI run |
| **iOS 18+** | ARM64 | **Early implementation** — SwiftUI client for iPhone; see [iOS README](ios/README.md) |

---

## Building from Source

### Prerequisites

- **Rust Toolchain**: Rust 1.85+ (workspace is pinned to Rust 1.99.0 via `rust-toolchain.toml`). Install via [rustup](https://rustup.rs/):
  ```sh
  rustup update stable
  ```
- **Linux Build Dependencies**: On Debian/Ubuntu distributions, install the required graphics development headers:
  ```sh
  sudo apt-get update && sudo apt-get install -y \
    libwayland-dev libxkbcommon-dev libx11-dev libxrandr-dev \
    libxi-dev libxcursor-dev libxinerama-dev libgl1-mesa-dev pkg-config
  ```

### Build and Run Instructions

Clone the repository and build from the root directory:

```sh
# Run the native desktop application
cargo run -p mlocraft-desktop

# Run the command-line interface
cargo run -p mlocraft-cli -- help

# Run all workspace unit and integration tests
cargo test --workspace --locked

# Check formatting and static analysis
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Build optimized release binaries
cargo build --release -p mlocraft-desktop --locked
cargo build --release -p mlocraft-cli --locked
```

Compiled binaries will be located in `target/release/`.

---

## Data Safety & Persistence

- **Local-First Storage**: Tasks are stored locally in a human-readable, versioned JSON format (`workspace.json`) in the standard operating system application directory.
- **Atomic Writes**: File saves utilize atomic write-and-rename mechanics to prevent file corruption during sudden system shutdowns.
- **Automatic Backups**: Automatic `.bak` snapshots are maintained and can be previewed or restored directly from the interface if file damage is detected.

---

## Planned & Unfinished Features (Roadmap)

Known inherited defects and feature-readiness conditions are tracked in [Technical debt](docs/technical-debt.md). Review it before enabling synchronization, adopting PostgreSQL, or stabilizing iOS editing; deferred findings do not block unrelated prototype development.

To provide clear expectations, the following capabilities are currently **not implemented** and are planned for future development milestones:

- **Cloud Synchronization**: Self-hosted Sync API and iPhone/Desktop clients are in active development. End-to-end encryption is not implemented.
- **Mobile Applications**: Complete iOS feature coverage and an Android companion app. The initial iOS client is under development.
- **Calendar & Timeline View**: Visual interactive Gantt/Timeline scheduling.
- **External Calendar Sync**: Two-way integration with CalDAV, Google Calendar, or Apple Reminders.
- **Proprietary Format Import**: Direct parsing of proprietary third-party binary files (e.g., `.ml`).

---

## Independence and Legal Notice

MLoCraft is an independent, community-driven open-source project. It is **not affiliated with, associated with, sponsored by, or endorsed by MyLifeOrganized.net** or its creators.

All product names, logos, and brands mentioned are the property of their respective owners. References to third-party methodologies or outliners (such as MyLifeOrganized, OmniFocus, or Things) are strictly for descriptive and comparative purposes to the extent permitted by applicable law.

For full legal and trademark disclosures, see [DISCLAIMER.md](DISCLAIMER.md).

---

## License & Attribution

- **Proposed Project License**: Dual-licensed under the **[MIT License](LICENSE-MIT)** OR **[Apache License, Version 2.0](LICENSE-APACHE)** (Draft Release Proposal, provisional pending final copyright ownership review by the author/rights holder).
- **Third-Party Notices**: All dependencies use permissive open-source licenses. For complete dependency attributions and bundled font licenses (Hack, Ubuntu), see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- **Notice File**: See [NOTICE](NOTICE).

---

## Contributing

Contributions are welcome! Please adhere to the following guidelines:

1. **Originality & Independent Implementation**: All code and documentation must be written from scratch. Do not decompile, copy, or incorporate proprietary code, artwork, or reverse-engineered formats from third-party commercial applications.
2. **Domain Architecture**: Keep domain models, scheduling logic, and serialization inside `mlocraft-core`. User interface code belongs in `mlocraft-desktop`.
3. **Tests**: Add unit tests beside domain code in `lib.rs` under `#[cfg(test)]`. Ensure `cargo test --workspace --locked` passes.
4. **Code Quality**: Verify changes with `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings`.
