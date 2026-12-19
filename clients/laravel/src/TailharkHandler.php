<?php

namespace Tailhark\Laravel;

use Illuminate\Support\Facades\App;
use Monolog\Handler\AbstractProcessingHandler;
use Monolog\Level;
use Monolog\LogRecord;
use Throwable;

final class TailharkHandler extends AbstractProcessingHandler
{
    /** @param array<string, mixed> $config */
    public function __construct(
        private readonly Transport $transport,
        private readonly Normalizer $normalizer,
        private readonly array $config = [],
        int|string|Level $level = Level::Info,
        bool $bubble = true,
    ) {
        parent::__construct($level, $bubble);
    }

    protected function write(LogRecord $record): void
    {
        try {
            $this->transport->push($this->event($record));
        } catch (Throwable $e) {
            error_log('Tailhark could not record a log event: '.$e->getMessage());
        }
    }

    public function close(): void
    {
        $this->transport->flush();

        parent::close();
    }

    /** @return array<string, mixed> */
    private function event(LogRecord $record): array
    {
        $context = $this->normalizer->context($record->context);

        if ($record->extra !== []) {
            $context['extra'] = $this->normalizer->context($record->extra);
        }

        $context['meta'] = $this->meta($record);

        return [
            'level' => self::level($record->level),
            'message' => $this->normalizer->message($record->message),
            'context' => $this->normalizer->fit($context),
            'occurred_at' => $record->datetime->format(DATE_ATOM),
        ];
    }

    /** Tailhark knows four levels; Monolog has eight. */
    public static function level(Level $level): string
    {
        return match ($level) {
            Level::Debug, Level::Info, Level::Notice => 'info',
            Level::Warning => 'warning',
            Level::Error => 'error',
            Level::Critical, Level::Alert, Level::Emergency => 'critical',
        };
    }

    /** @return array<string, mixed> */
    private function meta(LogRecord $record): array
    {
        $meta = [
            'app' => config('app.name'),
            'env' => config('app.env'),
            'host' => gethostname() ?: null,
            'release' => $this->config['release'] ?? null,
            'channel' => $record->channel,
            'monolog_level' => $record->level->getName(),
        ];

        if (! App::runningInConsole()) {
            // The path only: query strings often carry tokens.
            $request = request();
            $meta['request'] = $request->method().' /'.ltrim($request->path(), '/');
        }

        return array_filter($meta, fn ($value) => $value !== null && $value !== '');
    }
}
