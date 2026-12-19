<?php

namespace Tailhark\Laravel;

use Monolog\Logger;

/** The `via` class of the "tailhark" log channel. */
final class LogChannel
{
    /** @param array<string, mixed> $config */
    public function __invoke(array $config): Logger
    {
        $settings = config('tailhark');

        $handler = new TailharkHandler(
            app(Transport::class),
            new Normalizer($settings['redact'] ?? []),
            $settings,
            $config['level'] ?? $settings['level'] ?? 'info',
        );

        return new Logger('tailhark', [$handler]);
    }
}
