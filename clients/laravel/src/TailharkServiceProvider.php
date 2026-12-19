<?php

namespace Tailhark\Laravel;

use Illuminate\Queue\Events\JobExceptionOccurred;
use Illuminate\Queue\Events\JobFailed;
use Illuminate\Queue\Events\JobProcessed;
use Illuminate\Support\ServiceProvider;
use Tailhark\Laravel\Console\TestCommand;

class TailharkServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/tailhark.php', 'tailhark');

        $this->app->singleton(Transport::class, fn ($app) => new Transport($app['config']->get('tailhark')));

        if ($this->capturing()) {
            $this->registerChannel();
        }
    }

    public function boot(): void
    {
        if ($this->app->runningInConsole()) {
            $this->publishes([__DIR__.'/../config/tailhark.php' => config_path('tailhark.php')], 'tailhark-config');
            $this->commands([TestCommand::class]);
        }

        if (! $this->capturing()) {
            return;
        }

        $transport = $this->app->make(Transport::class);

        // Requests and commands end here; workers and Octane keep running, so flush per unit of work.
        $this->app->terminating(fn () => $transport->endOfUnit());
        $this->app['events']->listen(
            [JobProcessed::class, JobFailed::class, JobExceptionOccurred::class],
            fn () => $transport->endOfUnit(),
        );
        register_shutdown_function(fn () => $transport->flush());
    }

    /** Logs are only captured when the credentials exist, and never while testing the host app. */
    private function capturing(): bool
    {
        $config = $this->app['config'];

        if (! $config->get('tailhark.enabled')
            || ! filled($config->get('tailhark.url'))
            || ! filled($config->get('tailhark.key'))) {
            return false;
        }

        return ! ($this->app->runningUnitTests() && ! $config->get('tailhark.enable_in_tests'));
    }

    /** Defines the "tailhark" channel and, unless disabled, adds it next to the channel the app already uses. */
    private function registerChannel(): void
    {
        $config = $this->app['config'];

        $config->set('logging.channels.tailhark', [
            'driver' => 'custom',
            'via' => LogChannel::class,
            'level' => $config->get('tailhark.level', 'info'),
        ]);

        if (! $config->get('tailhark.auto_stack')) {
            return;
        }

        $default = $config->get('logging.default');

        if ($default === 'tailhark' || $default === 'tailhark_stack') {
            return;
        }

        if ($config->get("logging.channels.{$default}.driver") === 'stack') {
            $channels = $config->get("logging.channels.{$default}.channels", []);
            $channels = is_array($channels) ? $channels : explode(',', (string) $channels);

            if (! in_array('tailhark', $channels, true)) {
                $config->set("logging.channels.{$default}.channels", [...$channels, 'tailhark']);
            }

            return;
        }

        $config->set('logging.channels.tailhark_stack', [
            'driver' => 'stack',
            'channels' => [$default, 'tailhark'],
            'ignore_exceptions' => true,
        ]);
        $config->set('logging.default', 'tailhark_stack');
    }
}
