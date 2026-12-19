# Tiempo real

El monitor se actualiza por WebSocket con [Reverb](https://reverb.laravel.com) y Laravel Echo.

```
POST /api/ingest/logs → IngestLogsJob guarda los logs
   ├─ EvaluateAlertRules → (si dispara) evento AlertFired
   └─ evento LogsIngested
                 ↓ cola (broadcast)
           Reverb (ws :8080) ── canal privado "monitor" ──▶ navegador (Echo)
                                                              └─ router.reload({ only })
```

## Piezas

| Pieza | Archivo |
| --- | --- |
| Eventos `LogsIngested { project_id, count, has_errors }` y `AlertFired { project_id, rule, count }` | `src/events/mod.rs` |
| Dispatch al terminar de guardar el lote / al disparar una regla | `src/jobs/ingest_logs.rs`, `src/jobs/evaluate_alert_rules.rs` |
| Autorización del canal `private-monitor` (cualquier usuario autenticado) | `src/routes/channels.rs` |
| Cliente (`configureEcho`, `socketId`) | `resources/js/app.tsx` |
| Hook que recarga props al recibir eventos | `resources/js/hooks/use-live-monitor.ts` |

Los eventos no llevan datos sensibles: solo ids y contadores. El navegador pide los datos reales con una recarga parcial de Inertia, así que siguen pasando por la autorización normal.

## Configuración

`.env` (valores locales de ejemplo; cámbialos fuera de desarrollo):

```ini
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=logpulse
REVERB_APP_KEY=logpulse-local-key
REVERB_APP_SECRET=logpulse-local-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Las variables `VITE_REVERB_*` se derivan de las anteriores, así que hay que **reiniciar Vite** si cambias la clave. Cargo usa la feature `reverb` (necesaria solo para `reverb:start`).

## Ejecutar

`npm run dev` levanta servidor, worker, Reverb y Vite. Los broadcasts viajan por la cola, así que **el worker y Reverb deben estar corriendo**; sin Reverb la página sigue funcionando con polling cada 15 s.

## Latencia

Entre enviar un lote y verlo en pantalla pasan ~2-3 s: el worker guarda el lote, encola el broadcast, Reverb lo entrega y el navegador espera 800 ms para agrupar eventos.

## Tests

Los tests usan `BROADCAST_CONNECTION=discard`; las emisiones se verifican con `broadcast::fake()` (`tests/alerts.rs`). La autorización real del canal (`POST /broadcasting/auth`) solo se puede comprobar contra un Reverb en marcha.
