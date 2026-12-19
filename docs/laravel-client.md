# Enviar logs desde un proyecto Laravel (PHP)

> **Recomendado: usa el paquete [`tailhark/laravel`](../clients/laravel/README.md).** Hace todo lo de esta guía (handler, canal, lotes, redacción de datos sensibles, límites) con solo `composer require tailhark/laravel` y dos variables en `.env`, y trae `php artisan tailhark:test` para comprobar la conexión. Lo que sigue es la versión manual, útil si no quieres añadir una dependencia o necesitas adaptarla.

Guía para que una aplicación **Laravel (PHP)** envíe sus logs a Tailhark. La idea es añadir un canal de log propio (un *handler* de Monolog): todo lo que la app ya registre con `Log::error(...)`, las excepciones no controladas y los `report($e)` llegan a Tailhark sin cambiar el resto del código.

Requisitos: Laravel 10, 11 o 12 (Monolog 3, PHP 8.1+). Para otras versiones, el formato de la API es el mismo (ver [`api.md`](api.md)); solo cambia el handler.

## 1. Consigue la API key del proyecto

1. En Tailhark abre **Projects** y crea un proyecto para tu aplicación (o abre uno existente).
2. La clave (`thi_...`) se muestra **una sola vez**, al crear el proyecto o al pulsar **New key**. Cópiala en ese momento: solo se guarda su hash.
3. Una clave por proyecto. Usa un proyecto distinto para cada entorno (producción, staging) si quieres separarlos.

## 2. Variables de entorno

En el `.env` de tu aplicación Laravel:

```ini
TAILHARK_URL=https://tailhark.tu-dominio.com
TAILHARK_KEY=thi_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
TAILHARK_LEVEL=info
```

- `TAILHARK_URL` es la URL base de Tailhark, sin `/api/...`. En local, `http://localhost:8000`.
- Si tu app corre en **Docker o Laravel Sail** y Tailhark en tu máquina, `localhost` apunta al contenedor: usa `http://host.docker.internal:8000`.
- No subas `TAILHARK_KEY` al repositorio.

## 3. El handler

Crea `app/Logging/TailharkHandler.php`:

```php
<?php

namespace App\Logging;

use Illuminate\Support\Facades\Http;
use Monolog\Handler\AbstractProcessingHandler;
use Monolog\Level;
use Monolog\LogRecord;
use Throwable;

/**
 * Sends log records to Tailhark in batches. It never throws: a failing monitor must not break the app.
 */
class TailharkHandler extends AbstractProcessingHandler
{
    private const MAX_BATCH = 100;          // the API accepts up to 500 events per request
    private const MAX_MESSAGE = 4096;       // characters
    private const MAX_CONTEXT_BYTES = 16000; // the API accepts up to 16 KB of context

    /** @var array<int, array<string, mixed>> */
    private array $buffer = [];

    public function __construct(
        private readonly string $url,
        private readonly string $key,
        private readonly float $timeout = 2.0,
        int|string|Level $level = Level::Info,
        bool $bubble = true,
    ) {
        parent::__construct($level, $bubble);
    }

    protected function write(LogRecord $record): void
    {
        $this->buffer[] = $this->toEvent($record);

        if (count($this->buffer) >= self::MAX_BATCH) {
            $this->flush();
        }
    }

    /** Called when the request or command ends, so one request means one HTTP call. */
    public function close(): void
    {
        $this->flush();
        parent::close();
    }

    private function flush(): void
    {
        if ($this->buffer === []) {
            return;
        }

        $events = $this->buffer;
        $this->buffer = [];

        try {
            $response = Http::withToken($this->key)
                ->acceptJson()
                ->timeout($this->timeout)
                ->post(rtrim($this->url, '/').'/api/ingest/logs', ['events' => $events]);

            if ($response->failed()) {
                error_log('Tailhark rejected the batch: HTTP '.$response->status().' '.$response->body());
            }
        } catch (Throwable $e) {
            error_log('Tailhark is unreachable: '.$e->getMessage());
        }
    }

    /** @return array<string, mixed> */
    private function toEvent(LogRecord $record): array
    {
        $message = $record->message !== '' ? $record->message : '(empty message)';

        $event = [
            'level' => $this->level($record->level),
            'message' => mb_substr($message, 0, self::MAX_MESSAGE),
            'occurred_at' => $record->datetime->format(DATE_ATOM),
        ];

        $context = $this->context($record);
        if ($context !== []) {
            $event['context'] = $context;
        }

        return $event;
    }

    /** Tailhark knows four levels; Monolog has eight. */
    private function level(Level $level): string
    {
        return match ($level) {
            Level::Debug, Level::Info, Level::Notice => 'info',
            Level::Warning => 'warning',
            Level::Error => 'error',
            Level::Critical, Level::Alert, Level::Emergency => 'critical',
        };
    }

    /** @return array<string, mixed> */
    private function context(LogRecord $record): array
    {
        $context = $record->context;

        if (($context['exception'] ?? null) instanceof Throwable) {
            $e = $context['exception'];
            $context['exception'] = [
                'class' => $e::class,
                'message' => $e->getMessage(),
                'file' => $e->getFile().':'.$e->getLine(),
                'trace' => array_slice(explode("\n", $e->getTraceAsString()), 0, 10),
            ];
        }

        $context['channel'] = $record->channel;
        $context['env'] = config('app.env');

        // Objects, resources and invalid UTF-8 must not make the whole batch fail.
        $json = json_encode($context, JSON_PARTIAL_OUTPUT_ON_ERROR | JSON_INVALID_UTF8_SUBSTITUTE);

        if ($json === false || strlen($json) > self::MAX_CONTEXT_BYTES) {
            return ['truncated' => true, 'keys' => array_slice(array_keys($context), 0, 20)];
        }

        return json_decode($json, true) ?? [];
    }
}
```

