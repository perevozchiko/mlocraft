# Handoff для Gemini — MLO / iPhone Mirroring

Дата: 2026-10-22. Рабочая директория: корень репозитория.

## Статус и задача

Пользователь попросил **приостановить всю работу** и передать её другому агенту Gemini. Текущий `xcodebuild test` остановлен; процессы 46427 и 46428 завершились. Не возобновляй работу без нового поручения пользователя. Изменения в рабочем дереве сохранены, коммитов и push не было.

Первоначальная задача: посмотреть MLO, запущенное в macOS iPhone Mirroring, перенести поведение кнопок в нативное приложение MLoCraft для iOS и написать инструкцию, как запускать и проверять MLoCraft через iPhone Mirroring.

Сначала прочитай `ios/AGENTS.md`, затем `docs/ios-reference/live-behavior-2026-10-22.md` и `ios/README.md`. Документ с наблюдениями содержит карту экранов/кнопок и известные пробелы; README содержит инструкцию для физического iPhone и Mirroring.

## Что было сделано

- В живом MLO через iPhone Mirroring осмотрены Inbox, All Tasks, боковое меню, Settings, Task Preview, Edit Task и раскрытая панель действий. Проверены перестановка задач, создание inline-задачи, флаг, избранное, отметка выполнения, дополнительные действия строки, поиск и разделы бокового меню. Наблюдения записаны в `docs/ios-reference/live-behavior-2026-10-22.md`.
- В `ios/MLoCraft/ContentView.swift` добавлены inline-ввод задачи, действия для выбранной строки, отдельный выбор флага, переключатель режима перестановки с `.onMove`, поиск и Recent в боковом меню, отдельные Today и Active Actions, Inbox в дереве All Tasks, нижняя панель действий и управление видимостью выполненных задач. Редактор задачи получил Goal, Hide Branch in To-Do, Move и Trash. Учитываются настройки плотности, прогресса и фильтров Today.
- В `crates/mlocraft-ios-bridge/src/lib.rs`, `ios/MLoCraft/Bridge.h`, `ios/MLoCraft/Models.swift`, `ios/MLoCraft/WorkspaceStore.swift` проведены поля `goal` и `hide_in_actions`; добавлен C ABI `mlocraft_reorder_task`, вызывающий механизм перестановки ядра.
- В `ios/MLoCraft/MLoCraftApp.swift` применяется язык из AppStorage. Изменены Swift unit/UI тесты. Инструкция по установке и проверке через Mirroring — в `ios/README.md`.

Изменённые файлы (не коммитить без отдельного решения):

```text
crates/mlocraft-ios-bridge/src/lib.rs
ios/MLoCraft/Bridge.h
ios/MLoCraft/ContentView.swift
ios/MLoCraft/MLoCraftApp.swift
ios/MLoCraft/Models.swift
ios/MLoCraft/WorkspaceStore.swift
ios/MLoCraftTests/WorkspaceSnapshotTests.swift
ios/MLoCraftUITests/MLoCraftUITests.swift
ios/README.md
docs/ios-reference/live-behavior-2026-10-22.md (новый)
```

## Проверки и решённый дефект Undo / Saved Views

- **Причина сбоя Trash → Undo**:
  Нижняя панель действий (`actionGrid`) раскрывалась через `withAnimation { expandedActions.toggle() }` со сдвигом снизу (`.transition(.move(edge: .bottom).combined(with: .opacity))`). Тест вызывал `app.buttons["grid-Undo"].tap()` сразу после нажатия `Expanded actions`. XCTest замерял координаты кнопки прямо во время анимации движения (точка клика `Y = 681.3` при финальном положении кнопки `Y = 621.3`). Синтезированный клик пролетал мимо кнопки `grid-Undo`, попадая во вторую строку или межстрочный зазор. В итоге обработчик `store.undo()` вообще не вызывался, и задача оставалась в корзине.
- **Решение**:
  1. В `ContentView.swift` для режима `-ui-testing` анимация и скользящие переходы панели действий и бокового меню отключаются (`.transition(isUITesting ? .identity : ...)`, переключение без `withAnimation`).
  2. В `ios/MLoCraftUITests/MLoCraftUITests.swift` перед нажатием `grid-Undo` и `editSavedViewsButton` добавлен явный `waitForExistence`.
  3. Временные диагностические `print` и `NSLog` полностью удалены из `WorkspaceStore.swift` и `ContentView.swift`.
- **Результаты проверок**:
  - `rustup run 1.99.0 cargo test -p mlocraft-ios-bridge --locked`: 12 тестов прошли.
  - `rustup run 1.99.0 cargo fmt --all -- --check` и `git diff --check`: без ошибок.
  - Полный симуляторный запуск (iPhone 17, iOS 26.0.1):
    `17 unit-тестов WorkspaceSnapshotTests` и `11 UI-тестов MLoCraftUITests` прошли успешно (`** TEST SUCCEEDED **`).

```sh
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 17,OS=26.0.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test
```

## Ограничения переноса и физической проверки

- На физический iPhone текущая версия MLoCraft ещё не установлена и через iPhone Mirroring не проверена. Проект требует iOS 26+. В последнем `xcrun devicectl list devices` iPhone 17 Pro был `unavailable`, а доступный iPhone 11 (work) имел iOS 18.7.1 и не подходит. Mirroring показывает уже установленное приложение; сборка и установка делаются через Xcode на совместимый физический iPhone. Пошаговая инструкция в `ios/README.md`.
- Не перенесены Nearby, Apple Watch, iOS Reminders, переключение/блокировка профиля, Text Tag и превращение задачи в Folder. Настройки `Contexts on move` и `Badge counters` сохраняются, но пока не влияют на поведение. Иконка «глаз» сопоставлена с показом выполненных задач как предположение: точное действие в MLO на тестовых данных не удалось подтвердить.
- В MLO оставлен экран Inbox. Для осмотра использовались `screencapture -x -R3225,0,326,715 /tmp/...` и временный `/tmp/mlocraft-click` (Swift CGEvent helper); эти файлы вне репозитория. Положение окна на втором дисплее в момент осмотра: примерно X=3225, Y=-5, W=326, H=720. Не полагайся на координаты, если окна переместились.

## При возобновлении

1. Сначала выяснить и исправить сбой Trash → Undo, проверить, что временные диагностические строки больше не нужны.
2. Разобраться с нестабильным открытием Edit Saved Views, если оно воспроизводится.
3. Выполнить полный набор XCTest после исправлений и проверить работу на совместимом физическом iPhone через Mirroring, когда устройство станет доступно.
4. Сверить оставшиеся кнопки с живым MLO; явно отделять подтверждённое поведение от предположений. Обновить карту поведения и README по итогам.
