# Arquitectura

## Flujo de datos

```
Tu app ──POST /api/ingest/logs──▶ verify_ingest_key ──▶ logs::store
                                  (middleware)            │ valida el lote
                                                          ▼
                                                  IngestLogsJob  (cola)
                                                          │ guarda LogEntry
                                                          ▼
                                    ¿hay error/critical? ──▶ EvaluateAlertRules (cola)
                                                                     │ cuenta logs en la ventana
                                                                     ▼
                                                         aviso (webhook/Slack/correo) + fila en alerts_triggered
```

1. **Ingesta**: el middleware `verify_ingest_key` lee la API key (`Authorization: Bearer …` o `X-Ingest-Key`), calcula su SHA-256 y busca el proyecto por `api_key_hash`. Rechaza claves desconocidas (401) y proyectos pausados (403).
2. **Handler** `logs::store` valida el lote y despacha `IngestLogsJob`; responde `202` sin esperar a la base de datos.
3. **Job** `IngestLogsJob` inserta un `LogEntry` por evento. Si el lote trae `error` o `critical`, despacha `EvaluateAlertRules`.
4. **Job** `EvaluateAlertRules` revisa las reglas activas del proyecto; ver [alerts.md](alerts.md).
5. **Panel**: las páginas Inertia leen directamente de la base de datos.

## Estructura del código

| Ruta | Contenido |
| --- | --- |
| `src/app.rs` | Configuración de la aplicación: migraciones, auth, rutas, middleware |
| `src/routes/web.rs` | Rutas del panel (sesión + Inertia) |
| `src/routes/api.rs` | Rutas de la API (`/api/version`, `/api/ingest/logs`) |
| `src/http/handlers/` | Un módulo por recurso (`projects`, `alert_rules`, `log_entries`, `dashboard`, `sessions`, `registrations`, `project_api_keys`, `logs`, `integrations`, `integration_tests`) |
| `src/http/middleware/` | `ingest_auth` (API key) y `HandleInertiaRequests` (props compartidas) |
| `src/http/ingest.rs` | Tipos y validación del lote, hash y generación de API keys |
| `src/jobs/` | `IngestLogsJob` y `EvaluateAlertRules` |
| `src/models/` | `User`, `Project`, `LogEntry`, `AlertRule`, `AlertTriggered` |
| `database/migrations/` | Migraciones (solo hacia adelante) |
| `resources/js/` | Frontend React (ver [frontend.md](frontend.md)) |
| `tests/` | Tests de integración por área |

## Modelo de datos

| Tabla | Campos principales |
| --- | --- |
| `users` | `name`, `email` (único), `password` (hash) |
| `projects` | `name`, `slug` (único), `api_key_hash`, `environment`, `is_active` |
| `log_entries` | `project_id`, `level`, `message`, `context` (JSON), `occurred_at` |
| `integrations` | `name`, `channel` (`webhook`/`slack`/`email`), `webhook_url`, `email`, `is_enabled` |
| `alert_rules` | `project_id`, `name`, `level`, `threshold_count`, `window_minutes`, `integration_id` (opcional), `channel`/`webhook_url`/`email` (destino propio, anterior a las integraciones), `is_enabled` |
| `alerts_triggered` | `alert_rule_id`, `project_id`, `triggered_count`, `status` (`sent`/`failed`), `triggered_at` |

Las claves foráneas borran en cascada: al eliminar un proyecto se eliminan sus logs, reglas y alertas.

`log_entries` tiene índices por `(project_id, occurred_at)` y por `level`.

## Autenticación

- **Panel**: sesión con cookie (`auth.session::<Users<User>>()`). Las rutas protegidas usan el middleware `Authenticate`; el login usa `RedirectIfAuthenticated`.
- **API de ingesta**: API key por proyecto, sin sesión. La clave tiene el formato `thi_` + 40 caracteres aleatorios y **solo se guarda su hash SHA-256**; el valor en claro se muestra una vez al crear o regenerar.
- **API de lectura** (`/api/v1`): token personal (`thp_` + 40 caracteres, también solo su hash) en `Authorization: Bearer`. Es de solo lectura y ve únicamente los datos de su dueño. Lo valida el middleware `verify_api_token`.

## Propiedad de los datos

Cada **proyecto** y cada **integración** pertenece a un usuario (`user_id`, con borrado en cascada); los logs, reglas y alertas cuelgan de un proyecto. Todo el acceso pasa por `src/access.rs`:

- `ensure_owner(user, registro)` responde **404** (no 403) a lo que es de otra cuenta, para no revelar que existe.
- `project_ids(user)` da los proyectos del usuario y filtra panel, logs, estadísticas y API.
- El canal de tiempo real es `monitor.{user_id}`: cada cuenta solo escucha su propio monitor.

El aislamiento se prueba en `tests/tenancy.rs` y `tests/read_api.rs`.
