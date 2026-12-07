# MLoCraft Sync Server

Синхронизация остаётся экспериментальной. Перед реальным использованием на нескольких устройствах проверьте [H1 и M2 в реестре технического долга](../../docs/technical-debt.md); перед использованием PostgreSQL необходимо закрыть [H2: инициализация PostgreSQL](../../docs/technical-debt.md#h2-postgresql-initialization) и проверить запуск на реальной БД. Эти условия не блокируют несвязанную разработку прототипа.

Собственный легковесный backend-сервис синхронизации для MLoCraft, написанный на Rust (Axum, SQLx). Переиспользует `mlocraft-core` для валидации операций и консистентности рабочего пространства, исключая расхождения в логике между сервером и клиентами (iOS / Desktop / CLI).

## Возможности

- **Интеграция с `mlocraft-core`**: операции проверяются и накладываются через канонический core-движок (`Workspace::apply_remote_operation`).
- **Двусторонняя офлайн-синхронизация (Push / Pull / Snapshot)**:
  - Идемпотентность: повторная отправка одного и того же пакета операций безопасна и не дублирует данные.
  - Монотонный инкремент `server_cursor` для упорядочивания операций.
  - Автоматическое версионирование и сохранение актуальных v2-снимков (`WorkspaceSnapshot`).
- **Управление устройствами и безопасность**:
  - Привязка устройств (Device Pairing) с генерацией уникальных криптографических токенов.
  - Пароли учётных записей хешируются с солью через PBKDF2; токены устройств можно перевыпустить повторной привязкой.
  - Хранение токенов в виде SHA-256 хешей.
  - Возможность удалённого отзыва скомпрометированного устройства (`DELETE /api/v1/devices/{device_id}`).
- **Хранилище данных**:
  - PostgreSQL для продакшн-развёртывания в Docker.
  - Встроенный SQLite / In-Memory SQLite для мгновенных локальных тестов без внешних зависимостей.

---

## API-эндпоинты

### 1. Сервисные
- `GET /health` — проверка работоспособности сервиса.

### 2. Аутентификация и устройства
- `POST /api/v1/auth/register` — регистрация учётной записи (`username`, `password`).
- `POST /api/v1/auth/login` — вход и получение токена сессии.
- `POST /api/v1/devices/pair` — привязка нового устройства (`device_id`, `device_name`).
- `GET /api/v1/devices` — список активных устройств текущего аккаунта.
- `DELETE /api/v1/devices/:device_id` — отзыв доступа устройства.

### 3. Рабочие пространства и синхронизация
- `GET /api/v1/workspaces` — список рабочих пространств пользователя.
- `POST /api/v1/workspaces` — создание нового рабочего пространства (опционально с начальным v2 Workspace).
- `GET /api/v1/workspaces/:workspace_id/snapshot` — получение актуального полного v2-снимка.
- `POST /api/v1/workspaces/:workspace_id/push` — отправка пакета локальных операций (`OperationRecord`).
- `GET /api/v1/workspaces/:workspace_id/pull?cursor=...&limit=...` — получение дельты изменений после указанного курсора.

---

## Локальный запуск и тестирование

```bash
# Запуск тестов (использует in-memory SQLite, не требует запущенного PostgreSQL)
cargo test -p mlocraft-server

# Те же API-тесты на PostgreSQL (каждый тест создаёт свою схему)
MLOCRAFT_TEST_POSTGRES_URL="postgres://user:pass@localhost:5432/db" \
  cargo test -p mlocraft-server --test sync_api_tests

# Локальный запуск сервера с локальной SQLite БД
DATABASE_URL="sqlite://mlocraft_sync.db?mode=rwc" PORT=8080 cargo run -p mlocraft-server
```

---

## Настройки

| Переменная | По умолчанию | Назначение |
| :--- | :--- | :--- |
| `DATABASE_URL` | `sqlite://mlocraft_sync.db?mode=rwc` | SQLite или PostgreSQL (`postgres://...`) |
| `PORT` | `8080` | Порт HTTP-сервера |
| `MLOCRAFT_REGISTRATION` | `first-account` | Кто может зарегистрироваться: `first-account` — только пока на сервере нет ни одного аккаунта (владелец создаёт свой, после этого регистрация закрыта); `open` — любой; `closed` — никто |

Неверное значение `MLOCRAFT_REGISTRATION` останавливает запуск, чтобы опечатка не открыла регистрацию.

---

## Развёртывание в Docker на домашнем сервере (MacBook Air M1)

Сервис подготовлен к работе в связке с PostgreSQL 16 в Docker/OrbStack за Caddy или Cloudflare Tunnel (например, `sync.example.com`):

```bash
# Сборка и запуск контейнеров Sync API + PostgreSQL
export MLOCRAFT_DB_PASSWORD='replace-with-a-long-random-password'
docker compose -f docker-compose.sync.yml up -d --build

# Просмотр логов
docker compose -f docker-compose.sync.yml logs -f
```

Контейнер API слушает `127.0.0.1:8080` на хосте. Настройте HTTPS в Caddy или Cloudflare Tunnel и направьте его на этот порт. iOS и Desktop принимают HTTP только для `localhost` при локальной разработке. В Desktop откройте Options → Synchronization, укажите адрес сервера, имя пользователя и пароль, затем нажмите Connect this device. На iPhone откройте Settings → Synchronization и войдите в ту же учётную запись. Для существующих разных рабочих пространств сначала экспортируйте локальные данные: автоматическое слияние отдельных пространств пока не реализовано.
