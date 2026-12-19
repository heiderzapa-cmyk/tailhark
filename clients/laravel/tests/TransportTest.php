<?php

namespace Tailhark\Laravel\Tests;

use Tailhark\Laravel\Transport;
use PHPUnit\Framework\TestCase as PhpUnit;

class TransportTest extends PhpUnit
{
    public function test_the_endpoint_is_normalised(): void
    {
        foreach (['https://x.test', 'https://x.test/', 'https://x.test/api/ingest/logs'] as $url) {
            $this->assertSame('https://x.test/api/ingest/logs', (new Transport(['url' => $url]))->endpoint());
        }
    }

    public function test_errors_are_explained(): void
    {
        $this->assertStringContainsString('API key', Transport::explain(401));
        $this->assertStringContainsString('paused', Transport::explain(403));
    }
}
