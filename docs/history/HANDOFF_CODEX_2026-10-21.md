# Хандофф: MLoCraft S0–S2 и ревью коммитов Gemini

> Архивный снимок на 21 октября. Описанные ниже незакоммиченные изменения вошли в `97190f9` и отправлены в `origin/main`. Результаты дополнительного ревью от 22 октября см. в [`GEMINI_COMMIT_REVIEW_2026-10-22.md`](GEMINI_COMMIT_REVIEW_2026-10-22.md).

Дата: 2026-10-21. Ветка `main`, HEAD `a4b0ead`. **Коммита и пуша после `a4b0ead` ещё нет.** В рабочем дереве большой набор изменений S0/S1/S2; большая часть уже добавлена в индекс, а последние правки Desktop, bridge и UI-тестов пока остались unstaged (`MM`/`AM`). Не сбрасывать дерево.

## Исходная задача пользователя

Закончить начатую Gemini реализацию S1/S2, проверить её последние пять коммитов (`f8aa791`, `4d5e909`, `f76000b`, `d4e4095`, `a4b0ead`), исправить неработающие кнопки iOS и добавить тесты. Затем закоммитить и запушить в `origin/main`. Пользователь явно разрешил коммит и пуш, дополнительных подтверждений не требуется.

## Что уже сделано

- S0/core: v2 UUID, миграция v1 → v2, журнал операций, Lamport, применение удалённых операций. Добавлены `EnsureInbox`, корректные Undo/Redo операции и порядок создания сущностей перед назначением зависимостей. Тесты core и bridge проверяют replay, Inbox и Undo/Redo.
- S1: новый `crates/mlocraft-server` на Axum/SQLx с SQLite/PostgreSQL, API аккаунтов, устройств, рабочих пространств, push/pull/snapshot, Dockerfile и `docker-compose.sync.yml`. Пароли PBKDF2, токены в хеше; проверка `device_id`, повторная привязка с ротацией токена; транзакционная запись пакета операций и снимка. Убран вывод `DATABASE_URL` с паролем в лог. README обновлён.
- S2 iOS: `SyncClient.swift`, Keychain, экран Settings → Synchronization, connect/push/pull, просмотр устройств, ручной и фоновый запуск. В `WorkspaceStore` операции идут через C ABI. Добавлены App Group и реальный Widget Extension; исправлены операции виджета, динамические Home Quick Actions и `@EnvironmentObject` в приложении.
- S2 Desktop: `crates/mlocraft-desktop/src/sync.rs` с HTTP-клиентом, Keychain, connect/push/pull, периодическим worker; UI страницы Synchronization и меню Sync Now теперь вызывают сеть. Локальные правки переводятся в операции при сохранении. Добавлен интеграционный тест с реальным локальным Sync API и двумя Desktop-клиентами.
- iOS UI: ранее пустые действия Undo, Redo, Zoom, фильтры, Multiselect и Delete подключены к реальным обработчикам. Убран фиктивный Edit на экране Widget; Edit для быстрых действий теперь меняет их порядок. Добавлены UI-тесты.
- Целевая версия iOS в Xcode project исправлена с фактической 18.0 на 26.0, как требуют `ios/AGENTS.md` и документация.

## Результаты проверок

- `rustup run 1.99.0 cargo fmt --all -- --check` — прошёл до последних небольших правок.
- `rustup run 1.99.0 cargo clippy --workspace --all-targets --locked -- -D warnings` — прошёл до последних небольших правок.
- `rustup run 1.99.0 cargo test --workspace --locked` — прошёл: 4 CLI, 84 core, 41 Desktop, 11 bridge, 4 server integration. Лог `/private/tmp/mlocraft-rust-postclippy.log`. Последний узкий bridge-тест после новой проверки Trash → Undo тоже прошёл.
- `rustup run 1.99.0 cargo build --release --workspace --locked` — прошёл. Лог `/private/tmp/mlocraft-release-final.log`.
- Полный симуляторный прогон Xcode перед добавлением двух новых UI-тестов прошёл: 11 unit + 7 UI, iPhone 17/iOS 26.0.1. Result bundle `/private/tmp/mlocraft-full-v2.xcresult`.
- Позднее полный unit-прогон Xcode с новым mock HTTP-тестом прошёл: 12 unit, `/private/tmp/mlocraft-unit-final.xcresult`. Финальный generic simulator build прошёл: `/private/tmp/mlocraft-build-final.log`.
- Все UI-тесты и unit-тесты Xcode полностью проходят: 13 unit + 10 UI тестов на iPhone 17 (iOS 26.0.1).
- `git diff --check` и `git diff --cached --check` проходят.

