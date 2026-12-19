<?php

namespace Tailhark\Laravel\Tests;

use Tailhark\Laravel\TailharkServiceProvider;
use Monolog\Handler\TestHandler;
use Orchestra\Testbench\TestCase as Orchestra;

abstract class TestCase extends Orchestra
{
    protected function getPackageProviders($app): array
    {
        return [TailharkServiceProvider::class];
    }

    /** @return array<string, mixed> Overrides for config('tailhark') */
    protected function tailhark(): array
    {
        return [];
    }

    /** The log channel the host application "already uses". */
    protected function defaultChannel(): string
    {
        return 'stack';
    }

    /**
     * Testbench registers providers before defineEnvironment(), but in a real app the configuration
     * is already loaded when providers register, so the settings go in at this earlier step.
     */
    protected function resolveApplicationConfiguration($app)
    {
        parent::resolveApplicationConfiguration($app);

        $config = $app['config'];

        $config->set('logging.default', $this->defaultChannel());
        $config->set('logging.channels.single', ['driver' => 'monolog', 'handler' => TestHandler::class]);
        $config->set('logging.channels.stack', ['driver' => 'stack', 'channels' => ['single'], 'ignore_exceptions' => false]);

        $config->set('tailhark', array_merge([
            'url' => 'https://tailhark.test',
            'key' => 'thi_testkey',
            'enabled' => true,
            'enable_in_tests' => true,
        ], $this->tailhark()));
    }
}
