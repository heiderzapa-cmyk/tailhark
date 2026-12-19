# Frontend

React 19 + TypeScript + Inertia v3, estilos con Tailwind CSS v4 y componentes de [shadcn/ui](https://ui.shadcn.com) (estilo `new-york`, color base `neutral`, iconos `lucide`). El empaquetado usa Vite Plus.

## Páginas

Cada página corresponde a un `inertia::render("Nombre", props!{…})` del backend y vive en `resources/js/pages/`.

| Página | Ruta | Props principales |
| --- | --- | --- |
| `auth/Login` | `/login` | — |
| `auth/Register` | `/register` | — |
| `Dashboard` | `/dashboard` | `stats`, `series`, `recent_logs`, `recent_alerts`, `top_projects`, `projects`, `selected_project` |
| `Logs/Index` | `/logs` | `logs` (paginado), `projects`, `filters` |
| `Projects/Index` | `/projects` | `projects` (con `logs` y `errors` de 24 h) |
| `Projects/Create` | `/projects/create` | `environments` |
| `Projects/Show` | `/projects/{id}` | `project`, `stats`, `series`, `recent_logs`, `rules`, `integrations` |
| `Integrations/Index` | `/integrations` | `integrations` (con `rules_count`) |
| `Projects/Edit` | `/projects/{id}/edit` | `project`, `environments` |

Props compartidas en todas las páginas (`HandleInertiaRequests`): `name`, `status` y `auth.user`.

**Mensajes flash**: tras guardar, el backend usa `inertia::flash("toast", …)`; `AppLayout` lo muestra con Sonner. La API key recién creada llega como flash `api_key` y solo existe en esa respuesta.

## Estructura

```
resources/js/
├── app.tsx              Entrada de Inertia
├── pages/               Páginas (una por render)
├── layouts/app-layout   Barra lateral, cabecera, menú de usuario, toasts
├── components/          Componentes propios (StatCard, LogsChart, LogsTable, LevelBadge, RuleDialog…)
│   └── ui/              Componentes shadcn/ui generados
├── lib/                 utils (cn), format (fechas/números), theme (modo oscuro)
└── types/               Tipos compartidos con las props de Rust
```

Cada página autenticada asigna su layout con `Pagina.layout = withAppLayout`.

## Convenciones

- Enlaces internos con `<Link>` de Inertia; formularios con `<Form>` (gestiona CSRF, errores y `processing`).
- Tras `POST/PUT/DELETE` el backend redirige; los errores de validación vuelven al formulario automáticamente.
- Las props de cada página están tipadas a mano para coincidir con el `props!` de Rust: si cambias una, actualiza la otra.
- Tema: variables CSS en `resources/css/app.css` (`:root` y `.dark`). El modo oscuro se guarda en `localStorage` y se aplica antes de pintar con un script en `resources/views/app.html`. Colores de nivel: `components/level-badge.tsx`; colores del gráfico: `--chart-1…4`.
- Tiempo real: el hook `useLiveMonitor` (`hooks/use-live-monitor.ts`) escucha el canal privado `monitor` con Echo y, al llegar `LogsIngested` o `AlertFired`, recarga solo las props de datos (`only`), agrupando ráfagas (800 ms). Si el WebSocket cae, hace polling cada 15 s hasta reconectar. Lo usan `Dashboard`, `Logs/Index` y `Projects/Show`.

## Añadir componentes shadcn

```bash
npx shadcn@latest add <componente>
```

La configuración está en `components.json` y el alias `@` apunta a `resources/js`. Tras añadir uno, ejecuta `npm run check:fix`, porque el lint del proyecto no admite warnings.

## Comandos

```bash
npm run dev           # Vite en desarrollo (o npm run dev para todo el stack)
npm run build         # build de producción
npm run types:check   # tsc --noEmit
npm run check         # lint + formato
npm run check:fix     # corrige formato
```
