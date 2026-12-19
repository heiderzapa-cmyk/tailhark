# API de ingesta

## `POST /api/ingest/logs`

Envía un lote de eventos de log. Responde de inmediato (`202`); el guardado ocurre en segundo plano.

### Autenticación

Usa la API key del proyecto, de cualquiera de estas dos formas:

```
Authorization: Bearer thi_xxxxxxxx
X-Ingest-Key: thi_xxxxxxxx
```

Si ambas cabeceras están presentes, gana `Authorization: Bearer`.

### Cabeceras opcionales

| Cabecera | Descripción |
| --- | --- |
| `X-Batch-Id` | Identificador del lote devuelto en la respuesta. Si falta, se genera un UUID |

### Cuerpo

```json
{
  "events": [
    {
      "level": "error",
      "message": "Payment failed: card declined",
      "context": { "order": 42, "user_id": 7 },
      "occurred_at": "2026-12-19T14:30:00Z"
    }
  ]
}
```

| Campo | Tipo | Obligatorio | Reglas |
| --- | --- | --- | --- |
| `events` | lista | sí | De 1 a 500 eventos |
| `level` | texto | sí | `info`, `warning`, `error` o `critical` |
| `message` | texto | sí | No vacío, máximo 4096 caracteres |
| `context` | JSON | no | Máximo 16 KB serializado |
| `occurred_at` | texto | no | Fecha RFC 3339 con zona (`2026-12-19T14:30:00Z`). Por defecto, el momento de procesarlo |

### Respuestas

**202 Accepted**

```json
{ "status": "accepted", "batch_id": "d84113b8-8160-43b6-a992-9f45ad137be5", "accepted": 100 }
```

**Errores**

| Estado | `error` | Causa |
| --- | --- | --- |
| 401 | `unauthorized` | Falta la clave o no corresponde a ningún proyecto |
| 403 | `project_inactive` | El proyecto está pausado |
| 413 | `payload_too_large` | Más de 500 eventos |
| 422 | `validation_failed` | Lote vacío o eventos inválidos; incluye `details` |
| 429 | `quota_exceeded` | El lote superaría el límite diario de eventos del plan (ver [plans.md](plans.md)); se rechaza entero |

Ejemplo de `422` con detalles:

```json
{
  "error": "validation_failed",
  "message": "One or more events failed validation",
  "details": [{ "index": 0, "field": "message", "reason": "must not be empty" }]
}
```

Un lote se acepta completo o se rechaza completo: si un solo evento es inválido, no se guarda ninguno.

### Ejemplos

```bash
curl -X POST http://localhost:8000/api/ingest/logs \
  -H "Authorization: Bearer $TAILHARK_KEY" \
  -H "Content-Type: application/json" \
  -d '{"events":[{"level":"info","message":"Deploy finished"}]}'
```

```python
import requests

requests.post(
    "http://localhost:8000/api/ingest/logs",
    headers={"Authorization": f"Bearer {KEY}"},
    json={"events": [{"level": "error", "message": "Timeout", "context": {"service": "tax"}}]},
    timeout=5,
)
```

## `GET /api/version`

Devuelve la versión del framework: `{"laravel": "0.4.0"}`. Útil como comprobación de que el servicio responde.

## API de lectura (`/api/v1`)

Endpoints de solo lectura para scripts y asistentes de IA (ver [mcp/README.md](../mcp/README.md)). Se autentican con un **token personal** (`thp_…`) que se crea en el panel, en *API tokens*, y se envía como `Authorization: Bearer`. Cada token solo ve los datos de su dueño. `project` es siempre el *slug* del proyecto.

| Endpoint | Parámetros | Devuelve |
| --- | --- | --- |
| `GET /api/v1/account` | — | Plan, límites y uso de hoy |
| `GET /api/v1/projects` | — | Proyectos con logs y errores de las últimas 24 h |
| `GET /api/v1/logs` | `project`, `level` (lista separada por comas), `q`, `minutes` (1–10080), `limit` (1–100, por defecto 50) | Logs, del más reciente al más antiguo, con su contexto |
| `GET /api/v1/stats` | `project`, `hours` (1–168, por defecto 24) | Volumen por nivel, alertas disparadas y los 10 errores más frecuentes |
| `GET /api/v1/alerts` | `project`, `limit` (1–100, por defecto 20) | Alertas disparadas, las más recientes primero |

Los errores son JSON `{ "error", "message" }`: `401 unauthorized` (token ausente o inválido), `404 not_found` (el proyecto no existe en tu cuenta) y `422 invalid_level`.

```bash
curl "http://localhost:8000/api/v1/stats?project=billing-api&hours=6" \
  -H "Authorization: Bearer $TAILHARK_TOKEN"
```

La clave de un proyecto (`thi_…`) y un token personal (`thp_…`) no son intercambiables: la primera solo envía logs; el segundo solo lee.
