# Tailhark

Monitor de logs para tus aplicaciones. Tus servicios envían eventos (`info`, `warning`, `error`, `critical`) a una API de ingesta con una API key; Tailhark los guarda, los muestra en un panel en tiempo casi real y avisa por webhook cuando un nivel supera un umbral.

Está hecho con **Laravel for Rust** (backend), **Inertia + React + TypeScript** (frontend), **Tailwind CSS v4** y **shadcn/ui**, sobre **PostgreSQL**.

## Qué incluye

- **API de ingesta** (`POST /api/ingest/logs`): lotes de hasta 500 eventos, autenticada por API key de proyecto. Procesa en segundo plano con una cola.
- **Monitor** (`/dashboard`): métricas de 24 h, gráfico de volumen por hora y nivel, proyectos más ruidosos, últimos logs y últimas alertas. Se actualiza en tiempo real por WebSocket (Reverb).
- **Explorador de logs** (`/logs`): búsqueda por texto y filtros por proyecto y nivel, con paginación.
- **Proyectos** (`/projects`): CRUD, estado activo/pausado, entorno y API key regenerable.
- **Integraciones** (`/integrations`): destinos de las alertas (Slack, correo o webhook) que se crean una vez, se prueban con un botón y se eligen desde las reglas.
- **Alertas**: reglas por proyecto (nivel, umbral, ventana en minutos; canal: webhook, Slack o correo) evaluadas tras cada lote con errores.
- **Cuentas de usuario**: registro, login con límite de intentos y cierre de sesión.

## Inicio rápido

Requisitos: Rust (edición 2024), Node `^22.18`, PostgreSQL.

```bash
cp .env.example .env          # y ajusta APP_NAME y las credenciales de DB_*
npm install
laravel migrate               # o: cargo run -- migrate
npm run dev                   # servidor + worker de cola + Reverb (WebSocket) + Vite
```

Abre <http://localhost:8000/register>, crea tu cuenta, crea un proyecto y copia su API key (solo se muestra una vez). Envía tu primer log:

```bash
curl -X POST http://localhost:8000/api/ingest/logs \
  -H "Authorization: Bearer thi_TU_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"events":[{"level":"error","message":"Payment failed","context":{"order":42}}]}'
```

> El worker de cola debe estar corriendo (`npm run dev` ya lo incluye); sin él, los logs se aceptan pero no se guardan.

## Documentación

| Documento | Contenido |
| --- | --- |
| [docs/architecture.md](docs/architecture.md) | Estructura del código, flujo de datos y modelo de datos |
| [docs/api.md](docs/api.md) | API de ingesta: autenticación, formato, límites y errores |
| [docs/alerts.md](docs/alerts.md) | Integraciones, cómo se evalúan y disparan las alertas, y el formato del webhook |
| [docs/realtime.md](docs/realtime.md) | WebSockets con Reverb: eventos, canal, cliente y latencia |
| [docs/plans.md](docs/plans.md) | Planes, límites y cómo se aplican |
| [docs/billing.md](docs/billing.md) | Cobro de suscripciones con Stripe: configuración, webhooks y paso a producción |
| [mcp/README.md](mcp/README.md) | Servidor MCP: un asistente de IA lee tus logs, alertas y salud de proyectos |
| [clients/laravel](clients/laravel/README.md) | Paquete de Composer `tailhark/laravel`: envía los logs de una app Laravel (PHP) con 2 variables de entorno |
| [docs/laravel-client.md](docs/laravel-client.md) | La misma integración hecha a mano, con un handler de Monolog |
| [docs/frontend.md](docs/frontend.md) | Páginas Inertia, componentes shadcn/ui, tema y convenciones |
| [docs/development.md](docs/development.md) | Entorno, comandos, tests, migraciones y limitaciones conocidas |
| [bruno/](bruno/README.md) | Colección de [Bruno](https://www.usebruno.com) para probar todos los endpoints |

## Licencia

MIT. Consulta [LICENSE.md](LICENSE.md).
