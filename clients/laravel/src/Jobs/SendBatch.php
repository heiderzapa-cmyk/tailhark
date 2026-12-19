<?php

namespace Tailhark\Laravel\Jobs;

use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Bus\Dispatchable;
use Illuminate\Queue\InteractsWithQueue;
use Tailhark\Laravel\Transport;

/**
 * Ships one batch from a queue worker. It retries on its own and never fails loudly: a failed job
 * would be logged through the same channel and could loop, so the final failure goes to error_log().
 */
final class SendBatch implements ShouldQueue
{
    use Dispatchable;
    use InteractsWithQueue;
    use Queueable;

    public int $tries = 3;

    /** @param list<array<string, mixed>> $events */
    public function __construct(public array $events)
    {
    }

    public function handle(Transport $transport): void
    {
        $result = $transport->send($this->events);

        if ($result['ok']) {
            return;
        }

        if ($result['retryable'] && $this->attempts() < $this->tries) {
            $this->release(10 * $this->attempts());

            return;
        }

        error_log('Tailhark: gave up on a batch of '.count($this->events).' events: '.$result['error']);
    }
}