## 4. Registra el canal

En `config/logging.php`, dentro de `'channels'`:

```php
'tailhark' => [
    'driver' => 'monolog',
    'handler' => App\Logging\TailharkHandler::class,
    'handler_with' => [
        'url' => env('TAILHARK_URL'),
        'key' => env('TAILHARK_KEY'),
        'timeout' => 2.0,
        'level' => env('TAILHARK_LEVEL', 'info'),
    ],
    'level' => env('TAILHARK_LEVEL', 'info'),
],
```

Y envía los logs a Tailhark **además** de a tu canal actual, usando el canal `stack` (Laravel 11+):

```ini
LOG_STACK=daily,tailhark
```

En Laravel 10, edita el canal `stack` en `config/logging.php`: `'channels' => ['daily', 'tailhark']`.

A partir de aquí funciona solo: cada `Log::error(...)`, `Log::warning(...)` y cada excepción no controlada llega a Tailhark.

```php
use Illuminate\Support\Facades\Log;

Log::info('Pedido creado', ['order_id' => 42]);
Log::error('Pago rechazado', ['order_id' => 42, 'gateway' => 'stripe']);
report($exception); // se envía como error, con clase, archivo y primeras líneas del trace
```

### ¿Qué nivel elegir?

`TAILHARK_LEVEL=info` envía todo desde `info`. Si tu app es muy habladora, sube a `warning` o `error` para enviar menos y no llenar el monitor. Las alertas se evalúan solo con eventos `error` y `critical`.

| Monolog | Tailhark |
| --- | --- |
| `debug`, `info`, `notice` | `info` |
| `warning` | `warning` |
| `error` | `error` |
| `critical`, `alert`, `emergency` | `critical` |

## 5. Pruébalo

```bash
php artisan tinker
>>> Log::channel('tailhark')->error('Prueba desde Laravel', ['origen' => 'tinker']);
```

En Tailhark el evento aparece en **Logs** (y en el Monitor, en tiempo real) a los pocos segundos. Si has creado una regla con umbral 1, también salta la alerta.

También puedes comprobar la clave sin Laravel:

```bash
curl -i -X POST "$TAILHARK_URL/api/ingest/logs" \
  -H "Authorization: Bearer $TAILHARK_KEY" \
  -H "Content-Type: application/json" \
  -d '{"events":[{"level":"info","message":"hola"}]}'
```

