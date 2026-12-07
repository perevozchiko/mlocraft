# MLoCraft — хандофф для Gemini / Claude Sonnet

Срез состояния: **21 октября 2026**. Рабочий каталог: корень репозитория. Это самостоятельный staging-репозиторий публичной версии. Текущая ветка `main`.

## Что уже реализовано

### Rust: core, Desktop и CLI

- `mlocraft-core` хранит и проверяет версионированный JSON workspace (`FILE_VERSION = 1`): дерево задач и проектов, Inbox, контексты, флаги, зависимости, повторы, напоминания, фильтры и сохранённые виды, сортировку, правила оформления, дашборды, автоматизации, отчёты, архив/корзину и резервные копии. Запись проходит через валидацию и атомарное сохранение.
- `mlocraft-desktop` — рабочее приложение на `egui` с деревом, вкладками, инспектором, клавиатурными действиями, видами, дашбордами и редакторами основных функций core.
- `mlocraft-cli` поддерживает просмотр, поиск, создание, завершение, повторное открытие, удаление, экспорт и архивирование, включая JSON-вывод и inline-синтаксис.
- Кроссплатформенный Rust CI задан в `.github/workflows/ci.yml` для macOS (Apple Silicon и Intel), Linux и Windows. Локально проверена macOS Apple Silicon.

### iOS-клиент (P0, P1 и начало I4)

- `ios/MLoCraft.xcodeproj` — SwiftUI-приложение для iPhone (целевая ОС — **iOS 26+**, `TARGETED_DEVICE_FAMILY = 1`; iPad исключён из скоупа разработки и не актуален); `crates/mlocraft-ios-bridge` — статическая Rust-библиотека с C ABI к общему core. `WorkspaceStore` владеет одним handle, сериализует изменения и получает DTO-снимок для SwiftUI. SwiftUI не переписывает правила предметной модели.
- Локальный `Application Support/workspace.json`: загрузка, валидируемые атомарные сохранения, `.bak`; повреждённый основной файл не подменяется молча. Есть предварительная проверка и подтверждение импорта JSON, экспорт через Share Sheet и явное восстановление `.bak`.
- **UI и навигация:** Боковое меню (`All Tasks`, `Inbox`, `Today`, `Projects`, сохранённые виды), дерево с раскрытием веток, поисковый фильтр, выделение строки, контекстная нижняя панель и sheet-редакторы по референсам `0212`–`0242`.
- **Редактор задачи (P0 + P1):**
  - Заголовок, заметка, даты начала и срока.
  - Контексты (мультивыбор, добавление нового контекста на лету).
  - Флаги (выбор, добавление стандартных флагов).
  - Важность (0–100), срочность (0–100), звезда, очки усилий (effort points).
  - Режим проекта: Sequential (последовательный) vs Parallel (параллельный).
  - Редактор повторов (Recurrence): Daily, Weekly, Monthly, Yearly, After-completion; интервалы; условия окончания (бессрочно, N раз, до даты).
  - Редактор зависимостей (Dependencies): выбор блокирующих задач, режим Any/All, задержка в днях (delay days).
- **Редактор сохранённых видов (`SavedViewsSheet` по `IMG_0225.PNG`):**
  - Список видов, создание нового вида, редактирование имени/группы/режима «только следующие действия» (`only_next_actions`), удаление.
- **Иерархия настроек (`SettingsSheet` по `IMG_0226`–`IMG_0231`, `IMG_0237`–`IMG_0241`):**
  - General (Язык интерфейса, политика контекстов при переносе, выбор интервала Snooze 5–1440 мин).
  - Views & Appearance (настройки блока «Сегодня», счетчики видов «Активные / Всего», оформление списка).
  - Data & Maintenance (Статистика задач, очистка корзины, архивирование завершенных задач, экспорт, бэкап и восстановление).
- **Quick Capture и разбор относительных дат:**
  - Форма быстрого ввода с чистым предпросмотром через DTO core.
  - Поддержка inline-токенов (`@Context`, `due:YYYY-MM-DD`, `start:YYYY-MM-DD`, `!star`, важность/срочность) и относительных выражений (`today`, `tomorrow`, `mon`..`sun`, `in N days`, `15:30`, `5pm`).
  - Быстрые пресеты времени напоминания (+5m, +10m, +1h, +4h, +1d, +1w).
- **Системная интеграция уведомлений (I4):**
  - Локальные напоминания через `UNUserNotificationCenter`.
  - Регистрация категории `TASK_REMINDER` с интерактивными действиями `Complete` и `Snooze`.
  - Делегат `TaskNotificationManager` обрабатывает `SNOOZE_ACTION` (планирует повтор с длительностью из настроек), `COMPLETE_ACTION` (завершает задачу) и открытие задачи по нажатию.
- **Home Screen Quick Actions & Настройки 3D Touch (`IMG_0232.PNG`):**
  - Три статических действия: «Добавить во Входящие», «Добавить напоминание», «Открыть Входящие» с поддержкой холодного и тёплого запуска.
  - Экран `3D Touch` в настройках приложения с перечнем действий, описанием и кнопкой Edit.
