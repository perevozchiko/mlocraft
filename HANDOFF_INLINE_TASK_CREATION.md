# Хандофф: Создание задач по плюсу на уровне Inbox и быстрый ввод по Enter

**Дата:** 22 октября 2026
**Ветка:** `main`
**Каталог:** корень репозитория
**Статус:** реализация и проверки завершены.

---

## 1. Суть проблемы (по референсам пользователя)

Пользователь указал на два ключевых отличия от оригинального MyLifeOrganized (MLO iOS):

1. **Создание задач на уровне с папкой Inbox (Root Level Tasks)**:
   - *Референс MLO (картинка 1)*: В виде «All Tasks» при нажатии на `+` в нижней панели новая задача создаётся на корневом уровне — на одной высоте/уровне с папкой `<Inbox>` (как сосед/sibling), а не внутри неё.
   - *В нашем приложении (картинка 2)*: При завершении редактирования задача «улетала» внутрь папки `<Inbox>`, из-за чего Inbox разворачивался и задачи оказывались внутри него с отступом.
2. **Непрерывный ввод цепочки задач по нажатию Enter (Rapid Entry)**:
   - *Референс MLO*: После ввода названия задачи и нажатия клавиши `Enter` (Return) задача создаётся, фокус ввода автоматически переходит на следующую строку для ввода второй задачи, снова `Enter` — третья задача и так далее. Если нажать `Enter` на пустом названии — ввод завершается.
   - *В нашем приложении*: Нажатие `Enter` или `Save` сохраняло одну задачу и полностью закрывало строку создания.

---

## 2. Что сделано

### 2.1. Исправление логики уровня Inbox vs Root в Rust Bridge (`crates/mlocraft-ios-bridge`)
- **Устранение жесткого перенаправления в Inbox**:
  В `mlocraft_create` ранее была строка:
  ```rust
  let parent = if parent == 0 && kind == TaskKind::Task {
      Some(ws.ensure_inbox())
  } else if parent == 0 {
      None
  } ...
  ```
  Из-за этого любая задача с `parent == 0` принудительно помещалась внутрь `<Inbox>`, делая невозможным создание корневых задач (sibling к `<Inbox>`).
  Изменено: `parent == 0` теперь означает `None` (корневой уровень дерева `ws.roots`). Для добавления в Inbox передается явный идентификатор Inbox (`ws.ensure_inbox()` или `store.snapshot.inbox`).
- **Добавлена функция `mlocraft_create_task` с поддержкой порядка (`after_id`) и возвратом ID**:
  ```rust
  pub unsafe extern "C" fn mlocraft_create_task(
      handle: *mut Handle,
      parent: u64,
      kind: u32,
      title: *const c_char,
      after_id: u64,
      out_id: *mut u64,
      out_error: *mut *mut c_char,
  ) -> bool
  ```
  Если передан `after_id > 0` и он не равен `parent`, новая задача позиционируется сразу после `after_id` через `ws.reorder_or_reparent_tasks(&[new_id], TaskId(after_id), DropPosition::After)`.
  Возвращает `out_id` созданной задачи.
- Старая функция `mlocraft_create` сохранена для обратной совместимости и вызывает `mlocraft_create_task(handle, parent, kind, title, 0, &mut out_id, out_error)`.
- Значение `parent == UINT64_MAX` явно означает создание внутри Inbox, даже если папки ещё нет; `parent == 0` сохраняет смысл корня.
- Добавлен Rust-тест `test_create_task_root_and_sibling_ordering` (проверяет корневой уровень без залетания в Inbox, а также корректность последовательного порядка через `after_id`). Все 13 unit-тестов `crates/mlocraft-ios-bridge` проходят успешно (`cargo test -p mlocraft-ios-bridge`).

### 2.2. Обновление C-заголовка и Swift Store
- **`ios/MLoCraft/Bridge.h`**:
  - Объявлен `mlocraft_create_task`.
- **`ios/MLoCraft/WorkspaceStore.swift`**:
  - Добавлен метод:
    ```swift
    @discardableResult
    func createTask(title: String, kind: TaskKind = .task, parent: UInt64? = nil, afterID: UInt64? = nil) -> UInt64?
    ```
  - Сохранён метод `create(title: String, kind: TaskKind = .task, parent: UInt64 = 0) -> Bool` для совместимости.

### 2.3. Реализация непрерывного ввода задач по Enter (`ios/MLoCraft/ContentView.swift`)
- **Обработка `Enter` в строке создания задачи (`inlineTaskRow`)**:
  - На `TextField("New task")` выставлен `.submitLabel(.return)` и `.onSubmit { submitInlineTask() }`.
  - Кнопка «Save» вызывает `saveInlineTask()`, которая сохраняет текущую задачу и закрывает ввод (не ломая существующие UI-тесты, полагающиеся на таб по `saveInlineTask`).
- **Метод `submitInlineTask()`**:
  - Если заголовок не пустой:
    1. Создаёт задачу через `store.createTask(title: title, parent: inlineParent, afterID: inlineAfterID)`.
    2. Очищает строку ввода: `inlineTitle = ""`.
    3. Обновляет `inlineAfterID = newID` (чтобы следующая строка встала сразу за только что созданной).
    4. Оставляет `inlineAdding = true` и асинхронно через `Task { inlineFocused = true }` удерживает фокус клавиатуры на новом поле ввода.
  - Если заголовок пустой (пользователь нажал Enter на пустом поле):
    - Завершает создание: `inlineAdding = false`, `inlineFocused = false`, `inlineAfterID = nil`.
- **Иерархия и отступы**:
  - Расчёт отступа `depth` в `ForEach(rows)`:
    - Для создания подзадачи (`[++]`): `depth = inlineParent == row.id ? row.depth + 1 : row.depth`.
    - Для соседней задачи (`[+]`): `depth = row.depth`.

---

## 3. Результат проверки

- Старые unit-тесты адаптированы к созданию корневых задач и проверке только видимых задач после удаления.
- На пустом workspace первое добавление из Inbox создаёт задачу внутри Inbox; добавление из All Tasks создаёт задачу рядом с Inbox.
- Исправлены пропущенные поля редактора в Rust-команде и снимке: тип задачи, текстовые теги и оценка времени.
- Вставка копии задачи под выбранную задачу или после неё выполняется атомарно с одним шагом Undo.
- Rust: `cargo test --locked -p mlocraft-core` — 84 теста; `cargo test --locked -p mlocraft-ios-bridge` — 13 тестов.
- iOS Simulator (iPhone 17 Pro, iOS 26.0): `MLoCraftTests` — 25 тестов; полный набор `MLoCraftUITests` — 12 тестов. Сценарии создания в Inbox и непрерывного ввода по Enter прошли.

---

## 4. Основные затронутые файлы

- `crates/mlocraft-core/src/lib.rs`
- `crates/mlocraft-ios-bridge/src/lib.rs`
- `ios/MLoCraft/Bridge.h`
- `ios/MLoCraft/WorkspaceStore.swift`
- `ios/MLoCraft/ContentView.swift`
- `ios/MLoCraft/Models.swift`
- `ios/MLoCraftTests/WorkspaceSnapshotTests.swift`
- `ios/MLoCraftUITests/MLoCraftUITests.swift`
- `HANDOFF_INLINE_TASK_CREATION.md` (этот файл)