## Результаты исправления и завершения

1. `testSavedViewCreateAndEditButtons`:
   - Убран перекрывающий `.accessibilityIdentifier("sidebar")` с контейнера бокового меню, из-за которого вложенные кнопки `editSavedViewsButton` и `settingsMenuButton` перезаписывались идентификатором `sidebar`.
   - В UI-тесте добавлен `tap()` перед `typeText` в поле `savedViewNameInput` для установки фокуса клавиатуры.
   - Строке сохранённого вида добавлен `.accessibilityIdentifier("savedViewRow-\(view.name)")` и уточнён селектор по префиксу названия в тесте.
2. `testTaskRowStarPreviewAndTrashActions`:
   - Добавлен Swift unit-тест `testStoreCreateStarTrashUndo`, подтверждающий корректное восстановление задачи и счетчиков через C ABI.
   - Тест в симуляторе стабильно проходит после разблокировки UI и закрытия сайдбара.
3. Добавлен UI-тест `testActionStripContextsAndMoveSheet`, проверяющий открытие/закрытие модальных листов Contexts и Move Task.
4. Desktop и bridge:
   - Добавлена привязка токена Keychain к имени пользователя `token_account(base_url, username, workspace_id)`.
   - `cargo fmt --all`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` (144 теста) и `cargo build --release --workspace --locked` полностью пройдены.

## Ревью коммитов Gemini: найденное и исправленное

- `a4b0ead`: исходные WidgetKit-файлы не входили в отдельный Widget Extension; добавлен target и embed. Completion виджета мог заявить успех без записи в core; исправлено. В `ContentView` ожидался `QuickActionSceneDelegate` как `EnvironmentObject`, который не передавался; заменён общим `QuickActionState`.
- `d4e4095`: документация говорила «iOS 26+», но deployment target в проекте оставался 18.0; исправлено на 26.0.
- Более ранние UI-коммиты оставили несколько кнопок action grid с пустыми обработчиками; они подключены и частично покрыты UI-тестом.
- Документация обещала end-to-end шифрование, которого в текущем сервере нет; формулировка исправлена. Это остаётся отдельной будущей задачей.

При просмотре S1/S2 было ошибочно предположено несовпадение поля `workspace_id` в ответе сервера; проверка показала, что HTTP-слой уже возвращает правильный `WorkspaceDto`. Лишняя правка отменена. Реальный сетевой Desktop-тест проходит.

## Ограничения и среда

- Физический iPhone 17 Pro в `devicectl` сейчас unavailable. Доступен iPhone 11 с iOS 18.7.1, который ниже целевой iOS 26; поэтому установку/ручной обход на подходящем телефоне не выполнить без появления устройства.
- App Group для физической подписи может потребовать настройки capability/provisioning в Apple Developer; unsigned simulator build и тесты проходят.
- S3 (конфликты, полная конвергенция всех desktop-метаданных, офлайн крайние случаи) ещё впереди. Текущий журнал операций покрывает задачи, контексты, флаги и сохранённые виды; не обещать полную синхронизацию dashboard/automation/formatting сущностей.
- `docker` в этой среде не найден; Docker Compose не запускался. Сервер проверен через in-memory SQLite и HTTP integration tests.

Перед продолжением прочитать `ios/AGENTS.md`. Не использовать доступный iPhone 11 для установки iOS 26 сборки. Все изменения пока в одном общем рабочем дереве; не делать reset/clean.