- **WidgetKit & Интерактивные виджеты (`IMG_0233.PNG`):**
  - `WidgetDataManager`: подготовка легковесного снимка `WidgetData` (`todayTasks`, `inboxTasks`, счетчики активных, просроченных и завершенных задач, контексты, флаги). Автоматическое обновление снимка и вызов `WidgetCenter.shared.reloadAllTimelines()` при каждом изменении в `WorkspaceStore`.
  - Семейства виджетов Home Screen и Lock Screen:
    - `.systemSmall`: крупный счетчик Today, индикатор просроченных задач и следующее действие с контекстом.
    - `.systemMedium`: заголовок с бейджами, интерактивные чекбоксы `Button(intent: CompleteTaskIntent)` для мгновенного завершения задач из виджета, метки контекстов и звездочки.
    - `.systemLarge`: расширенная повестка дня с заметками и интерактивным завершением.
    - Lock Screen `.accessoryCircular`, `.accessoryRectangular`, `.accessoryInline`: быстрый прогресс и показ следующей задачи на экране блокировки.
    - Виджет `Inbox` (`.systemSmall`, `.systemMedium`) и виджет быстрых действий `QuickActionsWidget` с круглыми кнопками по референсу `IMG_0233.PNG`.
  - Экран `Widget` в настройках с круглыми кнопками действий, живым переключаемым предпросмотром виджетов (Today / Inbox / Quick Actions) и кнопкой принудительного обновления таймлайнов.
- **App Intents и Siri Shortcuts:**
  - `AddTaskIntent`: создание задачи из Siri и Shortcuts с параметрами (название, заметка, срок, звезда, напоминание).
  - `CompleteTaskIntent`: интерактивное завершение задачи из виджетов и шорткатов.
  - `OpenInboxIntent`, `OpenTodayIntent`, `QuickCaptureIntent`: быстрый переход в соответствующие разделы.
  - `MLoCraftShortcuts`: системный `AppShortcutsProvider` с естественными голосовыми фразами для Siri на русском и английском языках.
  - Поддержка схемы URL `mlocraft://` (`mlocraft://inbox`, `mlocraft://today`, `mlocraft://quick-capture`).
- **Desktop ↔ iOS Fixture Round-Trip Validation:**
  - Написаны и проверены сквозные тесты (в Rust `desktop_ios_fixture_round_trip_preserves_desktop_metadata` и в Swift `testDesktopIOSFixtureRoundTripPreservesDesktopMetadata`) на `ios/Fixtures/demo-workspace.fixture.json`.
  - Подтверждено: редактирование с iOS сохраняет 100% метаданных Desktop (дашборды, автоматизации, правила оформления, счетчики ID) без потерь.

## Целевая платформа и ограничения

> [!IMPORTANT]
> **Целевое устройство:** исключительно **iPhone** (форм-фактор телефона). Поддержка iPad не актуальна и исключена из скоупа проекта (`TARGETED_DEVICE_FAMILY = 1`).
> **Целевая версия ОС:** **iOS 26+** (сборка и тестирование ориентированы на iOS 26+ / симулятор `iPhone 17`, `OS: 26.0.1`).

## Текущие ограничения и следующий порядок работ

1. **Проверка на физическом iPhone:**
   - Проверить локальную сборку и UX на реальном iPhone с iOS 26+ (настройка профиля подписи и запуск).
2. **Подготовка к синхронизации (S0–S4):**
   - Переход на UUID (миграция v1 → v2), журнал операций и Sync API на домашнем сервере (начинать только после полной стабилизации локального UX на iPhone).

## Проверка текущей сборки

- `cargo test --workspace --locked` — **успешно**, 128 тестов: core 76, desktop 39, CLI 4, iOS bridge 9.
- `cargo fmt --all -- --check` и `cargo clippy --workspace --all-targets --locked -- -D warnings` — **успешно**.
- `xcodebuild ... test` — **успешно**, 15 Swift unit- и UI-тестов (10 unit-тестов `MLoCraftTests`, включая snapshot generation, optimistic completion и App Intents metadata; 5 UI-тестов `MLoCraftUITests`, включая навигацию по виджетам и 3D Touch) на симуляторе `iPhone 17` (iOS 26.0.1).

## Команды запуска тестов

```sh
# Rust тесты и проверки
cargo test --workspace --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings

# Xcode тесты на iPhone 17 (iOS 26.0.1)
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 17,OS=26.0.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test

# Xcode тесты на iPhone 16 Pro (iOS 18.3.1)
xcodebuild -project ios/MLoCraft.xcodeproj -scheme MLoCraft \
  -destination 'platform=iOS Simulator,arch=arm64,name=iPhone 16 Pro,OS=18.3.1' \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES CODE_SIGNING_ALLOWED=NO test
```
