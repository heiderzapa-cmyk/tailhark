# Desarrollo

## Requisitos

- Rust con edición 2024 (`rust-version = 1.99`) y el CLI `laravel` (opcional: `cargo run -- <comando>` lo sustituye).
- Node `^22.18`, `^24.11` o `>=26`.
- PostgreSQL accesible con las variables `DB_*` de `.env`.

## Configuración

```bash
cp .env.example .env
npm install
laravel migrate
```

Variables relevantes de `.env`:

| Variable | Uso |
| --- | --- |
| `APP_NAME` | Nombre que se muestra en el panel (por defecto `Laravel`; cámbialo a `Tailhark`) |
| `APP_URL` | URL base (por defecto `http://localhost:8000`) |
| `DB_CONNECTION` y `DB_*` | Conexión a PostgreSQL |
| `QUEUE_CONNECTION` | `database` por defecto; también `redis` o `sqs` |
| `SESSION_DRIVER` | `database` por defecto |

## Ejecutar

```bash
npm run dev
```

Lanza cuatro procesos: servidor (`cargo run`, puerto 8000, se recompila al cambiar `src/`), worker de la cola (`cargo run -- queue:work`), Reverb (`cargo run -- reverb:start`, puerto 8080) y Vite. Para producción:

```bash
npm run build
cargo build --release
```

y ejecuta además un worker (`queue:work`) como proceso permanente.

## Comandos útiles

| Comando | Qué hace |
| --- | --- |
| `laravel migrate` | Aplica migraciones pendientes |
| `laravel migrate:fresh --seed` | Reconstruye la base de datos local (**borra todo**) |
| `laravel db:seed` | Crea el usuario `test@example.com` / `password` (falla si ya existe) |
| `laravel route:list` | Lista las rutas |
| `laravel queue:work` | Procesa la cola |
| `laravel plans:set <email> <free\|pro\|team>` | Cambia el plan de una cuenta (ver [plans.md](plans.md)) |
| `laravel logs:prune` | Borra los logs más antiguos que la retención de cada plan (se ejecuta a diario con el scheduler) |

## Tests y calidad

```bash
cargo test                    # toda la suite
cargo test alerts             # filtrar por nombre
cargo clippy --all-targets    # lint de Rust (sin warnings)
cargo fmt                     # formato de Rust
npm run types:check && npm run check
```

Los tests usan la cola en modo `sync`, sesión y caché en memoria y reconstruyen la base de datos (`refresh_database`). **No los ejecutes apuntando a una base de datos con datos que quieras conservar.**

| Archivo | Cubre |
| --- | --- |
| `tests/ingest.rs` | Autenticación por key, validación del lote, encolado y guardado |
| `tests/alerts.rs` | Umbral, webhook y una alerta por ventana |
| `tests/projects.rs` | CRUD de proyectos y rotación de key |
| `tests/alert_rules.rs` | CRUD de reglas y aislamiento entre proyectos |
| `tests/monitor.rs` | Login, registro, monitor y filtros de logs |

## Migraciones

Son solo hacia adelante: no hay `down`. Una vez ejecutada una migración, **no la edites**; añade una nueva (por ejemplo `add_is_active_to_projects_table`). Mientras la aplicación no esté desplegada puedes editarla y reconstruir con `migrate:fresh`.

## Convenciones del proyecto

Están en [AGENTS.md](../AGENTS.md): handlers pequeños y orientados a recursos, modelos con su fábrica en el mismo archivo, tests HTTP con subsistemas simulados (`queue::fake`, `client::fake`) y trabajos probados directamente con `app.job(..)`.

## Limitaciones conocidas

- Registro abierto: cualquiera con acceso a `/register` puede crear una cuenta.
- Sin propietarios: todos los usuarios ven y editan todos los proyectos.
- Los webhooks de alerta fallidos no se reintentan y no van firmados.
- Un lote de ingesta es todo o nada: un evento inválido rechaza el lote entero.
- Los logs no tienen política de retención: la tabla `log_entries` crece sin límite.
- El gráfico y los contadores del monitor leen los eventos de las últimas 24 h directamente de la base de datos; con volúmenes muy altos conviene agregarlos en SQL o precalcularlos.
