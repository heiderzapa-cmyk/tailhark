# Planes y límites

Los planes se definen en un único archivo, [`src/plans.rs`](../src/plans.rs). Cambiar un límite o un precio es editar una línea ahí; la portada, la página de precios, la de uso y los docs para desarrolladores leen de esa misma lista.

> **El cobro es opcional.** Con Stripe configurado (ver [billing.md](billing.md)) el usuario mejora o cancela su plan desde **Plan & usage**. Sin Stripe, los precios son solo para mostrar y la cuenta cambia de plan con el comando `plans:set` (abajo). Los importes de Stripe deben coincidir con los de este archivo: Stripe cobra lo que dicen *sus* precios.

## Planes de ejemplo

| | Free | Pro | Team |
| --- | --- | --- | --- |
| Precio (USD/mes) | 0 | 19 | 79 |
| Proyectos | 1 | 10 | Ilimitados |
| Eventos por día | 5.000 | 200.000 | 2.000.000 |
| Retención | 3 días | 30 días | 90 días |
| Alertas por | correo | correo, Slack, webhook | correo, Slack, webhook |

La API de lectura y el servidor MCP están incluidos en todos los planes.

## Cómo se aplican

- **Proyectos**: al crear uno por encima del máximo, el formulario responde con un error de validación en `name` ("The Free plan includes 1 project(s). Upgrade to add more.").
- **Canales de alerta**: al crear o editar una integración (o una regla con destino propio) con un canal que el plan no incluye, el error aparece en `channel`.
- **Eventos por día**: `POST /api/ingest/logs` responde `429 quota_exceeded` y rechaza el lote **entero** si el total del día (UTC) lo superaría. Se cuenta por hora de **llegada** (`created_at`), no por `occurred_at`, que lo envía el cliente y podría falsearse para esquivar el límite. Se reinicia a medianoche UTC.
- **Retención**: el comando `logs:prune`, programado a diario, borra los logs más antiguos que la retención del plan de su dueño.

## Cambiar el plan de una cuenta

```bash
laravel plans:set usuario@example.com pro
```

Los valores válidos son `free`, `pro` y `team`. El plan se guarda en `users.plan` (por defecto `free`).

## Dónde se ve

- Panel → **Plan & usage**: consumo de hoy, proyectos y retención frente a los límites, y la comparación de planes.
- Portada (`/#pricing`) y página de documentación (`/docs`): los planes, desde la misma fuente.
- `GET /api/v1/account`: plan y uso, también para el MCP (`get_account_usage`).

## Pendiente

Facturas a medida, impuestos, periodo de prueba y cupones (ver [billing.md](billing.md)), y decidir qué pasa con lo que sobra al bajar de plan: hoy no se borra nada, solo se impide crear más.
