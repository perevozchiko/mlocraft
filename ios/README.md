# MLoCraft for iPhone (iOS 18+)

Before enabling real multi-device synchronization, review [H1: bootstrap synchronization](../docs/technical-debt.md#h1-ios-bootstrap-synchronization-race). [M1: clearing nullable fields](../docs/technical-debt.md#m1-nullable-fields-cannot-be-cleared) is resolved with bridge/Swift persistence and notification regressions; retain that coverage when changing editing. Unrelated prototype development can continue.

Native SwiftUI client exclusively for **iPhone** (iOS 18+) using `mlocraft-core` through a small C ABI. iPad support is not in scope (`TARGETED_DEVICE_FAMILY = 1`). It has a single task screen with a sidebar for All Tasks, Today, Inbox, Projects and saved Views. The screen supports tree expansion, selection, filtering and inline task creation. It can also create projects and folders, add children, edit titles, notes, start and due dates, task contexts and flags, complete tasks, toggle stars, move branches between projects or folders, and move tasks to the trash. Contexts can be created in the task editor, and the standard flag set can be added from the flag selector. The core validates changes and saves the versioned workspace JSON in Application Support. The existing Desktop file format is preserved by the Rust model.

Swipe right across the task screen to open navigation, and swipe left to open Task Preview for the selected task, including over empty list space. The sidebar follows the finger during opening and closing; release settles it based on the projected position, and a short, unfinished drag returns to its starting position. Tap the dimmed background to close it. Task Preview slides in from the right and closes with a right swipe or its back button. Navigation swipes are disabled during inline entry, title editing, search entry, reordering and multiple selection.

Tap a task title to select it. Only a long press opens the action strip below the task; tapping another task hides that strip. Double-tap a title to edit it inline, then press Done on the keyboard to save.

## Build & Test

Install Xcode 26 and Rust 1.99.0 through `rustup`, then install targets:

```sh
rustup toolchain install 1.99.0 --profile minimal
rustup target add aarch64-apple-ios-sim aarch64-apple-ios --toolchain 1.99.0

# Test the minimum supported iOS generation on iPhone 16 Pro Simulator
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 16 Pro,OS=18.3.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test

# Also test on iPhone 17 Simulator (iOS 26.0.1)
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 17,OS=26.0.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test

# A physical iPhone build also needs a signing team and App Group capability.
```

The Xcode build phase compiles `mlocraft-ios-bridge` offline and links its static library. It passes the minimum iOS version to Rust and keeps Cargo artifacts in `target/ios-deployment-<version>` so changing the deployment target cannot reuse objects built for a newer iOS version. Open `ios/MLoCraft.xcodeproj` for development. A physical device needs a signing team and the iOS Rust target.

Compatibility verified on 2026-10-23: all 55 unit and UI tests passed without skips on both iPhone 16 Pro (iOS 18.3.1) and iPhone 17 Pro (iOS 26.0.1). The long-list UI regression covers creating 18 tasks and scrolling; inline entry explicitly scrolls into view on iOS 18. An unsigned Release build for physical iPhone also passed. The app, Widget Extension and Rust objects were checked for a minimum OS no newer than iOS 18.0. Runtime testing on a physical iPhone remains outstanding.

## Проверка через iPhone Mirroring

iPhone Mirroring показывает **уже установленное на физическом iPhone** приложение. Сам Mirroring не собирает и не устанавливает MLoCraft. MLO на референсном телефоне и MLoCraft из этого проекта — разные приложения: после установки откройте значок **MLoCraft**.

1. Подключите iPhone с **iOS 18 или новее** к Mac, подтвердите доверие и включите Developer Mode. В Xcode откройте `ios/MLoCraft.xcodeproj`, выберите схему `MLoCraft` и этот iPhone как Run Destination. В Signing & Capabilities проверьте команду подписи и App Group для приложения и виджета.
2. Пока iPhone разблокирован, нажмите **Product → Run** (`⌘R`). Xcode соберёт, установит и запустит приложение на телефоне. Если Xcode не показывает устройство, проверьте `xcrun devicectl list devices` и кабель/пару.
3. Остановите сеанс отладки, заблокируйте iPhone и откройте **iPhone Mirroring** на Mac. Телефон должен быть рядом, с включёнными Wi-Fi и Bluetooth; оба устройства должны использовать один Apple Account. В Mirroring откройте MLoCraft с домашнего экрана (`⌘1` — переход на Home Screen).
4. После изменения кода повторите `⌘R` в Xcode для установки новой сборки. Если Mirroring мешает разблокировать телефон, закройте его, установите сборку через Xcode, снова заблокируйте телефон и подключите Mirroring. Для сравнения откройте одинаковые данные и одинаковые экраны в MLO и MLoCraft; снимок окна можно сделать через `⇧⌘4`, затем пробел и щелчок по окну.

Для быстрой проверки без физического телефона выполните команду `xcodebuild ... test` из раздела выше. Simulator — отдельная среда; он не появляется внутри iPhone Mirroring.

При ручной проверке пройдите один и тот же сценарий в MLO и MLoCraft:

- меню → Inbox / All Tasks / Projects / Recent; проверьте поиск и возврат к списку;
- `+` → ввод строки → сохранение; затем отметьте флаг, звезду и выполнение;
- выделите задачу → проверьте верхние кнопки заметки, контекстов, дат, напоминания и редактора;
- откройте нижнюю сетку → Undo/Redo, масштаб, фильтры, сворачивание и мультивыбор;
- включите режим перестановки справа сверху и перетащите задачу; откройте Preview, Move и Trash через меню выбранной задачи;
- проверьте Settings → Language, List Appearance, Today View, Synchronization и Widget.

При сравнении создайте одинаковые тестовые задачи в обоих приложениях. MLO и MLoCraft используют разные хранилища. Установка MLoCraft не переносит задачи из MLO.

Наблюдаемое поведение кнопок и оставшиеся различия записаны в [аудите iPhone Mirroring](../docs/ios-reference/live-behavior-2026-10-22.md).

Официальные инструкции: [iPhone Mirroring](https://support.apple.com/en-us/120421), [запуск приложения из Xcode на устройстве](https://developer.apple.com/documentation/xcode/running-your-app-on-simulated-or-physical-devices).

Минимальная версия приложения, виджета и тестовых targets — iOS 18.0. Для сборки по-прежнему нужен Xcode 26; это не ограничивает установку на iOS 18. iPhone 11 с iOS 18.7.1 теперь подходит по версии ОС для установки и проверки приложения; для iPhone Mirroring также должны выполняться системные требования Apple.

## Current data behavior

The app opens the App Group container's `workspace.json` so the Widget Extension can read it. Existing data in `Application Support/workspace.json` is copied there on first launch. A missing file starts with an empty workspace and is written on the first edit. A malformed or unsupported primary file produces an error; it is never silently replaced. Each successful edit uses the core's validated atomic save and `.bak` handling. The bridge owns the full workspace, so editing a title or note leaves fields outside the mobile editor intact.

Use the data menu to import a versioned workspace JSON from Files, export a validated JSON through the system share sheet, or explicitly restore a valid `.bak`. Import shows counts before confirmation, retains the exact selected file in `Application Support/ImportedOriginals`, and copies the current primary to `Application Support/PreImportSnapshots` before replacement. Recovery also retains the current primary in `PreRecoverySnapshots`. Invalid imports leave the current workspace untouched. If the primary file is damaged, restore its backup before importing.

The Xcode test scheme includes unit tests for task tree presentation and UI tests for navigation, inline creation, filtering and persistence after relaunch. Rust bridge tests cover atomic task editing and branch moves. UI tests use a separate `Application Support/UITests` workspace and reset it only when launched with `-ui-testing-reset`.

The data menu includes Quick Capture. It previews core inline tokens without changing the workspace, then saves the task, contexts, dates, star, scoring and optional reminder time in one transaction. The form supports quoted literal text, a parent selector, reminder time presets, relative date/time parsing, and consecutive entry. Local notifications with interactive Complete and Snooze actions are scheduled via `UNUserNotificationCenter`. Three configurable Home Screen Quick Actions open capture for Inbox, capture with reminder enabled, or Inbox itself. A Widget Extension supplies Home Screen and Lock Screen widgets (Today, Inbox, Quick Actions) with App Intents (`CompleteTaskIntent`, `AddTaskIntent`, `OpenInboxIntent`, `OpenTodayIntent`).

Settings → Synchronization connects an account to the Sync API over HTTPS, pairs this device, exchanges pending operations, and shows connected devices. The device token is stored in Keychain. The app syncs on foreground entry, supports manual Sync Now, and schedules an iOS background refresh task. iOS decides when the background task actually runs. The server and Desktop setup are described in the [Sync Server README](../crates/mlocraft-server/README.md). The target iPhone interface is described in the [iOS implementation plan](../docs/IOS_IMPLEMENTATION_PLAN.md) and its [screenshot catalog](../docs/ios-reference/README.md).
