# Tailhark para Laravel

Envía los logs de tu aplicación Laravel a [Tailhark](../../README.md) con **dos variables de entorno**. Sin tocar `config/logging.php`, sin escribir handlers.

Requisitos: PHP 8.1+, Laravel 10, 11 o 12.

## Instalación

```bash
composer require tailhark/laravel
```

Añade a tu `.env`:

```ini
TAILHARK_URL=https://tailhark.tu-dominio.com
TAILHARK_KEY=thi_xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

- `TAILHARK_URL`: la URL base de Tailhark (sin `/api/...`).
- `TAILHARK_KEY`: la API key del proyecto. Se muestra **una sola vez** al crear el proyecto en Tailhark (o al pulsar **New key**).

Comprueba que todo funciona:

```bash
php artisan tailhark:test
```

Muestra la configuración efectiva, envía un evento de prueba y, si algo falla, dice qué (clave rechazada, proyecto pausado, servidor inaccesible...). El evento aparece en **Logs** de Tailhark a los pocos segundos.

Eso es todo. A partir de ahora llega a Tailhark lo que tu app ya registra:

```php
Log::info('Pedido creado', ['order_id' => 42]);
Log::error('Pago rechazado', ['order_id' => 42]);
report($exception);          // y toda excepción no controlada
```

## Qué hace por ti

- **Se añade solo a tu canal de log**: si tu `LOG_CHANNEL` es `stack`, añade `tailhark` a sus canales; si es otro (`daily`, `single`...), lo envuelve en un stack nuevo. Tus logs de siempre siguen donde estaban.
- **Un solo envío por petición**: acumula los eventos y los manda en lote al terminar la request, el job o el comando (también con queue workers y Octane).
- **Nunca rompe tu app**: timeout de 2 s, sin excepciones, y los fallos van a `error_log()` (no a `Log::`, para no crear bucles).
- **Datos sensibles fuera**: las claves del contexto que contengan `password`, `token`, `secret`, `authorization`, `api_key`, `cookie`... se sustituyen por `[redacted]`, a cualquier profundidad.
- **Contexto seguro**: objetos, recursos o UTF-8 inválido no hacen fallar el lote; las excepciones se envían con clase, mensaje, archivo y las 10 primeras líneas del trace; el contexto se recorta a los 16 KB de la API.
- **Datos útiles añadidos** en `context.meta`: app, entorno, host, release, canal y, en peticiones web, `METHOD /ruta` (sin query string).
- **Protección contra bucles**: máximo 500 eventos por petición/job/comando; el resto se descarta y se avisa con un evento `warning`.
- **Silencioso en tus tests**: no envía nada mientras corre PHPUnit en tu aplicación.

Niveles: `debug`, `info` y `notice` → `info`; `warning` → `warning`; `error` → `error`; `critical`, `alert` y `emergency` → `critical`.

## Configuración opcional

Todo tiene un valor por defecto razonable. Cambia lo que necesites en `.env`:

| Variable | Por defecto | Para qué |
| --- | --- | --- |
| `TAILHARK_LEVEL` | `info` | Nivel mínimo a enviar. Sube a `warning` o `error` si tu app es muy habladora |
| `TAILHARK_ENABLED` | `true` | `false` deja de enviar sin quitar las credenciales (útil en local) |
| `TAILHARK_TIMEOUT` | `2` | Segundos de espera máxima a Tailhark |
| `TAILHARK_RELEASE` | — | Un SHA o versión, para distinguir despliegues en `context.meta.release` |
| `TAILHARK_AUTO_STACK` | `true` | `false` si prefieres añadir `tailhark` tú mismo en `config/logging.php` |
| `TAILHARK_QUEUE` | `false` | `true` envía los lotes desde una cola (necesita `queue:work`) |
| `TAILHARK_QUEUE_CONNECTION` / `TAILHARK_QUEUE_NAME` | — | Conexión y cola a usar con `TAILHARK_QUEUE` |

Para cambiar la lista de claves ocultas, el tamaño del lote o el límite por petición, publica la configuración:

```bash
php artisan vendor:publish --tag=tailhark-config
```

### Usar solo `tailhark` para ciertos logs

El canal también existe por nombre, por si quieres mandar algo puntual solo a Tailhark:

```php
Log::channel('tailhark')->critical('La cola de facturas lleva 30 minutos parada');
```

### Enviar desde una cola

Con `TAILHARK_QUEUE=true` cada lote se encola (`SendBatch`) y lo envía un worker, con 3 intentos y espera creciente. Así ni siquiera esperas el POST al final de la request. Si el job agota los intentos, el fallo va a `error_log()` y no a `Log::`, para que Tailhark caído no genere más logs que reenviar.

## Docker / Sail

Si tu app corre en un contenedor y Tailhark en tu máquina, `localhost` apunta al contenedor. Usa:

```ini
TAILHARK_URL=http://host.docker.internal:8000
```

## Problemas frecuentes

Empieza siempre por `php artisan tailhark:test`.

| Síntoma | Causa |
| --- | --- |
| "rejected the API key" | Clave equivocada, de otro proyecto o regenerada |
| "project is paused" | El proyecto está desactivado en Tailhark |
| "Cannot reach ..." | URL mal escrita, Tailhark apagado o `localhost` dentro de Docker |
| El test funciona pero tus logs no llegan | Revisa `TAILHARK_LEVEL`, que `TAILHARK_ENABLED` no sea `false` y que no estés usando `Log::channel('daily')` directamente (solo tu canal por defecto lleva `tailhark`) |
| Llegan con retraso de unos segundos | Normal: Tailhark guarda los lotes en segundo plano con su worker de cola |
| Cacheas la config (`config:cache`) | Vuelve a ejecutarlo tras cambiar el `.env` |

## Instalar antes de publicarlo en Packagist

Mientras el paquete viva dentro del repositorio de Tailhark, instálalo desde su carpeta:

```json
{
    "repositories": [
        { "type": "path", "url": "../tailhark/clients/laravel" }
    ]
}
```

```bash
composer require tailhark/laravel:@dev
```

(o con `{ "type": "vcs", "url": "git@..." }` si lo subes a un repositorio propio). Para publicarlo, mueve `clients/laravel` a su propio repositorio y regístralo en Packagist.

## Tests del paquete

```bash
composer install
composer test
```

Usa Orchestra Testbench y `Http::fake()`: no hace falta un Tailhark en marcha.
