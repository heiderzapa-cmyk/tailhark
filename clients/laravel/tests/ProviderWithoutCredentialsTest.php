<?php

namespace Tailhark\Laravel\Tests;

class ProviderWithoutCredentialsTest extends TestCase
{
    protected function tailhark(): array
    {
        return ['key' => null];
    }

    public function test_it_does_nothing_without_credentials(): void
    {
        $this->assertSame(['single'], config('logging.channels.stack.channels'));
        $this->assertNull(config('logging.channels.tailhark'));
    }
}
