<?php

namespace Tailhark\Laravel\Console;

use Illuminate\Console\Command;
use Tailhark\Laravel\Transport;

class TestCommand extends Command
{
    protected $signature = 'tailhark:test
        {message? : Text of the test event}
        {--level=info : info, warning, error or critical}';

    protected $description = 'Send a test event to Tailhark and check the configuration';

    public function handle(): int
    {
        $config = config('tailhark');

        $missing = array_keys(array_filter([
            'TAILHARK_URL' => blank($config['url'] ?? null),
            'TAILHARK_KEY' => blank($config['key'] ?? null),
        ]));

        if ($missing !== []) {
            $this->components->error('Missing in your .env: '.implode(', ', $missing));
            $this->line('  TAILHARK_URL=https://your-tailhark-host');
            $this->line('  TAILHARK_KEY=thi_...   (shown once when you create the project, or with "New key")');

            return self::FAILURE;
        }

        $level = (string) $this->option('level');
        if (! in_array($level, ['info', 'warning', 'error', 'critical'], true)) {
            $this->components->error('Level must be info, warning, error or critical.');

            return self::FAILURE;
        }

        $transport = app(Transport::class);

        $this->components->twoColumnDetail('Endpoint', $transport->endpoint());
        $this->components->twoColumnDetail('API key', substr((string) $config['key'], 0, 6).'…');
        $this->components->twoColumnDetail('Minimum level', (string) $config['level']);
        $this->components->twoColumnDetail('Enabled', $config['enabled'] ? 'yes' : 'no (TAILHARK_ENABLED=false)');
        $this->components->twoColumnDetail('Default log channel', (string) config('logging.default'));

        $result = $transport->send([[
            'level' => $level,
            'message' => $this->argument('message') ?: 'Tailhark test from '.config('app.name'),
            'context' => ['source' => 'tailhark:test', 'meta' => ['app' => config('app.name'), 'env' => config('app.env')]],
            'occurred_at' => gmdate(DATE_ATOM),
        ]]);

        if (! $result['ok']) {
            $this->newLine();
            $this->components->error($result['error']);

            if ($result['status'] === null) {
                $this->line('  If your app runs in Docker/Sail and Tailhark on your machine, use http://host.docker.internal:8000');
            }

            return self::FAILURE;
        }

        $this->newLine();
        $this->components->info('Tailhark accepted the event (HTTP '.$result['status'].'). It shows up under Logs in a few seconds.');

        if (! $config['enabled']) {
            $this->components->warn('Logging is disabled, so your app will not send logs until TAILHARK_ENABLED is true.');
        }

        return self::SUCCESS;
    }
}
