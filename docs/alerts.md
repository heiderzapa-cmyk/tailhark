# Alertas

Una **regla de alerta** vigila un nivel de log dentro de un proyecto y avisa por un **canal** (webhook JSON, Slack o correo) cuando se supera un umbral.

## Configuración de una regla

Se gestionan en la página del proyecto (**Projects → tu proyecto → Alert rules**).

| Campo | Descripción |
| --- | --- |
| Name | Nombre descriptivo (máx. 255) |
| Level | Nivel que se cuenta: `info`, `warning`, `error` o `critical` |
| Threshold | Número mínimo de eventos (≥ 1) |
| Window | Ventana en minutos (1–1440) |
| Webhook URL | URL `http`/`https` que recibe el aviso |
| Enabled | Activa o desactiva la regla sin borrarla |

Ejemplo: «≥ 10 `error` en 5 minutos».

## Cuándo se evalúan

Tras guardar un lote que contiene al menos un evento `error` o `critical`, `IngestLogsJob` despacha `EvaluateAlertRules` para ese proyecto. Se evalúan **todas** las reglas activas del proyecto (también las de `info` o `warning`), pero solo en ese momento: un lote que trae únicamente `info` no dispara evaluación.

## Cómo se decide

Para cada regla activa:

1. Cuenta los `log_entries` del proyecto, con el mismo nivel y `occurred_at` dentro de los últimos `window_minutes`.
2. Si el conteo es menor que el umbral, no hace nada.
3. Si la regla ya disparó dentro de la misma ventana, no vuelve a disparar. Así una ráfaga de errores no satura el webhook.
4. Si no, envía el aviso por el canal de la regla y registra el resultado en `alerts_triggered`.

## Integraciones (interfaz web)

En **Integrations** (`/integrations`) se guardan los destinos una sola vez: nombre, tipo (Webhook, Slack o correo), URL o dirección, y un interruptor para pausarla. Desde ahí:

- **Test** envía una alerta de ejemplo ("Test alert") y muestra el resultado como aviso en pantalla, sin crear ninguna alerta en el historial.
- Al crear o editar una regla de un proyecto se elige la integración en **Send alerts to**.
- Pausar una integración silencia todas las reglas que la usan: no se evalúan ni se registran alertas mientras esté pausada.
- Una integración con reglas asociadas **no se puede borrar** (primero hay que reasignar esas reglas); si aun así se eliminara, las reglas quedarían sin destino.

Las reglas anteriores a las integraciones conservan su propio destino (`channel`, `webhook_url`, `email`) y siguen funcionando; al editarlas se puede mantener ese destino ("Current destination") o cambiarlo a una integración. Si una regla tiene `integration_id`, siempre manda la integración.

## Canales

Cada regla tiene un `channel`:

| Canal | Campo de destino | Qué se envía |
| --- | --- | --- |
| `webhook` (por defecto) | `webhook_url` (http/https) | JSON genérico, ver abajo |
| `slack` | `webhook_url`, debe ser `https://hooks.slack.com/...` | `{"text": "🚨 *regla*: N eventos `nivel` en los últimos M minutos (umbral T)."}` |
| `email` | `email` | Correo "[Tailhark] {regla} fired on {proyecto}" con el detalle y un enlace al proyecto (`resources/views/mail/alert-fired-mail.html`) |

Si omites `channel` se usa `webhook`, así los clientes anteriores siguen funcionando. En Slack crea un *Incoming Webhook* en tu workspace y pega su URL. Para el correo, `MAIL_MAILER=log` (por defecto) solo escribe el mensaje en el log del worker; configura `resend` o `ses` (y `MAIL_FROM_ADDRESS`) para enviarlo de verdad, ver `docs/mail.md` del framework. El enlace del correo usa `APP_URL` porque se genera desde el worker.

## Formato del webhook

`POST` con `Content-Type: application/json`:

```json
{
  "rule": "Too many errors",
  "project_id": 1,
  "level": "error",
  "count": 12,
  "window_minutes": 5
}
```

En todos los canales, una respuesta 2xx (o el envío del correo sin error) se considera entregada (`status = "sent"`). Un error de red o una respuesta no 2xx se registra como `status = "failed"`.

## Limitaciones

- Un aviso fallido (webhook, Slack o correo) **no se reintenta**, y cuenta como disparo de esa ventana (no volverá a intentarse hasta que pase).
- El webhook no lleva firma; usa una URL secreta o un servicio que acepte tokens en la URL.
- No hay una pantalla con el historial completo de alertas; el monitor muestra las 6 últimas.
