<?php

namespace Tailhark\Laravel;

use Illuminate\Support\Facades\Http;
use Tailhark\Laravel\Jobs\SendBatch;
use Throwable;

/**
 * Collects events during a request, job or command and ships them to Tailhark in batches.
 *
 * Nothing here may throw or write through Laravel's logger: a monitor that is down must never
 * break the app or create more logs to send. Failures go to PHP's error_log().
 */
final class Transport
{
    /** @var list<array<string, mixed>> */
    private array $buffer = [];

    private int $seen = 0;

    private int $dropped = 0;

    private bool $flushing = false;

    /** @param array<string, mixed> $config */
    public function __construct(private readonly array $config)
    {
    }

    /** @param array<string, mixed> $event */
    public function push(array $event): void
    {
        $this->seen++;

        if ($this->seen > (int) ($this->config['max_events_per_unit'] ?? 500)) {
            $this->dropped++;

            return;
        }

        $this->buffer[] = $event;

        if (count($this->buffer) >= $this->batchSize()) {
            $this->flush();
        }
    }

    /** Sends whatever is buffered. Safe to call at any time. */
    public function flush(): void
    {
        if ($this->flushing) {
            return;
        }

        if ($this->dropped > 0) {
            $this->buffer[] = [
                'level' => 'warning',
                'message' => "Tailhark dropped {$this->dropped} log events: more than the allowed per request/job/command.",
                'occurred_at' => gmdate(DATE_ATOM),
            ];
            $this->dropped = 0;
        }

        if ($this->buffer === []) {
            return;
        }

        $events = $this->buffer;
        $this->buffer = [];
        $this->flushing = true;

        try {
            foreach (array_chunk($events, $this->batchSize()) as $chunk) {
                $this->deliver($chunk);
            }
        } finally {
            $this->flushing = false;
        }
    }

    /** Called when a request, job or command ends: ship the logs and start counting again. */
    public function endOfUnit(): void
    {
        $this->flush();
        $this->seen = 0;
    }

    /**
     * Posts a batch right now and reports what happened.
     *
     * @param  list<array<string, mixed>>  $events
     * @return array{ok: bool, status: int|null, error: string|null, retryable: bool}
     */
    public function send(array $events): array
    {
        try {
            $response = Http::withToken((string) $this->config['key'])
                ->acceptJson()
                ->withUserAgent('tailhark-laravel/1')
                ->connectTimeout(min(2.0, $this->timeout()))
                ->timeout($this->timeout())
                ->post($this->endpoint(), ['events' => $events]);
        } catch (Throwable $e) {
            return ['ok' => false, 'status' => null, 'error' => 'Cannot reach '.$this->endpoint().': '.$e->getMessage(), 'retryable' => true];
        }

        if ($response->successful()) {
            return ['ok' => true, 'status' => $response->status(), 'error' => null, 'retryable' => false];
        }

        return [
            'ok' => false,
            'status' => $response->status(),
            'error' => self::explain($response->status(), $response->body()),
            'retryable' => $response->status() === 429 || $response->status() >= 500,
        ];
    }

    public function endpoint(): string
    {
        $base = rtrim((string) ($this->config['url'] ?? ''), '/');
        $base = preg_replace('#/api/ingest/logs$#', '', $base) ?? $base;

        return $base.'/api/ingest/logs';
    }

    public static function explain(int $status, string $body = ''): string
    {
        return match ($status) {
            401 => 'Tailhark rejected the API key (wrong, from another project, or regenerated with "New key").',
            403 => 'The project is paused in Tailhark (turn on "Active" in the project settings).',
            413 => 'The batch has more than 500 events.',
            422 => 'Tailhark rejected the events as invalid: '.mb_substr($body, 0, 300),
            default => "Tailhark answered HTTP {$status}: ".mb_substr($body, 0, 300),
        };
    }

    /** @param list<array<string, mixed>> $events */
    private function deliver(array $events): void
    {
        $queue = $this->config['queue'] ?? [];

        if (! empty($queue['enabled'])) {
            try {
                $pending = SendBatch::dispatch($events);

                if (! empty($queue['connection'])) {
                    $pending->onConnection($queue['connection']);
                }
                if (! empty($queue['name'])) {
                    $pending->onQueue($queue['name']);
                }

                return;
            } catch (Throwable $e) {
                error_log('Tailhark could not queue the batch, sending it directly: '.$e->getMessage());
            }
        }

        $result = $this->send($events);

        if (! $result['ok']) {
            error_log('Tailhark: '.$result['error']);
        }
    }

    private function batchSize(): int
    {
        return max(1, min(500, (int) ($this->config['batch_size'] ?? 100)));
    }

    private function timeout(): float
    {
        return max(0.1, (float) ($this->config['timeout'] ?? 2));
    }
}