Debe responder `202 Accepted`.

## Envío manual (sin Monolog)

Para eventos puntuales, sin pasar por el sistema de logs:

```php
use Illuminate\Support\Facades\Http;

Http::withToken(config('services.tailhark.key'))
    ->timeout(2)
    ->post(config('services.tailhark.url').'/api/ingest/logs', [
        'events' => [[
            'level' => 'critical',
            'message' => 'La cola de facturas lleva 30 minutos parada',
            'context' => ['queue' => 'invoices'],
        ]],
    ]);
```

(Añade `tailhark` a `config/services.php` leyendo `TAILHARK_URL` y `TAILHARK_KEY`.)

## Alto tráfico: enviar desde una cola

El handler anterior hace una petición HTTP al terminar cada request, con un timeout de 2 s. Es lo más simple y suficiente para la mayoría de apps. Si no quieres añadir ni esa latencia al final de la petición (por ejemplo, en endpoints muy sensibles), cambia `flush()` para encolar el lote en lugar de enviarlo:

```php
// En TailharkHandler::flush(), sustituye el bloque try/catch por:
SendLogsToTailhark::dispatch($events);
```

```php
// app/Jobs/SendLogsToTailhark.php
class SendLogsToTailhark implements ShouldQueue
{
    use Queueable;

    public int $tries = 3;
    public int $backoff = 10;

    public function __construct(public array $events) {}

    public function handle(): void
    {
        Http::withToken(config('logging.channels.tailhark.handler_with.key'))
            ->timeout(5)
            ->post(rtrim(config('logging.channels.tailhark.handler_with.url'), '/').'/api/ingest/logs', ['events' => $this->events])
            ->throw();
    }
}
```

Necesitas un worker en tu app (`php artisan queue:work`). Ojo: si el job falla y Laravel lo registra con `Log::error`, ese log volvería a enviarse a Tailhark; evita bucles quitando `tailhark` del canal que usa la cola o filtrando por nivel.

## Límites a respetar

| Límite | Valor |
| --- | --- |
| Eventos por petición | 1 a 500 (el handler envía lotes de 100) |
| Longitud del mensaje | 4096 caracteres, no vacío (el handler recorta) |
| Contexto | 16 KB serializado (el handler lo sustituye por `{"truncated": true, ...}` si se pasa) |
| `occurred_at` | RFC 3339 con zona; el handler lo rellena con la hora real del log |

Un lote se acepta completo o se rechaza completo: un solo evento inválido hace que no se guarde ninguno. Por eso el handler normaliza mensaje y contexto antes de enviar.

## Problemas frecuentes

| Síntoma | Causa probable |
| --- | --- |
| No aparece nada y no hay errores | Tailhark guarda los logs en segundo plano: el **worker de cola** de Tailhark (`queue:work`, ya incluido en `npm run dev`) debe estar corriendo. Mira también `LOG_STACK` y `TAILHARK_LEVEL` |
| `401 unauthorized` (en `storage/logs` o `error_log`) | Clave incorrecta, de otro proyecto, o regenerada con **New key** |
| `403 project_inactive` | El proyecto está pausado en Tailhark (interruptor *Active* en su edición) |
| `422 validation_failed` | Mensaje vacío o nivel inválido; el cuerpo de la respuesta indica el `index` y el campo |
| `Connection refused` / timeout | URL incorrecta, Tailhark apagado o, desde Docker, usar `localhost` en vez de `host.docker.internal` |
| Funciona en local pero no en producción | Tailhark debe ser accesible desde el servidor de tu app (HTTPS recomendado: la clave viaja en la cabecera) |
| Las alertas no saltan | Una regla solo cuenta eventos de su nivel exacto (`error` o `critical`) dentro de su ventana; revisa que la regla esté activa y su integración no esté pausada |

> Los fallos de envío se escriben con `error_log()` (stderr/log de PHP), no con `Log::`, a propósito: así un Tailhark caído nunca genera más logs que volver a enviar.
